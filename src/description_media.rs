//! Store description media ("Upload Custom Images"): localized MP4/WebM asset groups.
//!
//! Files named `<group>_<steam language>.<ext>` are grouped by the native uploader.
//! The adapter stages private copies through the native file input, checks the
//! native group and language recognition, presses the native Upload button and
//! verifies the complete asset list after reload. It never edits description text,
//! replaces an existing language or publishes the store page.
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use thirtyfour::prelude::*;

#[derive(Clone, Debug, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    /// Asset group base name, for example `gameplay_loop` (lowercase letters, digits, `_`, `-`).
    pub group: String,
    /// One video per Steam language API code (for example `german`, `schinese`, `latam`).
    pub files: Vec<MediaFile>,
}

#[derive(Clone, Debug, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MediaFile {
    pub language: String,
    /// Local MP4 or WebM path; `~/` is expanded.
    pub file: PathBuf,
}

fn recipe() -> Result<crate::templates::DescriptionMedia> {
    crate::templates::load()?
        .description_media
        .context("No reviewed description media recipe")
}

fn app_dir(app: u32) -> Result<PathBuf> {
    Ok(crate::paths::config(app)?
        .parent()
        .context("Missing app directory")?
        .to_path_buf())
}

fn guard(app: u32) -> Result<PathBuf> {
    Ok(app_dir(app)?.join("description-media-operation.json"))
}

fn write(path: &Path, value: &Value) -> Result<()> {
    std::fs::write(path, serde_json::to_vec_pretty(value)?)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

fn expand(path: &Path) -> Result<PathBuf> {
    let path = if let Ok(rest) = path.strip_prefix("~") {
        dirs::home_dir().context("Missing home directory")?.join(rest)
    } else {
        path.to_path_buf()
    };
    path.canonicalize()
        .with_context(|| format!("Cannot open {}", path.display()))
}

fn valid_group(group: &str) -> bool {
    (1..=64).contains(&group.len())
        && group
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_' || c == b'-')
        && group.as_bytes()[0].is_ascii_alphanumeric()
}

fn valid_language(language: &str) -> bool {
    (2..=32).contains(&language.len())
        && language
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c == b'_')
}

async fn probe(path: &Path) -> Result<Value> {
    let output = tokio::time::timeout(
        std::time::Duration::from_secs(30),
        tokio::process::Command::new("ffprobe")
            .kill_on_drop(true)
            .args([
                "-v",
                "error",
                "-show_entries",
                "stream=codec_type,codec_name,width,height:format=duration,format_name",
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
        "ffprobe could not read {}; install ffprobe and use a valid video",
        path.display()
    );
    let probe: Value = serde_json::from_slice(&output.stdout)?;
    let video = probe["streams"]
        .as_array()
        .and_then(|a| a.iter().find(|s| s["codec_type"] == "video"))
        .context("No video stream")?;
    let width = video["width"].as_u64().unwrap_or(0);
    let height = video["height"].as_u64().unwrap_or(0);
    let duration = probe["format"]["duration"]
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0);
    ensure!(
        width > 0 && height > 0 && duration.is_finite() && duration > 0.0,
        "Video {} has no positive size or duration",
        path.display()
    );
    Ok(json!({"width":width,"height":height,"duration":duration,"codec":video["codec_name"],"format":probe["format"]["format_name"]}))
}

/// Offline checks: names, languages, formats, duration and one shared size.
async fn validate(definition: &Definition) -> Result<Vec<Value>> {
    let p = recipe()?;
    ensure!(
        valid_group(&definition.group),
        "Group must be 1..64 lowercase letters, digits, '_' or '-'"
    );
    ensure!(
        (1..=p.max_files).contains(&definition.files.len()),
        "Supply 1..{} files",
        p.max_files
    );
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for f in &definition.files {
        ensure!(
            valid_language(&f.language),
            "Use Steam language API codes such as german or schinese"
        );
        ensure!(
            seen.insert(f.language.clone()),
            "Duplicate language {}",
            f.language
        );
        ensure!(
            !definition.group.ends_with(&format!("_{}", f.language)),
            "Group name must not end with a language suffix"
        );
        let file = expand(&f.file)?;
        let extension = file
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        ensure!(
            p.extensions.contains(&extension),
            "{} is not one of the supported formats {:?}",
            file.display(),
            p.extensions
        );
        let bytes = std::fs::metadata(&file)?.len();
        ensure!(
            bytes > 0 && bytes <= p.max_bytes,
            "{} must be nonempty and at most {} bytes (adapter limit)",
            file.display(),
            p.max_bytes
        );
        let info = probe(&file).await?;
        ensure!(
            info["duration"].as_f64().unwrap() <= p.max_seconds,
            "{} is longer than {} seconds",
            file.display(),
            p.max_seconds
        );
        out.push(json!({
            "language":f.language,"source":file,"bytes":bytes,"extension":extension,
            "upload_name":format!("{}_{}.{}",definition.group,f.language,extension),
            "width":info["width"],"height":info["height"],"duration":info["duration"],"codec":info["codec"],
        }));
    }
    let sizes: BTreeSet<_> = out
        .iter()
        .map(|v| (v["width"].as_u64(), v["height"].as_u64()))
        .collect();
    ensure!(
        sizes.len() == 1,
        "All files of one group must have the same dimensions"
    );
    Ok(out)
}

async fn call(driver: &WebDriver, app: u32, action: &str, payload: Value) -> Result<ScriptRet> {
    let page = crate::templates::load()?.page;
    Ok(driver
        .execute(
            include_str!("description_media.js"),
            vec![
                json!(recipe()?),
                json!({"origin":page.origin,"path_prefix":page.path_prefix}),
                json!(app),
                json!(action),
                payload,
            ],
        )
        .await?)
}

async fn value(driver: &WebDriver, app: u32, action: &str, payload: Value) -> Result<Value> {
    Ok(call(driver, app, action, payload).await?.json().clone())
}

fn asset_url(app: u32, raw: &str) -> Result<reqwest::Url> {
    let u = reqwest::Url::parse(raw)?;
    ensure!(
        u.scheme() == "https"
            && matches!(
                u.host_str(),
                Some("shared.fastly.steamstatic.com" | "shared.akamai.steamstatic.com")
            )
            && u.path()
                .starts_with(&format!("/store_item_assets/steam/apps/{app}/extras/"))
            && u.username().is_empty()
            && u.password().is_none()
            && u.query().is_none()
            && u.fragment().is_none(),
        "Unrecognized description media URL"
    );
    Ok(u)
}

/// Read the editor's asset list once React has rendered a consistent state.
async fn snapshot(driver: &WebDriver, app: u32) -> Result<Value> {
    let mut last = Value::Null;
    let mut stable = 0;
    for _ in 0..100 {
        crate::store::identity(driver, app).await?;
        let read = value(driver, app, "read", Value::Null).await?;
        if read["consistent"] == true && read == last {
            stable += 1;
            if stable >= 2 {
                for asset in read["assets"].as_array().context("Invalid asset list")? {
                    for encodings in asset["images"]
                        .as_object()
                        .context("Invalid asset images")?
                        .values()
                    {
                        for e in encodings.as_array().context("Invalid encodings")? {
                            asset_url(app, e["url"].as_str().context("Missing asset URL")?)?;
                        }
                    }
                }
                return Ok(read);
            }
        } else {
            stable = 0;
        }
        last = read;
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    }
    bail!("Description media list did not settle; review the page before retrying")
}

/// Open the description tab of the active app's store editor and wait for the widget.
async fn open(driver: &WebDriver, app: u32) -> Result<Value> {
    let t = crate::templates::load()?;
    if crate::store::identity(driver, app).await.is_err() {
        driver
            .goto(format!("{}{}{}", t.page.origin, t.page.entry_path, app))
            .await?;
        let mut ok = false;
        for _ in 0..150 {
            if crate::store::identity(driver, app).await.is_ok() {
                ok = true;
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        ensure!(
            ok,
            "Store editor did not load; sign in manually or review the recipe"
        );
    }
    crate::browser::tab(driver, app, "description").await?;
    snapshot(driver, app).await
}

pub async fn inspect(driver: &WebDriver, app: u32) -> Result<Value> {
    let read = open(driver, app).await?;
    crate::recording::checkpoint(driver, app, "description-media-read").await?;
    let p = recipe()?;
    Ok(json!({
        "app_id":app,"assets":read["assets"],"languages":read["languages"],
        "queued":read["queue"].as_array().map_or(0,|a|a.len()),
        "formats":p.extensions,"max_seconds":p.max_seconds,
        "bbcode_reference":"Use the asset reference without extension; Steam picks the viewer's language from the group.",
        "published":false,
    }))
}

/// Compare the plan with the current list: languages must be supported and new.
fn check_plan(definition: &Definition, files: &[Value], read: &Value) -> Result<Value> {
    let labels = read["languages"]
        .as_object()
        .context("Missing language list")?;
    let existing = read["assets"]
        .as_array()
        .context("Missing asset list")?
        .iter()
        .find(|a| a["name"] == definition.group.as_str());
    let present: BTreeSet<String> = existing
        .and_then(|a| a["images"].as_object())
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    // The reviewed native language IDs must explain every existing group exactly.
    let ids = &recipe()?.language_ids;
    for group in read["groups"].as_array().context("Missing native groups")? {
        let native: BTreeSet<String> = group["languages"]
            .as_array()
            .context("Invalid native group")?
            .iter()
            .map(|id| {
                ids.iter()
                    .find(|(_, v)| Some(u64::from(**v)) == id.as_u64())
                    .map(|(k, _)| k.clone())
                    .with_context(|| format!("Unreviewed native language ID {id}"))
            })
            .collect::<Result<_>>()?;
        let listed: BTreeSet<String> = read["assets"]
            .as_array()
            .and_then(|a| a.iter().find(|a| a["name"] == group["name"]))
            .and_then(|a| a["images"].as_object())
            .map(|m| m.keys().cloned().collect())
            .context("Native group without a listed asset")?;
        ensure!(
            native == listed,
            "Native language IDs of group {} do not match its languages",
            group["name"]
        );
    }
    for f in &definition.files {
        ensure!(
            ids.contains_key(&f.language),
            "No reviewed native language ID for {}",
            f.language
        );
        ensure!(
            labels.contains_key(&f.language),
            "Language {} is not offered by this store page",
            f.language
        );
        ensure!(
            !present.contains(&f.language),
            "Group {} already has {}; replacement is not supported by this adapter",
            definition.group,
            f.language
        );
    }
    if existing.is_some() {
        let group = read["groups"]
            .as_array()
            .and_then(|g| g.iter().find(|g| g["name"] == definition.group.as_str()))
            .context("Native group list does not contain the asset")?;
        let size = &group["size"];
        ensure!(
            size["width"] == files[0]["width"] && size["height"] == files[0]["height"],
            "Existing group is {}x{}; new files are {}x{}",
            size["width"],
            size["height"],
            files[0]["width"],
            files[0]["height"]
        );
    }
    Ok(json!({
        "group":definition.group,"existing_group":existing.is_some(),
        "existing_languages":present,"reference":format!("{}{}",recipe()?.asset_prefix,definition.group),
        "files":files.iter().map(|f|json!({"language":f["language"],"label":labels[f["language"].as_str().unwrap()],"source":f["source"],"upload_name":f["upload_name"],"width":f["width"],"height":f["height"],"duration":f["duration"],"bytes":f["bytes"]})).collect::<Vec<_>>(),
    }))
}

async fn clear(driver: &WebDriver, app: u32) -> Result<()> {
    value(driver, app, "clear", Value::Null).await?;
    for _ in 0..50 {
        if value(driver, app, "count", Value::Null).await?.as_u64() == Some(0) {
            return Ok(());
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    bail!("Native upload queue did not clear")
}

/// Select private copies through the native input and check native recognition.
async fn stage(
    driver: &WebDriver,
    app: u32,
    definition: &Definition,
    files: &[Value],
    copies: &[PathBuf],
) -> Result<Value> {
    let input = call(driver, app, "input", Value::Null).await?.element()?;
    let joined = copies
        .iter()
        .map(|c| c.to_str().context("Invalid file path"))
        .collect::<Result<Vec<_>>>()?
        .join("\n");
    input.send_keys(joined).await?;
    let result = check_queue(driver, app, definition, files).await;
    if result.is_err() {
        // Files were only selected locally; the native Clear empties the queue.
        clear(driver, app).await?;
    }
    result
}

async fn check_queue(
    driver: &WebDriver,
    app: u32,
    definition: &Definition,
    files: &[Value],
) -> Result<Value> {
    let mut rows = Value::Null;
    for _ in 0..600 {
        rows = value(driver, app, "queue", Value::Null).await?;
        let a = rows.as_array().context("Invalid native queue")?;
        if a.len() == files.len()
            && a.iter().all(|r| {
                r["width"].as_u64().unwrap_or(0) > 0 && r["language_label"].is_string()
            })
        {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    {
        let a = rows.as_array().context("Invalid native queue")?;
        ensure!(a.len() == files.len(), "Native queue did not load all files");
        let mut ids = BTreeSet::new();
        for f in files {
            let name = f["upload_name"].as_str().unwrap();
            let row = a
                .iter()
                .find(|r| r["filename"] == name)
                .with_context(|| format!("{name} missing from native queue"))?;
            let language = f["language"].as_str().unwrap();
            let id = recipe()?
                .language_ids
                .get(language)
                .copied()
                .with_context(|| format!("No reviewed native language ID for {language}"))?;
            ensure!(
                row["status"] == "pending"
                    && row["error"].is_null()
                    && row["needs_crop"] == false
                    && row["warnings"].as_array().is_some_and(|w| w.is_empty()),
                "Native uploader rejected {name}: {row}"
            );
            ensure!(
                row["group"] == definition.group.as_str(),
                "Native uploader grouped {name} as {} instead of {}",
                row["group"],
                definition.group
            );
            ensure!(
                row["language_id"] == id && row["language_label"].is_string(),
                "Native uploader recognized {name} as {} ({}) instead of {language}",
                row["language_label"],
                row["language_id"]
            );
            ensure!(
                row["size"] == f["bytes"]
                    && row["width"] == f["width"]
                    && row["height"] == f["height"],
                "Native preview of {name} differs from the source"
            );
            ensure!(
                ids.insert(row["language_id"].to_string()),
                "Two files share one native language"
            );
        }
    }
    Ok(rows)
}

fn copy_sources(dir: &Path, files: &[Value]) -> Result<Vec<PathBuf>> {
    let upload = dir.join("upload");
    crate::paths::private_dir(&upload)?;
    files
        .iter()
        .map(|f| {
            let target = upload.join(f["upload_name"].as_str().unwrap());
            std::fs::copy(f["source"].as_str().unwrap(), &target)?;
            Ok(target)
        })
        .collect()
}

fn stamp_dir(app: u32, kind: &str) -> Result<PathBuf> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let dir = app_dir(app)?.join(kind).join(stamp.to_string());
    crate::paths::private_dir(&dir)?;
    Ok(dir)
}

/// Validate files, compare with the current list and stage/clear them natively.
/// Nothing is sent to Steam: the native Clear button empties the local queue.
pub async fn plan(driver: &WebDriver, app: u32, definition: &Definition) -> Result<Value> {
    ensure!(
        !guard(app)?.exists(),
        "Uncertain description media upload; inspect description-media and backups before description-media-discard"
    );
    let files = validate(definition).await?;
    let read = open(driver, app).await?;
    ensure!(
        read["queue"].as_array().is_some_and(|a| a.is_empty()),
        "The native upload queue already holds files; upload or clear them manually first"
    );
    let preview = check_plan(definition, &files, &read)?;
    let dir = stamp_dir(app, "description-media-plans")?;
    let copies = copy_sources(&dir, &files)?;
    let rows = stage(driver, app, definition, &files, &copies).await?;
    crate::recording::checkpoint(driver, app, "description-media-plan-staged").await?;
    clear(driver, app).await?;
    std::fs::remove_dir_all(dir.join("upload"))?;
    write(
        &dir.join("plan.json"),
        &json!({"preview":preview,"native_queue":rows}),
    )?;
    Ok(json!({"preview":preview,"native_check":"staged and cleared","uploaded":false,"plan":dir}))
}

async fn download(app: u32, url: &str, path: &Path) -> Result<()> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(120))
        .build()?;
    let mut response = client
        .get(asset_url(app, url)?)
        .send()
        .await?
        .error_for_status()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        ensure!(
            bytes.len() + chunk.len() <= 500_000_000,
            "Converted asset exceeds 500 MB"
        );
        bytes.extend_from_slice(&chunk);
    }
    ensure!(!bytes.is_empty(), "Empty converted asset");
    write_bytes(path, &bytes)
}

fn write_bytes(path: &Path, bytes: &[u8]) -> Result<()> {
    std::fs::write(path, bytes)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

fn assets_by_name(read: &Value) -> BTreeMap<String, Value> {
    read["assets"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|v| (v["name"].as_str().unwrap_or("").to_string(), v.clone()))
                .collect()
        })
        .unwrap_or_default()
}

/// Every other group and language must be unchanged; requested languages must be new.
fn verify_list(definition: &Definition, before: &Value, after: &Value) -> Result<()> {
    let before = assets_by_name(before);
    let after = assets_by_name(after);
    ensure!(
        before.keys().all(|k| after.contains_key(k)),
        "An existing description asset disappeared"
    );
    for (name, asset) in &after {
        if name != &definition.group {
            ensure!(
                before.get(name) == Some(asset),
                "Unrelated description asset {name} changed"
            );
        }
    }
    let group = after
        .get(&definition.group)
        .context("Uploaded group is missing after reload")?;
    let images = group["images"].as_object().context("Invalid group images")?;
    let old = before
        .get(&definition.group)
        .and_then(|g| g["images"].as_object().cloned())
        .unwrap_or_default();
    for (language, encodings) in &old {
        ensure!(
            images.get(language) == Some(encodings),
            "Existing {language} version changed"
        );
    }
    let requested: BTreeSet<_> = definition.files.iter().map(|f| f.language.as_str()).collect();
    for language in images.keys() {
        ensure!(
            old.contains_key(language) || requested.contains(language.as_str()),
            "Unexpected language {language} in the group"
        );
    }
    for language in &requested {
        let encodings = images
            .get(*language)
            .and_then(|e| e.as_array())
            .with_context(|| format!("{language} version missing after reload"))?;
        ensure!(
            encodings
                .iter()
                .any(|e| e["extension"] == "mp4" || e["extension"] == "webm"),
            "{language} version has no video encoding"
        );
    }
    Ok(())
}

pub async fn upload(
    driver: &WebDriver,
    app: u32,
    definition: &Definition,
    timeout_seconds: Option<u64>,
) -> Result<Value> {
    ensure!(
        !guard(app)?.exists(),
        "Uncertain description media upload; inspect description-media and backups before description-media-discard"
    );
    let timeout = timeout_seconds.unwrap_or(1800);
    ensure!(
        (60..=7200).contains(&timeout),
        "timeout_seconds must be 60..7200"
    );
    let files = validate(definition).await?;
    let before = open(driver, app).await?;
    ensure!(
        before["queue"].as_array().is_some_and(|a| a.is_empty()),
        "The native upload queue already holds files; upload or clear them manually first"
    );
    let preview = check_plan(definition, &files, &before)?;
    let dir = stamp_dir(app, "description-media-backups")?;
    write(
        &dir.join("before.json"),
        &json!({"app_id":app,"read":before,"request":definition,"preview":preview}),
    )?;
    let copies = copy_sources(&dir, &files)?;
    let rows = stage(driver, app, definition, &files, &copies).await?;
    write(&dir.join("staged.json"), &rows)?;
    crate::recording::checkpoint(driver, app, "description-media-staged").await?;
    write(
        &guard(app)?,
        &json!({"app_id":app,"backup":dir,"group":definition.group,"status":"upload_attempted"}),
    )?;
    crate::recording::event(
        "description.media.upload.begin",
        json!({"group":definition.group,"files":files.len(),"backup":dir}),
    )?;
    value(driver, app, "upload", json!({"count":files.len()})).await?;
    let started = std::time::Instant::now();
    let mut statuses = Value::Null;
    loop {
        statuses = value(driver, app, "queue", Value::Null)
            .await
            .unwrap_or(statuses);
        let rows = statuses.as_array().cloned().unwrap_or_default();
        let done = !rows.is_empty()
            && rows
                .iter()
                .all(|r| r["status"] == "success" || r["status"] == "failed");
        if done {
            break;
        }
        if started.elapsed().as_secs() > timeout {
            write(&dir.join("upload-status.json"), &statuses)?;
            bail!(
                "Native conversion did not finish within {timeout} s; inspect description-media and {} before discard",
                dir.display()
            );
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
    write(&dir.join("upload-status.json"), &statuses)?;
    crate::recording::checkpoint(driver, app, "description-media-uploaded").await?;
    let failed: Vec<_> = statuses
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["status"] != "success")
        .map(|r| json!({"file":r["filename"],"message":r["message"]}))
        .collect();
    ensure!(
        failed.is_empty(),
        "Native upload reported failures {failed:?}; inspect description-media and {} before discard",
        dir.display()
    );
    // The native uploader refreshes its list after the last completion; then reload.
    tokio::time::sleep(std::time::Duration::from_secs(3)).await;
    driver.refresh().await?;
    let after = open(driver, app).await?;
    write(&dir.join("after.json"), &json!({"app_id":app,"read":after}))?;
    verify_list(definition, &before, &after)?;
    let group = assets_by_name(&after)
        .remove(&definition.group)
        .context("Uploaded group is missing")?;
    let mut verified = Vec::new();
    for f in &files {
        let language = f["language"].as_str().unwrap();
        let encodings = group["images"][language]
            .as_array()
            .context("Missing encodings")?;
        let encoding = encodings
            .iter()
            .find(|e| e["extension"] == "mp4")
            .or_else(|| encodings.iter().find(|e| e["extension"] == "webm"))
            .context("Missing video encoding")?;
        let ext = encoding["extension"].as_str().unwrap();
        let saved = dir.join(format!("after-{language}.{ext}"));
        download(app, encoding["url"].as_str().unwrap(), &saved).await?;
        let info = probe(&saved).await?;
        let drift = (info["duration"].as_f64().unwrap() - f["duration"].as_f64().unwrap()).abs();
        ensure!(
            info["width"] == f["width"] && info["height"] == f["height"] && drift <= 0.25,
            "Converted {language} video differs from the source: {info}"
        );
        verified.push(json!({"language":language,"url":encoding["url"],"width":info["width"],"height":info["height"],"duration":info["duration"]}));
    }
    crate::recording::checkpoint(driver, app, "description-media-verified").await?;
    let result = json!({
        "uploaded":true,"verified_after_reload":true,"published":false,
        "group":definition.group,"reference":preview["reference"],
        "languages":group["images"].as_object().map(|m|m.keys().cloned().collect::<Vec<_>>()),
        "verified":verified,"backup":dir,
        "note":"Assets are stored immediately; the description text is unchanged. Insert the reference in the description and publish manually.",
    });
    write(&dir.join("verified.json"), &result)?;
    std::fs::remove_file(guard(app)?)?;
    crate::recording::event(
        "description.media.upload.verified",
        json!({"group":definition.group,"backup":dir}),
    )?;
    Ok(result)
}

pub async fn discard(driver: &WebDriver, app: u32) -> Result<Value> {
    let current = inspect(driver, app).await?;
    let g = guard(app)?;
    let existed = g.exists();
    if existed {
        std::fs::remove_file(g)?;
    }
    Ok(json!({
        "discarded":existed,"current":current,
        "note":"Only clears the local failure guard. Uploaded media is not removed or rolled back.",
    }))
}

pub async fn smoke(driver: &WebDriver) -> Result<()> {
    driver
        .goto("data:text/html,<title>Description media fixture</title>")
        .await?;
    driver
        .execute(include_str!("description_media_fixture.js"), vec![])
        .await?;
    let read = value(driver, 42, "read", Value::Null).await?;
    ensure!(
        read["consistent"] == true
            && read["assets"][0]["name"] == "clip"
            && read["assets"][0]["images"]
                .as_object()
                .is_some_and(|m| m.len() == 2)
            && read["languages"]["german"] == "German",
        "Fixture read mismatch: {read}"
    );
    ensure!(
        value(driver, 43, "read", Value::Null).await.is_err(),
        "Description media adapter accepted another AppID"
    );
    let path = crate::paths::runtime()?.join("clip_german.mp4");
    write_bytes(&path, b"fixture video")?;
    call(driver, 42, "input", Value::Null)
        .await?
        .element()?
        .send_keys(path.to_str().context("Invalid fixture path")?)
        .await?;
    let mut rows = Value::Null;
    for _ in 0..50 {
        rows = value(driver, 42, "queue", Value::Null).await?;
        if rows.as_array().is_some_and(|a| a.len() == 1) {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    ensure!(
        rows[0]["filename"] == "clip_german.mp4"
            && rows[0]["group"] == "clip"
            && rows[0]["language_label"] == "German"
            && rows[0]["status"] == "pending",
        "Fixture queue mismatch: {rows}"
    );
    ensure!(
        call(driver, 42, "input", Value::Null).await.is_err(),
        "Adapter staged files into a non-empty queue"
    );
    value(driver, 42, "upload", json!({"count":1})).await?;
    for _ in 0..50 {
        rows = value(driver, 42, "queue", Value::Null).await?;
        if rows[0]["status"] == "success" {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    ensure!(rows[0]["status"] == "success", "Fixture upload did not finish");
    let after = value(driver, 42, "read", Value::Null).await?;
    let definition = Definition {
        group: "clip".into(),
        files: vec![MediaFile {
            language: "german".into(),
            file: path.clone(),
        }],
    };
    verify_list(&definition, &read, &after)?;
    clear(driver, 42).await?;
    driver
        .execute(
            "window.__descriptionMediaUploader.m_urls.strBeginConvert='https://example.invalid/x';",
            vec![],
        )
        .await?;
    ensure!(
        value(driver, 42, "read", Value::Null).await.is_err(),
        "Adapter accepted a foreign upload endpoint"
    );
    std::fs::remove_file(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(images: Value) -> Value {
        json!({"assets":[{"name":"clip","images":images},{"name":"other","images":{"english":[{"extension":"png","url":"u"}]}}]})
    }

    #[test]
    fn names_are_strict() {
        assert!(valid_group("gameplay_loop-2"));
        assert!(!valid_group("Gameplay"));
        assert!(!valid_group("_clip"));
        assert!(!valid_group("clip.mp4"));
        assert!(valid_language("schinese"));
        assert!(!valid_language("pt-BR"));
    }

    #[test]
    fn verification_rejects_unrelated_changes() {
        let def = Definition {
            group: "clip".into(),
            files: vec![MediaFile {
                language: "german".into(),
                file: "x".into(),
            }],
        };
        let en = json!([{"extension":"mp4","url":"a"}]);
        let de = json!([{"extension":"mp4","url":"b"}]);
        let before = read(json!({"english":en}));
        assert!(verify_list(&def, &before, &read(json!({"english":en,"german":de}))).is_ok());
        assert!(verify_list(&def, &before, &read(json!({"english":de,"german":de}))).is_err());
        assert!(verify_list(&def, &before, &read(json!({"english":en}))).is_err());
        assert!(
            verify_list(&def, &before, &read(json!({"english":en,"german":de,"french":de})))
                .is_err()
        );
        let mut changed = read(json!({"english":en,"german":de}));
        changed["assets"][1]["images"]["english"][0]["url"] = json!("z");
        assert!(verify_list(&def, &before, &changed).is_err());
    }
}
