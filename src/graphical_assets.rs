use anyhow::{Context, Result, ensure};
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};
use thirtyfour::prelude::*;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Asset {
    pub slot: String,
    pub file: PathBuf,
    // The caller must inspect the image against the exact native rules returned by plan.
    pub rules_confirmed: bool,
}
fn recipe() -> Result<crate::templates::GraphicalAssets> {
    crate::templates::load()?
        .graphical_assets
        .context("No reviewed graphical asset recipe")
}
pub fn guard(app: u32) -> Result<PathBuf> {
    Ok(crate::paths::config(app)?
        .parent()
        .unwrap()
        .join("graphical-assets-operation.json"))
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
async fn call(driver: &WebDriver, app: u32, action: &str, value: Value) -> Result<Value> {
    let page = crate::templates::load()?.page;
    Ok(driver
        .execute(
            include_str!("graphical_assets.js"),
            vec![json!(recipe()?), json!({"origin":page.origin,"path_prefix":page.path_prefix,"form_selector":page.form_selector,"save_path_prefix":page.save_path_prefix}), json!(app), json!(action), value],
        )
        .await?
        .json()
        .clone())
}
async fn page(driver: &WebDriver, app: u32) -> Result<()> {
    let p = recipe()?;
    let roots = driver.find_all(By::Css(&p.root)).await?;
    if crate::store::identity(driver, app).await.is_err()
        || roots.len() != 1
        || !roots[0].is_displayed().await?
    {
        crate::browser::tab(driver, app, "graphicalassets").await?;
    }
    let base = crate::templates::unique(driver, &p.base).await?;
    ensure!(
        base.attr("type").await?.as_deref() == Some("radio")
            && base.attr("name").await?.as_deref() == Some("override")
            && base.value().await?.as_deref() == Some("base"),
        "Base asset choice changed"
    );
    if !base.is_selected().await? {
        let label = crate::templates::unique(driver, "label[for='override_base']").await?;
        ensure!(
            label.text().await?.trim() == "Update or View Base Store Assets",
            "Base asset label changed"
        );
        base.click().await?;
        for _ in 0..100 {
            if crate::store::identity(driver, app).await.is_ok()
                && driver
                    .current_url()
                    .await?
                    .query_pairs()
                    .any(|(k, v)| k == "base_assets" && v == "1")
            {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
    }
    crate::store::identity(driver, app).await?;
    call(driver, app, "read", Value::Null).await?;
    Ok(())
}
fn checked_url(raw: &str, app: u32) -> Result<reqwest::Url> {
    let u = reqwest::Url::parse(raw)?;
    ensure!(
        u.scheme() == "https"
            && matches!(
                u.host_str(),
                Some("shared.akamai.steamstatic.com" | "shared.fastly.steamstatic.com")
            )
            && u.path()
                .starts_with(&format!("/store_item_assets/steam/apps/{app}/"))
            && u.username().is_empty()
            && u.password().is_none(),
        "Unexpected asset CDN identity"
    );
    Ok(u)
}
async fn download(raw: &str, app: u32, path: &Path) -> Result<image::DynamicImage> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(60))
        .build()?;
    let mut response = client
        .get(checked_url(raw, app)?)
        .send()
        .await?
        .error_for_status()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        ensure!(
            bytes.len() + chunk.len() <= 30_000_000,
            "Asset exceeds 30 MB"
        );
        bytes.extend_from_slice(&chunk);
    }
    let image = image::load_from_memory(&bytes)?;
    std::fs::write(path, bytes)?;
    Ok(image)
}
fn files(assets: &[Asset]) -> Result<Vec<Value>> {
    ensure!(
        !assets.is_empty() && assets.len() <= 9,
        "Supply 1 to 9 explicit asset slots"
    );
    let p = recipe()?;
    let mut seen = BTreeSet::new();
    let mut result = Vec::new();
    for a in assets {
        ensure!(seen.insert(&a.slot), "Duplicate asset slot");
        let s = p.slots.get(&a.slot).context("Unsupported artwork slot")?;
        let path = std::fs::canonicalize(&a.file)?;
        ensure!(
            std::fs::metadata(&path)?.len() <= 30_000_000,
            "Source exceeds 30 MB"
        );
        let bytes = std::fs::read(&path)?;
        ensure!(
            image::guess_format(&bytes)? == image::ImageFormat::Png,
            "Graphical assets require PNG sources"
        );
        let im = image::load_from_memory(&bytes)?;
        ensure!(
            im.width() == s.width && im.height() == s.height,
            "Source dimensions differ from reviewed slot dimensions"
        );
        if a.slot == "library_logo" {
            ensure!(
                im.to_rgba8().pixels().any(|v| v.0[3] == 0),
                "Library logo must contain transparency"
            );
        }
        result.push(json!({"slot":a.slot,"file":path,"filename":path.file_name().and_then(|v|v.to_str()).context("Invalid filename")?,"type":s.image_type,"width":s.width,"height":s.height,"rules":s.rules,"rules_confirmed":a.rules_confirmed}));
    }
    // Matching previews by filename must remain unambiguous even across directories.
    let names: BTreeSet<_> = result
        .iter()
        .map(|v| v["filename"].as_str().unwrap())
        .collect();
    ensure!(names.len() == result.len(), "Duplicate source filename");
    Ok(result)
}
pub async fn inspect(driver: &WebDriver, app: u32) -> Result<Value> {
    page(driver, app).await?;
    let snapshot = call(driver, app, "read", Value::Null).await?;
    for slot in snapshot["slots"]
        .as_object()
        .context("Missing assets")?
        .values()
    {
        checked_url(slot["url"].as_str().context("Missing asset URL")?, app)?;
    }
    Ok(
        json!({"app_id":app,"schema":snapshot,"scope":"English base store and library draft artwork","published":false}),
    )
}
pub async fn plan(driver: &WebDriver, app: u32, assets: &[Asset]) -> Result<Value> {
    let values = files(assets)?;
    let before = inspect(driver, app).await?;
    Ok(
        json!({"app_id":app,"assets":values,"before":before,"draft_only":true,"manual_actions":["Review the new artwork in Placement Tool after upload"]}),
    )
}
fn equivalent_url(a: &Value, b: &Value) -> bool {
    let normalize = |v: &Value| {
        v.as_str()
            .and_then(|s| reqwest::Url::parse(s).ok())
            .map(|mut u| {
                u.set_query(None);
                u
            })
    };
    normalize(a) == normalize(b)
}
fn compare(before: &Value, after: &Value, assets: &[Value]) -> Result<()> {
    ensure!(
        before["item_id"] == after["item_id"] && before["screenshots"] == after["screenshots"],
        "Store identity or screenshots changed"
    );
    let changed: BTreeSet<_> = assets.iter().map(|v| v["slot"].as_str().unwrap()).collect();
    for (slot, old) in before["slots"]
        .as_object()
        .context("Missing before slots")?
    {
        let new = &after["slots"][slot];
        ensure!(!new.is_null(), "Missing saved asset slot");
        if !changed.contains(slot.as_str()) {
            ensure!(old == new, "Unrequested artwork changed: {slot}");
        } else {
            let others = |v: &Value| -> Result<Vec<Value>> {
                Ok(v["links"]
                    .as_array()
                    .context("Missing language links")?
                    .iter()
                    .filter(|l| l["language"] != "English")
                    .cloned()
                    .collect())
            };
            ensure!(
                others(old)? == others(new)?,
                "Unrequested language artwork changed: {slot}"
            );
        }
    }
    Ok(())
}
fn compare_image(
    source: &image::DynamicImage,
    saved: &image::DynamicImage,
    preserve_alpha: bool,
) -> Result<Value> {
    ensure!(
        source.width() == saved.width() && source.height() == saved.height(),
        "Saved image dimensions changed"
    );
    let a = source.to_rgba8();
    let b = saved.to_rgba8();
    let mut error = 0u64;
    let mut n = 0u64;
    // Steam reencodes opaque artwork as JPEG; compare pixels with a bounded error.
    for (a, b) in a.pixels().zip(b.pixels()) {
        for c in 0..3 {
            error += u64::from(a[c].abs_diff(b[c]));
            n += 1;
        }
        if preserve_alpha {
            ensure!(a[3].abs_diff(b[3]) <= 1, "Saved logo transparency changed");
        }
    }
    let mean = error as f64 / n as f64;
    ensure!(
        mean <= 12.0,
        "Saved artwork differs from source (mean channel error {mean})"
    );
    Ok(
        json!({"width":source.width(),"height":source.height(),"mean_channel_error":mean,"exact_rgba":a==b,"alpha_verified":preserve_alpha}),
    )
}
pub async fn upload(driver: &WebDriver, app: u32, assets: &[Asset]) -> Result<Value> {
    ensure!(
        !guard(app)?.exists(),
        "Uncertain graphical upload; inspect current assets and backups before discard"
    );
    let mut values = files(assets)?;
    ensure!(
        values
            .iter()
            .all(|v| v["rules"].as_array().unwrap().is_empty() || v["rules_confirmed"] == true),
        "Inspect source images against plan rules and explicitly confirm them"
    );
    let before = inspect(driver, app).await?["schema"].clone();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let dir = crate::paths::config(app)?
        .parent()
        .unwrap()
        .join("graphical-asset-backups")
        .join(stamp.to_string());
    crate::paths::private_dir(&dir)?;
    write(&dir.join("before.json"), &before)?;
    write(&dir.join("request.json"), &json!(values))?;
    for (slot, v) in before["slots"].as_object().unwrap() {
        download(
            v["url"].as_str().unwrap(),
            app,
            &dir.join(format!("before-{slot}.image")),
        )
        .await?;
    }
    for v in &mut values {
        let path = PathBuf::from(v["file"].as_str().unwrap());
        let bytes = std::fs::read(&path)?;
        std::fs::write(
            dir.join(format!("source-{}.png", v["slot"].as_str().unwrap())),
            &bytes,
        )?;
        v["data"] = json!(format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(bytes)
        ));
    }
    crate::recording::checkpoint(driver, app, "graphical-assets-before").await?;
    call(driver, app, "prepare", json!(values)).await?;
    let mut loaded = false;
    for _ in 0..200 {
        let state = call(driver, app, "prepared", Value::Null).await?;
        ensure!(state["error"].is_null(), "Native image preview failed");
        if state["loaded"].as_u64() == Some(values.len() as u64) {
            loaded = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    ensure!(loaded, "Native preview timed out; no upload submitted");
    let configured = call(driver, app, "configure", json!(values)).await?;
    write(&dir.join("filled.json"), &configured)?;
    crate::recording::checkpoint(driver, app, "graphical-assets-filled").await?;
    write(
        &guard(app)?,
        &json!({"backup":dir,"app_id":app,"status":"upload_attempted"}),
    )?;
    call(driver, app, "submit", json!(values)).await?;
    if values
        .iter()
        .any(|v| !v["rules"].as_array().unwrap().is_empty())
    {
        let mut found = false;
        for _ in 0..100 {
            if !driver
                .find_all(By::Css(&recipe()?.dialog))
                .await?
                .is_empty()
            {
                found = true;
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        ensure!(found, "Native asset confirmation did not open");
        crate::recording::checkpoint(driver, app, "graphical-assets-confirmation").await?;
        let mut confirmed = false;
        for _ in 0..100 {
            if call(driver, app, "confirm", json!(values)).await?["confirmed"] == true {
                confirmed = true;
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        ensure!(confirmed, "Graphical rules confirmation timed out");
    }
    let mut ack = Value::Null;
    for _ in 0..1200 {
        if let Ok(r) = driver
            .execute(
                "return JSON.parse(sessionStorage.getItem('steamproject_graphical_ack')||'null')",
                vec![],
            )
            .await
            && !r.json().is_null()
        {
            ack = r.json().clone();
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    }
    write(&dir.join("response.json"), &ack)?;
    ensure!(
        ack["status"] == 200,
        "Upload acknowledgement missing or failed; inspect backups before retry"
    );
    let mut ready = false;
    for _ in 0..200 {
        if crate::store::identity(driver, app).await.is_ok()
            && driver
                .current_url()
                .await?
                .query_pairs()
                .any(|(k, _)| k == "SuccessMsg[0]")
        {
            ready = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    ensure!(ready, "Native success redirect missing");
    driver.refresh().await?;
    finish(driver, app, &dir, &values, &before).await
}
async fn finish(
    driver: &WebDriver,
    app: u32,
    dir: &Path,
    values: &[Value],
    before: &Value,
) -> Result<Value> {
    let after = inspect(driver, app).await?["schema"].clone();
    write(&dir.join("after.json"), &after)?;
    compare(before, &after, values)?;
    let mut verified = Vec::new();
    for v in values {
        let slot = v["slot"].as_str().unwrap();
        let saved = download(
            after["slots"][slot]["url"].as_str().unwrap(),
            app,
            &dir.join(format!("after-{slot}.image")),
        )
        .await?;
        let source = image::open(dir.join(format!("source-{slot}.png")))?;
        let pixels = compare_image(&source, &saved, slot == "library_logo")?;
        verified.push(json!({"slot":slot,"url_changed":!equivalent_url(&before["slots"][slot]["url"],&after["slots"][slot]["url"]),"pixels":pixels}));
    }
    crate::recording::checkpoint(driver, app, "graphical-assets-after").await?;
    let result = json!({"saved":true,"published":false,"verified":verified,"backup":dir,"manual_actions":["Human Placement Tool review required for the new artwork"]});
    write(&dir.join("verified.json"), &result)?;
    std::fs::remove_file(guard(app)?)?;
    Ok(result)
}
/// Verify an acknowledged upload after a local verification failure; never resubmit.
pub async fn verify(driver: &WebDriver, app: u32) -> Result<Value> {
    let operation: Value = serde_json::from_slice(&std::fs::read(guard(app)?)?)?;
    ensure!(operation["app_id"] == app, "Recovery AppID differs");
    let dir = std::fs::canonicalize(
        operation["backup"]
            .as_str()
            .context("Missing recovery backup")?,
    )?;
    let parent = std::fs::canonicalize(
        crate::paths::config(app)?
            .parent()
            .unwrap()
            .join("graphical-asset-backups"),
    )?;
    ensure!(
        dir.parent() == Some(parent.as_path()),
        "Recovery backup outside private app directory"
    );
    let before: Value = serde_json::from_slice(&std::fs::read(dir.join("before.json"))?)?;
    let values: Vec<Value> = serde_json::from_slice(&std::fs::read(dir.join("request.json"))?)?;
    let ack: Value = serde_json::from_slice(&std::fs::read(dir.join("response.json"))?)?;
    ensure!(
        ack["status"] == 200,
        "Recovery needs successful native acknowledgement"
    );
    let response: Value = serde_json::from_str(
        ack["response"]
            .as_str()
            .context("Missing upload response")?,
    )?;
    let redirect = reqwest::Url::parse(
        response["redirect"]
            .as_str()
            .context("Missing native success redirect")?,
    )?;
    ensure!(
        redirect.origin().ascii_serialization() == "https://partner.steamgames.com"
            && redirect.path()
                == format!(
                    "/admin/game/edit/{}",
                    before["item_id"]
                        .as_str()
                        .context("Missing store identity")?
                )
            && redirect
                .query_pairs()
                .any(|(k, v)| k == "SuccessMsg[0]" && v == "Changes saved"),
        "Recovery needs exact native saved acknowledgement"
    );
    for value in &values {
        ensure!(
            recipe()?
                .slots
                .contains_key(value["slot"].as_str().context("Missing recovery slot")?),
            "Unknown recovery slot"
        );
    }
    finish(driver, app, &dir, &values, &before).await
}

pub async fn discard(driver: &WebDriver, app: u32) -> Result<Value> {
    crate::store::identity(driver, app).await?;
    call(driver, app, "cancel", Value::Null).await?;
    driver.refresh().await?;
    let current = inspect(driver, app).await?;
    let g = guard(app)?;
    if g.exists() {
        std::fs::remove_file(g)?;
    }
    Ok(
        json!({"discarded":true,"current":current,"note":"Failure guard cleared only. Uploaded artwork is not rolled back."}),
    )
}

pub async fn smoke(driver: &WebDriver) -> Result<()> {
    driver
        .goto("data:text/html,<title>Offline graphical asset fixture</title>?base_assets=1")
        .await?;
    driver
        .execute(
            include_str!("graphical_assets_fixture.js"),
            vec![json!(recipe()?)],
        )
        .await?;
    let before = call(driver, 42, "read", Value::Null).await?;
    driver.execute("window.g_AppId=99", vec![]).await?;
    ensure!(
        call(driver, 42, "read", Value::Null).await.is_err(),
        "Wrong AppID accepted after changing the active page"
    );
    driver.execute("window.g_AppId=42;document.querySelector('#gameform').action='https://example.org/admin/game/save/7'",vec![]).await?;
    ensure!(
        call(driver, 42, "read", Value::Null).await.is_err(),
        "Foreign Save destination accepted"
    );
    driver.execute("document.querySelector('#gameform').action='https://partner.steamgames.com/admin/game/save/7'",vec![]).await?;
    ensure!(
        !before.to_string().contains("offline-fixture-secret"),
        "Graphical read leaked a token"
    );
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(920, 430).write_to(&mut bytes, image::ImageFormat::Png)?;
    let data = format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes.into_inner())
    );
    let values = json!([{"slot":"header_capsule","filename":"fixture.png","type":"Header Capsule","width":920,"height":430,"data":data}]);
    call(driver, 42, "prepare", values.clone()).await?;
    let mut ready = false;
    for _ in 0..100 {
        if call(driver, 42, "prepared", Value::Null).await?["loaded"] == 1 {
            ready = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    ensure!(ready, "Fixture preview failed");
    call(driver, 42, "configure", values.clone()).await?;
    driver.execute("window.g_AppId=99", vec![]).await?;
    ensure!(
        call(driver, 42, "submit", values.clone()).await.is_err(),
        "Wrong AppID accepted before upload submission"
    );
    ensure!(
        driver
            .execute("return fixtureRequests.length", vec![])
            .await?
            .json()
            == &json!(0),
        "Rejected upload still submitted"
    );
    driver.execute("window.g_AppId=42", vec![]).await?;
    driver
        .execute(
            "document.querySelector('select.image_type_select').value='Library Header';",
            vec![],
        )
        .await?;
    ensure!(
        call(driver, 42, "submit", values.clone()).await.is_err(),
        "Changed preview category accepted"
    );
    call(driver, 42, "configure", values.clone()).await?;
    call(driver, 42, "submit", values.clone()).await?;
    ensure!(
        driver
            .execute("return fixtureRequests.length", vec![])
            .await?
            .json()
            == &json!(0),
        "Confirmation bypassed"
    );
    driver
        .execute(
            "document.querySelector('[role=checkbox]').lastChild.textContent='Unexpected rule';",
            vec![],
        )
        .await?;
    ensure!(
        call(driver, 42, "confirm", values.clone()).await.is_err(),
        "Changed rule accepted"
    );
    driver.execute("document.querySelector('form[role=dialog]').remove();SubmitImageUpload(7,'Game','','',0);",vec![]).await?;
    let mut confirmed = false;
    for _ in 0..10 {
        if call(driver, 42, "confirm", values.clone()).await?["confirmed"] == true {
            confirmed = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    ensure!(confirmed, "Fixture confirmation timed out");
    let requests = driver
        .execute("return fixtureRequests", vec![])
        .await?
        .json()
        .clone();
    ensure!(
        requests.as_array().is_some_and(|v| v.len() == 1),
        "Fixture upload count changed"
    );
    ensure!(
        requests[0]["url"]
            == "https://partner.steamgames.com/admin/game/save/7?activetab=tab_graphicalassets&json=1&base_assets=1"
            && requests[0]["type"] == "POST",
        "Fixture upload destination changed"
    );
    ensure!(
        requests[0]["fields"][0]["key"] == "header_image|header|assets|header_image|image|english",
        "Wrong native multipart key"
    );
    driver
        .execute("g_ImageTypes[0].path='wrong';", vec![])
        .await?;
    ensure!(
        call(driver, 42, "read", Value::Null).await.is_err(),
        "Changed image definition accepted"
    );
    crate::recording::event(
        "graphical-assets.fixture",
        json!({"native_preview":true,"confirmation":true,"native_upload":true,"drift_rejected":true}),
    )?;
    driver
        .execute(
            "g_ImageTypes=JSON.parse(arguments[0]);window.__graphicalAssetsFixture=false",
            vec![json!(recipe()?.types_json)],
        )
        .await?;
    ensure!(
        call(driver, 42, "read", Value::Null).await.is_err(),
        "Wrong graphical editor origin accepted"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_graphical_recipe_drift() {
        let text = include_str!("../templates/store.toml");
        assert!(
            crate::templates::parse(
                &text.replace("upload = \"#image_upload_btn\"", "upload = \"#publish\"")
            )
            .is_err()
        );
        assert!(
            crate::templates::parse(&text.replace(
                "selector = \"#header_image\"",
                "selector = \"#wrong_image\""
            ))
            .is_err()
        );
    }
    #[test]
    fn reject_wrong_app_and_host() {
        assert!(checked_url("https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/42/hash/header.jpg",42).is_ok());
        assert!(checked_url("https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/43/hash/header.jpg",42).is_err());
        assert!(
            checked_url(
                "https://example.org/store_item_assets/steam/apps/42/hash/header.jpg",
                42
            )
            .is_err()
        );
    }
    #[test]
    fn verify_pixels_and_transparency() {
        let a = image::DynamicImage::new_rgba8(32, 32);
        assert!(compare_image(&a, &a, true).is_ok());
        assert!(compare_image(&a, &image::DynamicImage::new_rgb8(32, 32), false).is_ok());
        assert!(compare_image(&a, &image::DynamicImage::new_rgb8(32, 32), true).is_err());
        assert!(compare_image(&a, &image::DynamicImage::new_rgba8(64, 32), true).is_err());
        let b = image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            32,
            32,
            image::Rgba([255, 255, 255, 0]),
        ));
        assert!(compare_image(&a, &b, true).is_err());
    }
    #[test]
    fn preserve_other_languages_and_slots() {
        let a = json!({"slots":{"header_capsule":{"url":"before","links":[{"language":"English","url":"before"},{"language":"French","url":"unchanged"}]},"library_hero":{"url":"hero","links":[]}},"screenshots":[]});
        let mut b = a.clone();
        b["slots"]["header_capsule"]["url"] = json!("after");
        b["slots"]["header_capsule"]["links"][0]["url"] = json!("after");
        assert!(compare(&a, &b, &[json!({"slot":"header_capsule"})]).is_ok());
        let mut wrong_language = b.clone();
        wrong_language["slots"]["header_capsule"]["links"][1]["url"] = json!("changed");
        assert!(compare(&a, &wrong_language, &[json!({"slot":"header_capsule"})]).is_err());
        let mut wrong_screenshots = b.clone();
        wrong_screenshots["screenshots"] = json!(["changed"]);
        assert!(compare(&a, &wrong_screenshots, &[json!({"slot":"header_capsule"})]).is_err());
        b["slots"]["library_hero"]["url"] = json!("other");
        assert!(compare(&a, &b, &[json!({"slot":"header_capsule"})]).is_err());
    }
}
