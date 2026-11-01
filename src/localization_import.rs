use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use thirtyfour::prelude::*;

async fn controls(driver: &WebDriver, app: u32, item: &str) -> Result<(WebElement, WebElement)> {
    crate::browser::tab(driver, app, "localization").await?;
    controls_on_page(driver, item).await
}

async fn controls_on_page(driver: &WebDriver, item: &str) -> Result<(WebElement, WebElement)> {
    let template = crate::templates::load()?;
    let recipe = template
        .localization_import
        .context("No reviewed localization import recipe")?;
    let file = crate::templates::unique(driver, &recipe.file).await?;
    let button = crate::templates::unique(driver, &recipe.button).await?;
    ensure!(
        file.tag_name().await? == "input"
            && file.prop("type").await?.as_deref() == Some("file")
            && file.attr("name").await?.as_deref() == Some("localization_files[]")
            && file.attr("accept").await?.as_deref() == Some(".json,.csv")
            && file.is_enabled().await?,
        "Localization file input semantics changed"
    );
    ensure!(
        button.tag_name().await? == "button"
            && button.prop("type").await?.as_deref() == Some("submit")
            && button.text().await?.trim() == recipe.button_text
            && button.is_displayed().await?
            && button.is_enabled().await?
            && button.attr("onclick").await?.as_deref() == Some(recipe.handler_attribute.as_str()),
        "Localization Upload button semantics changed"
    );
    let form = crate::templates::unique(driver, &template.page.form_selector).await?;
    let result = driver
        .execute(
            r#"
        const [form,file,button,expectedSource,expectedAction]=arguments;
        const normalize=s=>s.replace(/\s+/g,' ').trim();
        return form===file.form && form===button.form && form.method==='post'
            && form.enctype==='multipart/form-data' && form.action===expectedAction
            && !file.getAttribute('onchange') && !form.getAttribute('onsubmit')
            && typeof window.SetFormAction==='function'
            && normalize(window.SetFormAction.toString())===normalize(expectedSource);
    "#,
            vec![
                form.to_json()?,
                file.to_json()?,
                button.to_json()?,
                json!(recipe.handler_source.replace("{item_id}", item)),
                json!(format!(
                    "{}{}{}",
                    template.page.origin, template.page.save_path_prefix, item
                )),
            ],
        )
        .await?;
    ensure!(
        result.json().as_bool() == Some(true),
        "Localization form ownership, destination or native handler changed"
    );
    Ok((file, button))
}

pub async fn plan(driver: &WebDriver, app: u32, job: &Path) -> Result<Value> {
    let current = crate::browser::export_localization(driver, app).await?;
    let file = PathBuf::from(current["path"].as_str().context("No fresh export path")?);
    let mut preview = crate::localization::import_check(
        app,
        crate::localization::ImportCheck {
            job: job.to_owned(),
            file,
            verify: false,
        },
    )?;
    let item = preview["item_id"]
        .as_str()
        .map(str::to_owned)
        .or_else(|| preview["item_id"].as_u64().map(|n| n.to_string()))
        .context("Invalid item ID")?;
    controls(driver, app, &item).await?;
    preview
        .as_object_mut()
        .context("Invalid preview")?
        .remove("manual_action");
    preview["adapter"] = json!("native_localization_upload");
    Ok(preview)
}

pub async fn upload(
    driver: &WebDriver,
    app: u32,
    job: &Path,
    attempted: &mut bool,
) -> Result<Value> {
    let preview = plan(driver, app, job).await?;
    let item = preview["item_id"]
        .as_str()
        .map(str::to_owned)
        .or_else(|| preview["item_id"].as_u64().map(|n| n.to_string()))
        .context("Invalid item ID")?;
    let translated = PathBuf::from(
        preview["file"]
            .as_str()
            .context("Missing translation file")?,
    );
    let expected = crate::localization::document(&translated)?;
    let dir = translated.parent().context("Invalid job path")?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let upload_file = dir.join(format!("import-{stamp}.json"));
    std::fs::copy(&translated, &upload_file)?;
    let (file, button) = controls(driver, app, &item).await?;
    crate::recording::event(
        "localization.import.begin",
        json!({"app_id":app,"item_id":item,"file":upload_file,"backup":preview["backup"]}),
    )?;
    *attempted = true;
    file.send_keys(upload_file.to_str().context("Invalid file path")?)
        .await?;
    let selected=driver.execute("return arguments[0].files.length===1 && arguments[0].files[0].name===arguments[1] && arguments[0].files[0].size===arguments[2];",vec![file.to_json()?,json!(upload_file.file_name().unwrap().to_string_lossy()),json!(std::fs::metadata(&upload_file)?.len())]).await?;
    ensure!(
        selected.json().as_bool() == Some(true),
        "Localization file-selection readback failed"
    );
    button.click().await?;
    let mut ready = false;
    for _ in 0..200 {
        if file.is_present().await.unwrap_or(false) {
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            continue;
        }
        if crate::store::identity(driver, app).await.is_ok() {
            ready = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    ensure!(
        ready,
        "Native localization upload did not return to the editor; inspect before retrying"
    );
    let url = driver.current_url().await?;
    let messages: Vec<_> = url
        .query_pairs()
        .filter(|(k, _)| k.starts_with("SuccessMsg") || k.starts_with("ErrorMsg"))
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    std::fs::write(
        dir.join(format!("import-{stamp}-response.json")),
        serde_json::to_vec_pretty(&json!({"app_id":app,"messages":messages}))?,
    )?;
    ensure!(
        !messages.iter().any(|(k, _)| k.starts_with("ErrorMsg")),
        "Steam reported a localization import error; inspect private response"
    );
    driver.refresh().await?;
    crate::store::identity(driver, app).await?;
    let exported = crate::browser::export_localization(driver, app).await?;
    let after_file = PathBuf::from(
        exported["path"]
            .as_str()
            .context("No verification export")?,
    );
    let actual = crate::localization::document(&after_file)?;
    ensure!(
        crate::localization::equivalent(&expected, &actual),
        "Imported draft differs from expected JSON; inspect before retrying"
    );
    let verified = crate::localization::import_check(
        app,
        crate::localization::ImportCheck {
            job: job.to_owned(),
            file: after_file.clone(),
            verify: true,
        },
    )?;
    crate::recording::event(
        "localization.import.verified",
        json!({"app_id":app,"export":after_file,"messages":messages}),
    )?;
    *attempted = false;
    Ok(
        json!({"saved":true,"published":false,"verified":true,"export":after_file,"messages":messages,"languages":verified["languages"],"backup":preview["backup"]}),
    )
}

pub async fn smoke(driver: &WebDriver) -> Result<()> {
    driver
        .goto("data:text/html,<title>Localization import fixture</title>")
        .await?;
    let template = crate::templates::load()?;
    let recipe = template
        .localization_import
        .context("Missing localization import recipe")?;
    driver.execute(r#"
        document.body.innerHTML=`<form id="gameform" method="post" enctype="multipart/form-data" action="https://partner.steamgames.com/admin/game/save/123"><section id="tab_localization_content"><input type="file" name="localization_files[]" accept=".json,.csv"><button type="submit" onclick="SetFormAction('uploadloc');">Upload Localization</button></section></form>`;
        window.SetFormAction=eval('('+arguments[0]+')');
    "#,vec![json!(recipe.handler_source.replace("{item_id}","123"))]).await?;
    let (file, _) = controls_on_page(driver, "123").await?;
    let path =
        crate::paths::runtime()?.join(format!("localization-fixture-{}.json", std::process::id()));
    std::fs::write(&path, "{\"itemid\":\"123\",\"languages\":{\"english\":{}}}")?;
    let selected = file
        .send_keys(path.to_str().context("Invalid fixture path")?)
        .await;
    let _ = std::fs::remove_file(path);
    selected?;
    ensure!(
        driver
            .execute(
                "return arguments[0].files.length===1;",
                vec![file.to_json()?]
            )
            .await?
            .json()
            .as_bool()
            == Some(true),
        "Localization file-selection fixture failed"
    );
    driver
        .execute(
            "document.querySelector('form').action='https://example.invalid/upload';",
            vec![],
        )
        .await?;
    ensure!(
        controls_on_page(driver, "123").await.is_err(),
        "Accepted changed localization destination"
    );
    driver.execute("document.querySelector('form').action='https://partner.steamgames.com/admin/game/save/123';document.querySelector('button').setAttribute('onclick',\"SetFormAction('publish');\");",vec![]).await?;
    ensure!(
        controls_on_page(driver, "123").await.is_err(),
        "Accepted changed localization handler"
    );
    driver.execute("document.querySelector('button').setAttribute('onclick',\"SetFormAction('uploadloc');\");document.querySelector('input').type='text';",vec![]).await?;
    ensure!(
        controls_on_page(driver, "123").await.is_err(),
        "Accepted changed localization file type"
    );
    Ok(())
}
