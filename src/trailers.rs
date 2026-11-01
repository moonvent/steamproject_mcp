use anyhow::{Context, Result, ensure};
use image::GenericImageView;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use thirtyfour::prelude::*;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub name: String,
    pub category: String,
    pub language: String,
    pub visible: bool,
    pub highlighted: bool,
    pub all_ages: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Upload {
    pub file: PathBuf,
    pub thumbnail: Option<PathBuf>,
    pub settings: Settings,
}

fn recipe() -> Result<crate::templates::Trailers> {
    crate::templates::load()?
        .trailers
        .context("No reviewed trailer recipe")
}

fn validate_settings(settings: &Settings) -> Result<()> {
    crate::typography::validate(&settings.name)?;
    ensure!(
        !settings.name.trim().is_empty()
            && settings.name == settings.name.trim()
            && settings.name.chars().count() <= 200
            && !settings.name.chars().any(char::is_control),
        "Trailer name must contain 1-200 characters without control characters or surrounding spaces"
    );
    let p = recipe()?;
    ensure!(
        p.categories.contains_key(&settings.category) && settings.category != "0",
        "Choose a reviewed trailer category"
    );
    ensure!(
        p.languages.contains(&settings.language),
        "Unknown trailer language"
    );
    ensure!(
        settings.visible || !settings.highlighted,
        "A hidden trailer cannot be highlighted before screenshots"
    );
    Ok(())
}

fn local_file(path: &Path) -> Result<PathBuf> {
    let expanded = if let Ok(rest) = path.strip_prefix("~") {
        dirs::home_dir()
            .context("Missing home directory")?
            .join(rest)
    } else {
        path.to_owned()
    };
    let file = expanded.canonicalize()?;
    ensure!(file.is_file(), "Expected a regular file");
    ensure!(
        !file.to_string_lossy().chars().any(char::is_control),
        "Control character in file path"
    );
    Ok(file)
}

fn thumbnail(path: &Path) -> Result<Value> {
    ensure!(
        std::fs::metadata(path)?.len() <= 20_000_000,
        "Thumbnail exceeds adapter limit of 20 MB"
    );
    let bytes = std::fs::read(path)?;
    let format = image::guess_format(&bytes)?;
    ensure!(
        matches!(format, image::ImageFormat::Png | image::ImageFormat::Jpeg),
        "Use a PNG or JPEG thumbnail"
    );
    let img = image::load_from_memory_with_format(&bytes, format)?;
    ensure!(
        img.dimensions() == (1920, 1080),
        "Trailer thumbnail must be 1920x1080"
    );
    Ok(json!({"width":1920,"height":1080,"bytes":bytes.len()}))
}

async fn video(path: &Path) -> Result<Value> {
    let extension = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    ensure!(
        ["mp4", "mov", "wmv"].contains(&extension.as_str()),
        "Use an MP4, MOV or WMV trailer"
    );
    let bytes = std::fs::metadata(path)?.len();
    ensure!(
        bytes > 0 && bytes <= 20 * 1024 * 1024 * 1024,
        "Video must be nonempty and at most 20 GiB (adapter limit)"
    );
    let output = tokio::time::timeout(
        std::time::Duration::from_secs(30),
        tokio::process::Command::new("ffprobe")
            .kill_on_drop(true)
            .args([
                "-v",
                "error",
                "-show_entries",
                "stream=codec_type,codec_name,width,height:format=duration",
                "-of",
                "json",
            ])
            .arg(path)
            .output(),
    )
    .await
    .context("ffprobe timed out")??;
    ensure!(
        output.status.success(),
        "ffprobe could not read the video; install ffprobe and use a valid file"
    );
    let probe: Value = serde_json::from_slice(&output.stdout)?;
    ensure!(
        probe["streams"]
            .as_array()
            .is_some_and(|a| a.iter().any(|s| s["codec_type"] == "video"
                && s["width"].as_u64().unwrap_or(0) > 0
                && s["height"].as_u64().unwrap_or(0) > 0)),
        "No decodable video stream"
    );
    let duration = probe["format"]["duration"]
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0);
    ensure!(
        duration.is_finite() && duration > 0.0,
        "Video has no positive duration"
    );
    Ok(json!({"bytes":bytes,"probe":probe}))
}

async fn action(driver: &WebDriver, action: &str, id: &str, value: Value) -> Result<Value> {
    let r = driver
        .execute(
            include_str!("trailer_actions.js"),
            vec![
                json!(action),
                serde_json::to_value(recipe()?)?,
                json!(id),
                value,
            ],
        )
        .await?;
    Ok(r.json().clone())
}

async fn snapshot_on_page(driver: &WebDriver, app: u32, identity: bool) -> Result<Value> {
    if identity {
        crate::store::identity(driver, app).await?;
    }
    let result = driver
        .execute(
            include_str!("trailers.js"),
            vec![
                serde_json::to_value(recipe()?)?,
                json!(app),
                json!(identity),
            ],
        )
        .await?;
    let snapshot = result.json().clone();
    for card in cards(&snapshot)? {
        if let Some(css) = card["thumbnail"].as_str().filter(|s| !s.is_empty()) {
            image_url(css)?;
        }
        if let Some(url) = card["preview"].as_str().filter(|s| !s.is_empty()) {
            let u = reqwest::Url::parse(url)?;
            ensure!(
                u.scheme() == "https"
                    && u.host_str() == Some("store.steampowered.com")
                    && u.path() == "/trailer/assets/"
                    && u.username().is_empty()
                    && u.password().is_none()
                    && u.query_pairs()
                        .any(|(k, v)| k == "trailer" && v.starts_with(&format!("{app}/"))),
                "Trailer preview identity mismatch"
            );
        }
    }
    Ok(snapshot)
}

pub async fn inspect(driver: &WebDriver, app: u32) -> Result<Value> {
    crate::browser::tab(driver, app, "movies").await?;
    let snapshot = snapshot_on_page(driver, app, true).await?;
    let p = recipe()?;
    Ok(
        json!({"app_id":app,"schema":snapshot,"categories":p.categories,"languages":p.languages,
        "published":false,"scope":"Store editor draft trailers"}),
    )
}

fn cards(snapshot: &Value) -> Result<&Vec<Value>> {
    snapshot["trailers"]
        .as_array()
        .context("Invalid trailer snapshot")
}

fn card<'a>(snapshot: &'a Value, id: &str) -> Result<&'a Value> {
    ensure!(
        !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()),
        "Trailer ID must be numeric"
    );
    let found: Vec<_> = cards(snapshot)?.iter().filter(|c| c["id"] == id).collect();
    ensure!(found.len() == 1, "Trailer ID is missing or ambiguous");
    Ok(found[0])
}

fn image_url(css: &str) -> Result<reqwest::Url> {
    let raw = css
        .strip_prefix("url(")
        .and_then(|s| s.strip_suffix(')'))
        .context("Invalid thumbnail CSS")?
        .trim_matches(['"', '\'']);
    let u = reqwest::Url::parse(raw)?;
    let cdn = matches!(
        u.host_str(),
        Some("shared.fastly.steamstatic.com" | "shared.akamai.steamstatic.com")
    ) && (u.path().starts_with("/store_item_assets/steam/apps/")
        || u.path().starts_with("/steam/apps/"));
    let proxy =
        u.host_str() == Some("partner.steamgames.com") && u.path().starts_with("/gfxproxy/");
    ensure!(
        u.scheme() == "https"
            && (cdn || proxy)
            && u.username().is_empty()
            && u.password().is_none()
            && u.fragment().is_none(),
        "Unrecognized trailer thumbnail URL"
    );
    ensure!(
        u.query_pairs()
            .all(|(k, v)| k == "t" && !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit())),
        "Unrecognized thumbnail query"
    );
    Ok(u)
}

fn stable_thumbnail(css: &str) -> Result<String> {
    if css.is_empty() {
        return Ok(String::new());
    }
    let mut url = image_url(css)?;
    url.set_query(None);
    Ok(url.to_string())
}

fn comparable(snapshot: &Value) -> Result<Value> {
    let rows: Result<Vec<_>> = cards(snapshot)?
        .iter()
        .map(|c| {
            Ok(
                json!({"id":c["id"],"settings":c["settings"],"base":c["base"],
        "allowed_countries":c["allowed_countries"],"restricted_countries":c["restricted_countries"],
        "thumbnail":stable_thumbnail(c["thumbnail"].as_str().context("Missing thumbnail")?)?}),
            )
        })
        .collect();
    Ok(json!({"item_id":snapshot["item_id"],"trailers":rows?}))
}

fn verify(
    before: &Value,
    after: &Value,
    id: &str,
    settings: &Settings,
    thumb: Option<&str>,
    new: bool,
) -> Result<()> {
    let mut expected = comparable(before)?;
    let actual = comparable(after)?;
    if new {
        ensure!(
            cards(after)?.len() == cards(before)?.len() + 1,
            "Creation changed the trailer count unexpectedly"
        );
        let target = cards(&actual)?
            .iter()
            .find(|c| c["id"] == id)
            .context("New trailer missing")?
            .clone();
        ensure!(
            target["settings"] == serde_json::to_value(settings)?,
            "New trailer settings did not persist"
        );
        ensure!(
            target["base"] == ""
                && target["allowed_countries"] == ""
                && target["restricted_countries"] == "",
            "Unexpected new trailer restrictions or base association"
        );
        if let Some(css) = thumb {
            ensure!(
                target["thumbnail"] == stable_thumbnail(css)?,
                "Thumbnail did not persist"
            );
        }
        expected["trailers"]
            .as_array_mut()
            .unwrap()
            .insert(0, target);
    } else {
        let rows = expected["trailers"].as_array_mut().unwrap();
        let target = rows
            .iter_mut()
            .find(|c| c["id"] == id)
            .context("Trailer missing before update")?;
        target["settings"] = serde_json::to_value(settings)?;
        if let Some(css) = thumb {
            target["thumbnail"] = json!(stable_thumbnail(css)?);
        }
    }
    ensure!(
        expected == actual,
        "Trailer readback mismatch, order changed or unrelated trailer changed"
    );
    let target = card(after, id)?;
    ensure!(
        target["ready"] == true
            && target["processing"] == false
            && target["error"] == false
            && target["preview"].as_str().is_some_and(|s| !s.is_empty())
            && target["thumbnail"].as_str().is_some_and(|s| !s.is_empty()),
        "Trailer is not ready after reload"
    );
    Ok(())
}

pub fn guard(app: u32) -> Result<PathBuf> {
    Ok(crate::paths::config(app)?
        .parent()
        .context("Invalid app path")?
        .join("trailer-operation.json"))
}

fn write_json(path: &Path, value: &Value) -> Result<()> {
    std::fs::write(path, serde_json::to_vec_pretty(value)?)?;
    Ok(())
}

pub async fn discard(driver: &WebDriver, app: u32) -> Result<Value> {
    let current = inspect(driver, app).await?;
    let marker = guard(app)?;
    if marker.exists() {
        std::fs::remove_file(marker)?;
    }
    Ok(
        json!({"discarded":true,"current":current,"note":"Clears the local failure guard only. Created trailers, uploaded files and saved settings remain on Steam."}),
    )
}

async fn backup(app: u32, before: &Value, request: &Value) -> Result<PathBuf> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let dir = crate::paths::config(app)?
        .parent()
        .unwrap()
        .join("trailer-backups")
        .join(stamp.to_string());
    crate::paths::private_dir(&dir)?;
    write_json(
        &dir.join("before.json"),
        &json!({"app_id":app,"schema":before,"request":request}),
    )?;
    // Preserve every available thumbnail, not just the target's URL.
    for c in cards(before)? {
        if let Some(css) = c["thumbnail"].as_str().filter(|s| !s.is_empty()) {
            save_thumbnail(
                css,
                &dir.join(format!(
                    "before-{}.image",
                    c["id"].as_str().context("Invalid trailer ID")?
                )),
            )
            .await?;
        }
    }
    Ok(dir)
}

async fn save_thumbnail(css: &str, path: &Path) -> Result<Value> {
    let url = image_url(css)?;
    ensure!(
        url.host_str() != Some("partner.steamgames.com"),
        "Authenticated thumbnail proxy needs a reviewed download adapter"
    );
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(30))
        .build()?;
    let mut response = client.get(url).send().await?.error_for_status()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        ensure!(
            bytes.len() + chunk.len() <= 20_000_000,
            "Thumbnail exceeds 20 MB"
        );
        bytes.extend_from_slice(&chunk);
    }
    let image = image::load_from_memory(&bytes).context("Persisted thumbnail is not an image")?;
    ensure!(
        image.width() > 0 && image.height() > 0,
        "Empty persisted thumbnail"
    );
    std::fs::write(path, &bytes)?;
    Ok(json!({"width":image.width(),"height":image.height(),"bytes":bytes.len()}))
}

pub async fn plan(driver: &WebDriver, app: u32, definition: &Upload) -> Result<Value> {
    validate_settings(&definition.settings)?;
    let file = local_file(&definition.file)?;
    let validation = video(&file).await?;
    let thumb = definition
        .thumbnail
        .as_deref()
        .map(local_file)
        .transpose()?;
    let thumb_validation = thumb.as_deref().map(thumbnail).transpose()?;
    let current = inspect(driver, app).await?;
    ensure!(
        current["schema"]["processing"] == false,
        "Trailer editor is busy"
    );
    ensure!(
        !cards(&current["schema"])?
            .iter()
            .any(|c| c["settings"]["name"] == definition.settings.name),
        "A trailer already has this name; inspect and configure it instead of creating a duplicate"
    );
    ensure!(
        cards(&current["schema"])?
            .iter()
            .all(|c| c["processing"] == false && c["error"] == false && c["ready"] == true),
        "Finish or inspect existing incomplete trailers before creating another"
    );
    Ok(
        json!({"app_id":app,"operation":"create_and_upload","file":file,"thumbnail":thumb,"validation":validation,
        "thumbnail_validation":thumb_validation,"settings":definition.settings,"current":current["schema"],"saved":false,"published":false}),
    )
}

async fn observe(driver: &WebDriver, paths: Vec<String>) -> Result<()> {
    action(driver, "observe", "", json!(paths)).await?;
    Ok(())
}

async fn ack(driver: &WebDriver, path: &str, kind: &str, seconds: u64) -> Result<Value> {
    let end = tokio::time::Instant::now() + std::time::Duration::from_secs(seconds);
    loop {
        if let Ok(acks) = action(driver, "acks", "", Value::Null).await
            && let Some(a) = acks
                .as_array()
                .and_then(|a| a.iter().find(|a| a["path"] == path))
        {
            ensure!(
                a["ok"] == true
                    && match kind {
                        "create" => a["created"] == true,
                        "success" => a["success"] == true,
                        "thumbnail" => a["screenshot"].as_str().is_some_and(|s| !s.is_empty()),
                        _ => true,
                    },
                "Native trailer request was not acknowledged; inspect before retrying"
            );
            return Ok(a.clone());
        }
        ensure!(
            tokio::time::Instant::now() < end,
            "Trailer acknowledgement timed out; inspect before retrying"
        );
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
}

async fn drop_file(driver: &WebDriver, app: u32, id: &str, file: &Path, thumb: bool) -> Result<()> {
    snapshot_on_page(driver, app, true).await?;
    action(driver, "drop-input", id, Value::Null).await?;
    crate::templates::unique(driver, "#steamproject_trailer_file")
        .await?
        .send_keys(file.to_str().context("Invalid file path")?)
        .await?;
    // Recheck native handlers and card identity after selecting the local file.
    snapshot_on_page(driver, app, true).await?;
    action(driver, "drop", id, json!({"name":file.file_name().context("Missing filename")?.to_string_lossy(),"bytes":std::fs::metadata(file)?.len(),"thumbnail":thumb})).await?;
    Ok(())
}

pub async fn wait(driver: &WebDriver, app: u32, id: &str, seconds: u64) -> Result<Value> {
    ensure!(
        (1..=3600).contains(&seconds),
        "Timeout must be between 1 and 3600 seconds"
    );
    crate::browser::tab(driver, app, "movies").await?;
    wait_on_page(driver, app, id, seconds).await
}

async fn wait_on_page(driver: &WebDriver, app: u32, id: &str, seconds: u64) -> Result<Value> {
    let start = tokio::time::Instant::now();
    let mut ticks = 0;
    loop {
        let s = snapshot_on_page(driver, app, true).await?;
        let c = card(&s, id)?;
        ensure!(
            c["error"] == false
                && !c["status"]
                    .as_str()
                    .unwrap_or("")
                    .to_ascii_lowercase()
                    .contains("failed"),
            "Steam reported a trailer error; inspect before retrying"
        );
        if c["ready"] == true
            && c["processing"] == false
            && c["preview"].as_str().is_some_and(|s| !s.is_empty())
        {
            return Ok(s);
        }
        ensure!(
            start.elapsed().as_secs() < seconds,
            "Trailer conversion did not finish within timeout; inspect or trailer-wait, never retry creation blindly"
        );
        if ticks % 30 == 0 {
            eprintln!(
                "Trailer {id}: waiting for upload/conversion ({} seconds)",
                start.elapsed().as_secs()
            );
            crate::recording::checkpoint(driver, app, "trailer-conversion-wait").await?;
        }
        ticks += 1;
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    }
}

async fn configure_on_page(
    driver: &WebDriver,
    app: u32,
    id: &str,
    settings: &Settings,
    thumb: Option<&Path>,
    dir: &Path,
) -> Result<Value> {
    let s = snapshot_on_page(driver, app, true).await?;
    let target = card(&s, id)?;
    ensure!(
        target["ready"] == true && target["processing"] == false && target["error"] == false,
        "Trailer is not ready for configuration"
    );
    let path = format!(
        "{}{}",
        recipe()?.save_path,
        s["item_id"].as_str().context("Missing item")?
    );
    let mut uploaded_thumb = None;
    if let Some(file) = thumb {
        observe(driver, vec![path.clone()]).await?;
        drop_file(driver, app, id, file, true).await?;
        let response = ack(driver, &path, "thumbnail", 120).await?;
        write_json(&dir.join("thumbnail-response.json"), &response)?;
        let expected = format!(
            "url(\"{}\")",
            response["screenshot"]
                .as_str()
                .context("Missing thumbnail URL")?
        );
        image_url(&expected)?;
        let snapshot = snapshot_on_page(driver, app, true).await?;
        let css = card(&snapshot, id)?["thumbnail"]
            .as_str()
            .context("Missing thumbnail")?
            .to_string();
        ensure!(
            stable_thumbnail(&css)? == stable_thumbnail(&expected)?,
            "Thumbnail acknowledgement differs from native preview"
        );
        uploaded_thumb = Some(css);
        crate::recording::checkpoint(driver, app, "trailer-thumbnail-uploaded").await?;
    }
    snapshot_on_page(driver, app, true).await?;
    action(driver, "settings", id, serde_json::to_value(settings)?).await?;
    let filled = snapshot_on_page(driver, app, true).await?;
    ensure!(
        card(&filled, id)?["settings"] == serde_json::to_value(settings)?,
        "Trailer field readback failed before Save"
    );
    observe(driver, vec![path.clone()]).await?;
    let selector = format!("{} #movie_{} {}", recipe()?.root, id, recipe()?.save);
    crate::recording::checkpoint(driver, app, "trailer-before-save").await?;
    crate::templates::unique(driver, &selector)
        .await?
        .click()
        .await?;
    let response = ack(driver, &path, "save", 30).await?;
    write_json(&dir.join("save-response.json"), &response)?;
    wait_on_page(driver, app, id, 30).await?;
    driver.refresh().await?;
    let after = wait(driver, app, id, 30).await?;
    write_json(
        &dir.join("after.json"),
        &json!({"app_id":app,"schema":after}),
    )?;
    Ok(json!({"schema":after,"uploaded_thumbnail":uploaded_thumb}))
}

pub async fn upload(
    driver: &WebDriver,
    app: u32,
    definition: &Upload,
    seconds: u64,
) -> Result<Value> {
    ensure!(
        (1..=3600).contains(&seconds),
        "Timeout must be between 1 and 3600 seconds"
    );
    ensure!(
        !guard(app)?.exists(),
        "Inspect trailers and use trailers-discard after a previous uncertain operation"
    );
    let preview = plan(driver, app, definition).await?;
    let before = &preview["current"];
    let dir = backup(app, before, &serde_json::to_value(definition)?).await?;
    let source = PathBuf::from(preview["file"].as_str().context("Missing video path")?);
    let copy = dir.join(format!(
        "upload.{}",
        source.extension().unwrap().to_string_lossy()
    ));
    std::fs::copy(&source, &copy)?;
    video(&copy).await?;
    let thumb = copy_thumbnail(definition.thumbnail.as_deref(), &dir)?;
    let item = before["item_id"].as_str().context("Missing store item")?;
    let create_path = format!("{}{item}", recipe()?.create_path);
    observe(driver, vec![create_path.clone()]).await?;
    action(driver, "create-name", "", json!(definition.settings.name)).await?;
    let fresh = snapshot_on_page(driver, app, true).await?;
    ensure!(
        comparable(before)? == comparable(&fresh)?,
        "Trailer state changed during preflight; inspect before creating"
    );
    write_json(
        &guard(app)?,
        &json!({"operation":"create_upload","backup":dir,"app_id":app}),
    )?;
    crate::recording::event("trailer.create.begin", json!({"app_id":app,"backup":dir}))?;
    crate::templates::unique(
        driver,
        &format!("{} button[type=submit]", recipe()?.create_form),
    )
    .await?
    .click()
    .await?;
    let response = ack(driver, &create_path, "create", 30).await?;
    write_json(&dir.join("create-response.json"), &response)?;
    let created = snapshot_on_page(driver, app, true).await?;
    let original = cards(before)?;
    let added: Vec<_> = cards(&created)?
        .iter()
        .filter(|c| !original.iter().any(|b| b["id"] == c["id"]))
        .collect();
    ensure!(
        added.len() == 1 && cards(&created)?.len() == cards(before)?.len() + 1,
        "Could not identify exactly one created trailer"
    );
    let id = added[0]["id"]
        .as_str()
        .context("Invalid created ID")?
        .to_string();
    let mut preserved = comparable(&created)?;
    ensure!(
        preserved["trailers"][0]["id"] == id,
        "New trailer was not prepended as expected"
    );
    preserved["trailers"].as_array_mut().unwrap().remove(0);
    ensure!(
        preserved == comparable(before)?,
        "Creation changed other trailers"
    );
    write_json(
        &guard(app)?,
        &json!({"operation":"create_upload","backup":dir,"app_id":app,"trailer_id":id}),
    )?;
    crate::recording::event(
        "trailer.upload.begin",
        json!({"app_id":app,"trailer_id":id,"backup":dir}),
    )?;
    ensure!(
        added[0]["upload_available"] == true
            && added[0]["settings"]["name"] == definition.settings.name,
        "Created trailer is not ready for upload"
    );
    let paths: Vec<_> = [
        "movieuploadbegincloud",
        "movieuploadcompletecloud",
        "converttrailer",
    ]
    .iter()
    .map(|p| format!("/admin/game/{p}/{id}"))
    .collect();
    observe(driver, paths.clone()).await?;
    drop_file(driver, app, &id, &copy, false).await?;
    wait_on_page(driver, app, &id, seconds).await?;
    for path in &paths {
        ack(driver, path, "success", 5).await?;
    }
    write_json(
        &dir.join("upload-response.json"),
        &action(driver, "acks", "", Value::Null).await?,
    )?;
    let configured = configure_on_page(
        driver,
        app,
        &id,
        &definition.settings,
        thumb.as_deref(),
        &dir,
    )
    .await?;
    verify(
        before,
        &configured["schema"],
        &id,
        &definition.settings,
        configured["uploaded_thumbnail"].as_str(),
        true,
    )?;
    let image = save_thumbnail(
        card(&configured["schema"], &id)?["thumbnail"]
            .as_str()
            .context("Missing saved thumbnail")?,
        &dir.join("after-thumbnail.image"),
    )
    .await?;
    write_json(&dir.join("after-thumbnail.json"), &image)?;
    crate::recording::event(
        "trailer.upload.verified",
        json!({"app_id":app,"trailer_id":id,"backup":dir}),
    )?;
    std::fs::remove_file(guard(app)?)?;
    action(driver, "unobserve", "", Value::Null).await?;
    Ok(
        json!({"trailer_id":id,"uploaded":true,"saved":true,"verified_after_reload":true,"published":false,"backup":dir,"schema":configured["schema"]}),
    )
}

fn copy_thumbnail(file: Option<&Path>, dir: &Path) -> Result<Option<PathBuf>> {
    file.map(|file| {
        let source = local_file(file)?;
        thumbnail(&source)?;
        let format = image::guess_format(&std::fs::read(&source)?)?;
        let copy = dir.join(if format == image::ImageFormat::Png {
            "thumbnail-source.png"
        } else {
            "thumbnail-source.jpg"
        });
        std::fs::copy(source, &copy)?;
        thumbnail(&copy)?;
        Ok(copy)
    })
    .transpose()
}

pub async fn configure(
    driver: &WebDriver,
    app: u32,
    id: &str,
    settings: &Settings,
    thumb: Option<&Path>,
) -> Result<Value> {
    ensure!(
        !guard(app)?.exists(),
        "Inspect trailers and use trailers-discard after a previous uncertain operation"
    );
    validate_settings(settings)?;
    if let Some(path) = thumb {
        thumbnail(&local_file(path)?)?;
    }
    let before = inspect(driver, app).await?["schema"].clone();
    let target = card(&before, id)?;
    ensure!(
        target["ready"] == true && target["processing"] == false && target["error"] == false,
        "Trailer is not ready"
    );
    let dir = backup(
        app,
        &before,
        &json!({"trailer_id":id,"settings":settings,"thumbnail":thumb}),
    )
    .await?;
    let thumb = copy_thumbnail(thumb, &dir)?;
    let fresh = snapshot_on_page(driver, app, true).await?;
    ensure!(
        comparable(&before)? == comparable(&fresh)?,
        "Trailer state changed during preflight; inspect before configuring"
    );
    write_json(
        &guard(app)?,
        &json!({"operation":"configure","backup":dir,"app_id":app,"trailer_id":id}),
    )?;
    crate::recording::event(
        "trailer.configure.begin",
        json!({"app_id":app,"trailer_id":id,"backup":dir}),
    )?;
    let configured = configure_on_page(driver, app, id, settings, thumb.as_deref(), &dir).await?;
    verify(
        &before,
        &configured["schema"],
        id,
        settings,
        configured["uploaded_thumbnail"].as_str(),
        false,
    )?;
    let image = save_thumbnail(
        card(&configured["schema"], id)?["thumbnail"]
            .as_str()
            .context("Missing saved thumbnail")?,
        &dir.join("after-thumbnail.image"),
    )
    .await?;
    write_json(&dir.join("after-thumbnail.json"), &image)?;
    crate::recording::event(
        "trailer.configure.verified",
        json!({"app_id":app,"trailer_id":id,"backup":dir}),
    )?;
    std::fs::remove_file(guard(app)?)?;
    action(driver, "unobserve", "", Value::Null).await?;
    Ok(
        json!({"trailer_id":id,"saved":true,"verified_after_reload":true,"published":false,"backup":dir,"schema":configured["schema"]}),
    )
}

fn delete_target<'a>(before: &'a Value, id: &str, expected_name: &str) -> Result<&'a Value> {
    let target = card(before, id)?;
    ensure!(
        !expected_name.is_empty() && target["settings"]["name"] == expected_name,
        "Trailer name does not match expected_name; inspect the exact ID and name"
    );
    ensure!(
        target["ready"] == true && target["processing"] == false && target["error"] == false,
        "Only a ready converted trailer can be deleted by this adapter"
    );
    ensure!(
        !cards(before)?
            .iter()
            .any(|c| c["id"] != id && c["base"] == id),
        "Another trailer uses this one as its base; base association editing needs a separate adapter"
    );
    Ok(target)
}

fn verify_delete(before: &Value, after: &Value, id: &str) -> Result<()> {
    card(before, id)?;
    let mut expected = comparable(before)?;
    expected["trailers"]
        .as_array_mut()
        .unwrap()
        .retain(|c| c["id"] != id);
    ensure!(
        expected == comparable(after)?,
        "Deletion readback mismatch: target remains, another trailer changed or list order changed"
    );
    Ok(())
}

async fn confirm_delete(driver: &WebDriver) -> Result<()> {
    let prompt = driver.get_alert_text().await.context(
        "Expected native trailer deletion confirmation did not appear; inspect before retrying",
    )?;
    if prompt != recipe()?.delete_confirmation {
        driver.dismiss_alert().await?;
        anyhow::bail!("Unexpected trailer deletion confirmation; dismissed without accepting");
    }
    driver.accept_alert().await?;
    Ok(())
}

pub async fn delete(driver: &WebDriver, app: u32, id: &str, expected_name: &str) -> Result<Value> {
    ensure!(
        !guard(app)?.exists(),
        "Inspect trailers and backups before clearing a previous uncertain operation"
    );
    let before = inspect(driver, app).await?["schema"].clone();
    delete_target(&before, id, expected_name)?;
    ensure!(
        before["processing"] == false && cards(&before)?.iter().all(|c| c["processing"] == false),
        "Trailer editor is busy"
    );
    let dir = backup(
        app,
        &before,
        &json!({"operation":"delete","trailer_id":id,"expected_name":expected_name}),
    )
    .await?;
    let current = snapshot_on_page(driver, app, true).await?;
    ensure!(
        comparable(&before)? == comparable(&current)?,
        "Trailer state changed during deletion preflight"
    );
    delete_target(&current, id, expected_name)?;
    let path = format!(
        "{}{}",
        recipe()?.save_path,
        current["item_id"].as_str().context("Missing item")?
    );
    observe(driver, vec![path.clone()]).await?;
    let button = crate::templates::unique(
        driver,
        &format!("{} #movie_{} {}", recipe()?.root, id, recipe()?.delete),
    )
    .await?;
    ensure!(
        button.is_displayed().await? && button.is_enabled().await?,
        "Native trailer Delete control is unavailable"
    );
    crate::recording::checkpoint(driver, app, "trailer-delete-before").await?;
    write_json(
        &guard(app)?,
        &json!({"operation":"delete","app_id":app,"trailer_id":id,"expected_name":expected_name,"backup":dir}),
    )?;
    crate::recording::event(
        "trailer.delete.begin",
        json!({"app_id":app,"trailer_id":id,"backup":dir}),
    )?;
    button.click().await?;
    confirm_delete(driver).await?;
    let response = ack(driver, &path, "save", 30).await?;
    write_json(&dir.join("delete-response.json"), &response)?;
    driver.refresh().await?;
    let after = inspect(driver, app).await?["schema"].clone();
    write_json(
        &dir.join("after.json"),
        &json!({"app_id":app,"schema":after}),
    )?;
    verify_delete(&before, &after, id)?;
    crate::recording::event(
        "trailer.delete.verified",
        json!({"app_id":app,"trailer_id":id,"backup":dir}),
    )?;
    action(driver, "unobserve", "", Value::Null).await?;
    std::fs::remove_file(guard(app)?)?;
    Ok(
        json!({"deleted":true,"trailer_id":id,"expected_name":expected_name,"verified_after_reload":true,"published":false,"backup":dir,"schema":after}),
    )
}

pub async fn smoke(driver: &WebDriver) -> Result<()> {
    driver
        .goto("data:text/html,<title>Offline trailer fixture</title>")
        .await?;
    driver
        .execute(
            include_str!("trailer_fixture.js"),
            vec![serde_json::to_value(recipe()?)?],
        )
        .await?;
    let before = snapshot_on_page(driver, 42, false).await?;
    ensure!(
        snapshot_on_page(driver, 43, true).await.is_err(),
        "Trailer page accepted another identity"
    );
    ensure!(
        !before.to_string().contains("offline-fixture"),
        "Trailer snapshot leaked a token"
    );
    let settings = Settings {
        name: "Fixture trailer".into(),
        category: "1".into(),
        language: "english".into(),
        visible: true,
        highlighted: false,
        all_ages: true,
    };
    observe(driver, vec!["/admin/game/moviecreate/7".into()]).await?;
    action(driver, "create-name", "", json!(settings.name)).await?;
    crate::templates::unique(driver, "#CreateMovieForm button")
        .await?
        .click()
        .await?;
    ack(driver, "/admin/game/moviecreate/7", "create", 5).await?;
    let created = snapshot_on_page(driver, 42, false).await?;
    ensure!(
        card(&created, "102")?["upload_available"] == true,
        "Created fixture is not uploadable"
    );
    let file = crate::paths::runtime()?.join("fixture-trailer.mp4");
    std::fs::write(&file, b"offline video transport fixture")?;
    observe(
        driver,
        [
            "movieuploadbegincloud",
            "movieuploadcompletecloud",
            "converttrailer",
        ]
        .map(|p| format!("/admin/game/{p}/102"))
        .to_vec(),
    )
    .await?;
    action(driver, "drop-input", "102", Value::Null).await?;
    crate::templates::unique(driver, "#steamproject_trailer_file")
        .await?
        .send_keys(file.to_str().context("Invalid fixture path")?)
        .await?;
    action(driver,"drop","102",json!({"name":"fixture-trailer.mp4","bytes":std::fs::metadata(&file)?.len(),"thumbnail":false})).await?;
    for p in [
        "movieuploadbegincloud",
        "movieuploadcompletecloud",
        "converttrailer",
    ] {
        ack(driver, &format!("/admin/game/{p}/102"), "success", 5).await?;
    }
    for _ in 0..50 {
        if card(&snapshot_on_page(driver, 42, false).await?, "102")?["ready"] == true {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    let png = crate::paths::runtime()?.join("fixture-trailer-thumbnail.png");
    image::DynamicImage::new_rgb8(1920, 1080).save(&png)?;
    thumbnail(&png)?;
    observe(driver, vec!["/admin/game/moviesetdata/7".into()]).await?;
    action(driver, "drop-input", "102", Value::Null).await?;
    crate::templates::unique(driver, "#steamproject_trailer_file")
        .await?
        .send_keys(png.to_str().context("Invalid fixture path")?)
        .await?;
    action(driver,"drop","102",json!({"name":"fixture-trailer-thumbnail.png","bytes":std::fs::metadata(&png)?.len(),"thumbnail":true})).await?;
    ack(driver, "/admin/game/moviesetdata/7", "thumbnail", 5).await?;
    action(driver, "settings", "102", serde_json::to_value(&settings)?).await?;
    let filled = snapshot_on_page(driver, 42, false).await?;
    let css = card(&filled, "102")?["thumbnail"]
        .as_str()
        .context("No fixture thumbnail")?
        .to_string();
    verify(&before, &filled, "102", &settings, Some(&css), true)?;
    observe(driver, vec!["/admin/game/moviesetdata/7".into()]).await?;
    crate::templates::unique(driver, "#movie_102 button[name=trailer_action]")
        .await?
        .click()
        .await?;
    ack(driver, "/admin/game/moviesetdata/7", "save", 5).await?;
    let saved = driver
        .execute("return window.fixtureSaved['102']", vec![])
        .await?;
    ensure!(
        saved.json()["app[movie][category]"] == "1"
            && saved.json()["app[name]"] == settings.name
            && saved.json()["highlighted"] == "",
        "Native Save did not serialize desired values"
    );
    let acks = action(driver, "acks", "", Value::Null).await?;
    ensure!(
        !acks.to_string().contains("offline-fixture"),
        "Acknowledgements leaked credentials"
    );
    let before_delete = snapshot_on_page(driver, 42, false).await?;
    delete_target(&before_delete, "102", &settings.name)?;
    let delete_button =
        crate::templates::unique(driver, "#movie_102 .movie_uploaded_ui button.movie_delete")
            .await?;
    delete_button.click().await?;
    ensure!(
        driver.get_alert_text().await? == recipe()?.delete_confirmation,
        "Native deletion confirmation changed"
    );
    driver.dismiss_alert().await?;
    ensure!(
        comparable(&snapshot_on_page(driver, 42, false).await?)? == comparable(&before_delete)?,
        "Cancel changed trailer data"
    );
    observe(driver, vec!["/admin/game/moviesetdata/7".into()]).await?;
    delete_button.click().await?;
    confirm_delete(driver).await?;
    ack(driver, "/admin/game/moviesetdata/7", "save", 5).await?;
    let after_delete = snapshot_on_page(driver, 42, false).await?;
    verify_delete(&before_delete, &after_delete, "102")?;
    let deleted = driver
        .execute("return fixtureSaved['102'].delete_trailer", vec![])
        .await?;
    ensure!(
        deleted.json() == "delete",
        "Native deletion marker was not submitted"
    );
    driver.execute("document.body.insertAdjacentHTML('beforeend',`<button id='unexpected_confirm' onclick=\"return confirm('Unexpected confirmation');\">Test</button>`)",vec![]).await?;
    crate::templates::unique(driver, "#unexpected_confirm")
        .await?
        .click()
        .await?;
    ensure!(
        confirm_delete(driver).await.is_err(),
        "Unexpected confirmation was accepted"
    );
    driver.execute("document.querySelector('#unexpected_confirm').remove();document.querySelector('#trailer_list').insertAdjacentHTML('afterbegin',fixtureRenderCard('102','Fixture trailer',true));RegisterMovieDragDrop();",vec![]).await?;
    for (script, message) in [
        (
            "document.querySelector('#movie_102 form').action='https://example.invalid/publish'",
            "wrong Save destination",
        ),
        (
            "document.querySelector('#movie_102 [name=\"app[name]\"]').type='password'",
            "changed input type",
        ),
        (
            "document.querySelector('#movie_102').setAttribute('baseitemid','99')",
            "wrong store item",
        ),
        (
            "document.querySelector('#movie_102 form').append(document.querySelector('#movie_102 [name=\"app[name]\"]').cloneNode())",
            "ambiguous field",
        ),
        (
            "window.OnMovieDrop=function(){}",
            "changed native upload handler",
        ),
        (
            "document.querySelector('#movie_102 .movie_delete').setAttribute('onclick','return ReplaceMovie(this);')",
            "changed native Delete control",
        ),
    ] {
        driver.execute(script, vec![]).await?;
        ensure!(
            snapshot_on_page(driver, 42, false).await.is_err(),
            "Trailer fixture accepted {message}"
        );
        driver
            .execute(
                include_str!("trailer_fixture.js"),
                vec![serde_json::to_value(recipe()?)?],
            )
            .await?;
        // Restore the new card for the next independent rejection check.
        driver.execute("document.querySelector('#trailer_list').insertAdjacentHTML('afterbegin',fixtureRenderCard('102','Fixture trailer',true));RegisterMovieDragDrop();",vec![]).await?;
        snapshot_on_page(driver, 42, false).await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn settings() -> Settings {
        Settings {
            name: "Example".into(),
            category: "1".into(),
            language: "english".into(),
            visible: true,
            highlighted: true,
            all_ages: true,
        }
    }
    fn row(id: &str) -> Value {
        json!({"id":id,"settings":settings(),"base":"","allowed_countries":"","restricted_countries":"","thumbnail":"url(\"https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/42/asset/movie_232x130.jpg?t=1\")","ready":true,"processing":false,"error":false,"preview":"available"})
    }
    #[test]
    fn rejects_incomplete_or_unsafe_settings() {
        for bad in ["", " padded ", "line\nbreak", "Unicode\u{2014}dash"] {
            let mut s = settings();
            s.name = bad.into();
            assert!(validate_settings(&s).is_err());
        }
        let mut s = settings();
        s.category = "0".into();
        assert!(validate_settings(&s).is_err());
        s = settings();
        s.language = "unknown".into();
        assert!(validate_settings(&s).is_err());
        s = settings();
        s.visible = false;
        assert!(validate_settings(&s).is_err());
        assert!(
            serde_json::from_value::<Settings>(
                json!({"name":"Example","category":"1","language":"english"})
            )
            .is_err()
        );
    }
    #[test]
    fn verifies_order_other_trailers_and_restrictions() {
        let before = json!({"item_id":"7","trailers":[row("101")]});
        let mut after = json!({"item_id":"7","trailers":[row("102"),row("101")]});
        assert!(verify(&before, &after, "102", &settings(), None, true).is_ok());
        after["trailers"][1]["settings"]["name"] = json!("Changed");
        assert!(verify(&before, &after, "102", &settings(), None, true).is_err());
        after["trailers"][1] = row("101");
        after["trailers"][0]["base"] = json!("101");
        assert!(verify(&before, &after, "102", &settings(), None, true).is_err());
        let mut edited = before.clone();
        edited["trailers"][0]["allowed_countries"] = json!("US");
        assert!(verify(&before, &edited, "101", &settings(), None, false).is_err());
        edited = before.clone();
        edited["trailers"][0]["thumbnail"] = json!(
            "url(\"https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/42/asset/movie_232x130.jpg?t=2\")"
        );
        assert!(verify(&before, &edited, "101", &settings(), None, false).is_ok());
        edited["trailers"][0]["ready"] = json!(false);
        assert!(verify(&before, &edited, "101", &settings(), None, false).is_err());
    }
    #[test]
    fn rejects_untrusted_thumbnail_urls() {
        for css in [
            "url(https://example.invalid/a.jpg)",
            "url(http://shared.fastly.steamstatic.com/steam/apps/42/a.jpg)",
            "url(https://shared.fastly.steamstatic.com/steam/apps/42/a.jpg?token=private)",
        ] {
            assert!(image_url(css).is_err());
        }
    }
    #[test]
    fn rejects_trailer_recipe_write_route_drift() {
        let source = include_str!("../templates/store.toml");
        assert!(
            crate::templates::parse(&source.replace(
                "create_path = \"/admin/game/moviecreate/\"",
                "create_path = \"/admin/game/publish/\""
            ))
            .is_err()
        );
        assert!(
            crate::templates::parse(&source.replace(
                "save_path = \"/admin/game/moviesetdata/\"",
                "save_path = \"/admin/game/moviedelete/\""
            ))
            .is_err()
        );
        assert!(
            crate::templates::parse(&source.replace(
                "video_drop = \".movie_upload_ui .drag_and_drop\"",
                "video_drop = \".other\""
            ))
            .is_err()
        );
    }
    #[test]
    fn deletion_requires_exact_name_and_preserves_all_other_records() {
        let before = json!({"item_id":"7","trailers":[row("102"),row("101")]});
        assert!(delete_target(&before, "102", "Example").is_ok());
        assert!(delete_target(&before, "102", "Different").is_err());
        assert!(delete_target(&before, "999", "Example").is_err());
        let after = json!({"item_id":"7","trailers":[row("101")]});
        assert!(verify_delete(&before, &after, "102").is_ok());
        assert!(verify_delete(&before, &before, "102").is_err());
        let mut wrong = after.clone();
        wrong["trailers"][0]["settings"]["category"] = json!("2");
        assert!(verify_delete(&before, &wrong, "102").is_err());
        let mut linked = before.clone();
        linked["trailers"][1]["base"] = json!("102");
        assert!(delete_target(&linked, "102", "Example").is_err());
        let mut busy = before.clone();
        busy["trailers"][0]["ready"] = json!(false);
        assert!(delete_target(&busy, "102", "Example").is_err());
    }
}
