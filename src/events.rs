use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::PathBuf};
use thirtyfour::prelude::*;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Text {
    pub event_title: String,
    pub event_subtitle: String,
    pub event_summary: String,
    pub event_body: String,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Visibility {
    pub store: bool,
    pub library_overview: bool,
    pub library_detail: bool,
    pub spotlight: bool,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    pub languages: BTreeMap<String, Text>,
    pub visibility: Option<Visibility>,
}
pub fn recipe() -> Result<crate::templates::Events> {
    crate::templates::load()?
        .events
        .context("No reviewed event recipe")
}
pub fn guard(app: u32) -> Result<PathBuf> {
    Ok(crate::paths::config(app)?
        .parent()
        .unwrap()
        .join("event-operation.json"))
}
async fn run(driver: &WebDriver, app: u32, mode: &str, value: Value) -> Result<Value> {
    Ok(driver
        .execute(
            include_str!("events.js"),
            vec![
                serde_json::to_value(recipe()?)?,
                json!(app),
                json!(mode),
                value,
            ],
        )
        .await?
        .json()
        .clone())
}
pub async fn identity(driver: &WebDriver, app: u32) -> Result<()> {
    run(driver, app, "read", Value::Null).await?;
    Ok(())
}
pub async fn read(driver: &WebDriver, app: u32) -> Result<Value> {
    let report = run(driver, app, "read", Value::Null).await?;
    crate::recording::checkpoint(driver, app, "event-read").await?;
    Ok(report)
}
fn validate(d: &Definition, current: &Value) -> Result<()> {
    ensure!(
        !d.languages.is_empty() || d.visibility.is_some(),
        "Empty event patch"
    );
    ensure!(
        current["published"] == false && current["unlisted"] == false && current["hidden"] == true,
        "Only unpublished drafts are supported"
    );
    ensure!(
        current["dirty"] == false
            || (current["event_id"] == ""
                && current["languages"].as_object().is_some_and(|languages| {
                    !languages.is_empty()
                        && languages.values().all(|text| {
                            [
                                "event_title",
                                "event_subtitle",
                                "event_summary",
                                "event_body",
                            ]
                            .iter()
                            .all(|key| text[*key] == "")
                        })
                })),
        "Save manual edits before planning an event patch"
    );
    for (code, t) in &d.languages {
        ensure!(
            current["available_languages"]
                .as_array()
                .context("Missing language list")?
                .contains(&json!(code)),
            "Language not available in editor: {code}"
        );
        ensure!(
            !t.event_title.trim().is_empty() && !t.event_body.trim().is_empty(),
            "Event title and body required"
        );
        for (text, limit) in [
            (&t.event_title, 80),
            (&t.event_subtitle, 120),
            (&t.event_summary, 180),
        ] {
            ensure!(
                text.encode_utf16().count() <= limit,
                "Event field exceeds {limit} UTF-16 units"
            );
        }
        crate::typography::validate_value(&serde_json::to_value(t)?)?;
    }
    if current["event_id"] == "" {
        ensure!(
            d.languages.contains_key("english"),
            "New event requires English text"
        );
    }
    Ok(())
}
pub async fn plan(driver: &WebDriver, app: u32, d: &Definition) -> Result<Value> {
    let before = read(driver, app).await?;
    validate(d, &before)?;
    Ok(
        json!({"app_id":app,"event_id":before["event_id"],"definition":d,"before":before,"saved":false,"publication_performed":false,"manual_actions":["Artwork upload and visual composition review remain manual","Publication is exclusively manual"]}),
    )
}
/// Fill native text controls for a manual handoff, without saving or navigating.
pub async fn fill(driver: &WebDriver, app: u32, d: &Definition) -> Result<Value> {
    let preview = plan(driver, app, d).await?;
    let dir = crate::paths::config(app)?
        .parent()
        .unwrap()
        .join("event-input-backups")
        .join(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
                .to_string(),
        );
    crate::paths::private_dir(&dir)?;
    write(&dir.join("before.json"), &preview["before"])?;
    write(&dir.join("request.json"), &serde_json::to_value(d)?)?;
    // Remount the visual editor after changing its model so it cannot retain a
    // stale local document and overwrite the requested body during manual edits.
    let toggle = run(driver, app, "plain-editor", Value::Null).await?;
    wait_editor(driver, app, false).await?;
    let expected = run(driver, app, "fill", serde_json::to_value(d)?).await?;
    write(&dir.join("filled.json"), &expected)?;
    if toggle["clicked"] == true {
        run(driver, app, "visual-editor", Value::Null).await?;
        wait_editor(driver, app, true).await?;
    }
    let after = read(driver, app).await?;
    write(&dir.join("after.json"), &after)?;
    ensure!(
        expected == after,
        "Event input readback mismatch; inspect private backups"
    );
    Ok(
        json!({"filled":true,"verified_readback":true,"saved":false,"publication_performed":false,"backup":dir,"current":after}),
    )
}

async fn wait_editor(driver: &WebDriver, app: u32, visual: bool) -> Result<()> {
    for _ in 0..100 {
        let state = run(driver, app, "editor-state", Value::Null).await?;
        if state["visual"] == visual && state["ready"] == true {
            return Ok(());
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    anyhow::bail!("Event text editor did not finish switching modes; inspect unsaved input")
}

async fn creation(driver: &WebDriver, app: u32, step: &str, mode: &str) -> Result<Value> {
    Ok(driver
        .execute(
            include_str!("events_creation.js"),
            vec![
                serde_json::to_value(recipe()?)?,
                json!(app),
                json!(step),
                json!(mode),
            ],
        )
        .await?
        .json()
        .clone())
}
pub async fn creation_identity(driver: &WebDriver, app: u32) -> Result<()> {
    creation(driver, app, "category", "identity").await?;
    Ok(())
}
async fn wait_creation(driver: &WebDriver, app: u32, step: &str) -> Result<()> {
    let mut error = None;
    for _ in 0..100 {
        match creation(driver, app, step, "identity").await {
            Ok(_) => return Ok(()),
            Err(e) => error = Some(e),
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    Err(error.context("Event chooser did not load")?)
}
fn editor_path(p: &crate::templates::Events, app: u32, event_id: Option<&str>) -> Result<String> {
    let id = event_id.unwrap_or_default();
    ensure!(
        id.bytes().all(|b| b.is_ascii_digit()),
        "Event ID must contain only decimal digits"
    );
    Ok(format!("{}{id}", p.path.replace("{app}", &app.to_string())))
}

/// Open a saved editor or the reviewed new-event chooser without saving.
pub async fn open(driver: &WebDriver, app: u32, event_id: Option<&str>) -> Result<Value> {
    let p = recipe()?;
    let editor = editor_path(&p, app, event_id)?;
    let saved = event_id.is_some_and(|id| !id.is_empty());
    let category = p
        .creation_steps
        .get("category")
        .context("Missing reviewed event chooser")?
        .path
        .replace("{app}", &app.to_string());
    let original = driver.window().await?;
    let mut found = Vec::new();
    for handle in driver.windows().await? {
        driver.switch_to_window(handle.clone()).await?;
        let url = driver.current_url().await?;
        if url.origin().ascii_serialization() == p.origin
            && (url.path() == editor || (!saved && url.path() == category))
        {
            found.push(handle);
        }
    }
    driver.switch_to_window(original).await?;
    ensure!(
        found.len() <= 1,
        "Multiple matching event editors or choosers; select one manually"
    );
    if let Some(handle) = found.pop() {
        driver.switch_to_window(handle).await?;
        if driver.current_url().await?.path() == editor {
            return read(driver, app).await;
        }
    } else {
        let handle = driver.new_tab().await?;
        driver.switch_to_window(handle).await?;
        driver.goto(format!("{}{editor}", p.origin)).await?;
    }
    if !saved {
        wait_creation(driver, app, "category").await?;
        crate::recording::checkpoint(driver, app, "event-chooser-before").await?;
        creation(driver, app, "category", "select").await?;
        wait_creation(driver, app, "type").await?;
        creation(driver, app, "type", "select").await?;
    }
    let mut error = None;
    for _ in 0..100 {
        match read(driver, app).await {
            Ok(v) => return Ok(v),
            Err(e) => error = Some(e),
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    Err(error.context("New event editor did not load")?)
}
async fn public_url(driver: &WebDriver, app: u32) -> Result<Value> {
    let before = run(driver, app, "read", Value::Null).await?;
    ensure!(
        before["dirty"] == false && before["event_id"] != "",
        "Save event before reading its public URL"
    );
    run(driver, app, "publish-tab", Value::Null).await?;
    for _ in 0..50 {
        if let Ok(url) = run(driver, app, "url", Value::Null).await {
            return Ok(url);
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    anyhow::bail!("Public event URL field not ready or schema changed")
}
pub async fn url(driver: &WebDriver, app: u32) -> Result<Value> {
    let report = public_url(driver, app).await?;
    crate::recording::checkpoint(driver, app, "event-public-url").await?;
    Ok(report)
}
fn write(path: &std::path::Path, value: &Value) -> Result<()> {
    std::fs::write(path, serde_json::to_vec_pretty(value)?)?;
    Ok(())
}
fn verify(expected: &Value, after: &Value) -> Result<()> {
    for key in [
        "app_id",
        "event_type",
        "languages",
        "visibility",
        "jsondata",
        "tags",
        "build_id",
        "build_branch",
        "hidden",
        "published",
        "unlisted",
    ] {
        ensure!(
            expected.get(key).is_some() && after.get(key).is_some() && expected[key] == after[key],
            "Event persistence mismatch: {key}; inspect backups before retrying"
        );
    }
    ensure!(
        after["dirty"] == false
            && after["event_id"]
                .as_str()
                .is_some_and(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())),
        "Missing saved event ID or dirty reloaded draft"
    );
    if expected["event_id"] != "" {
        ensure!(
            expected["event_id"] == after["event_id"],
            "Event identity changed"
        );
    }
    Ok(())
}
pub async fn save(driver: &WebDriver, app: u32, d: &Definition) -> Result<Value> {
    ensure!(
        !guard(app)?.exists(),
        "Uncertain event Save; inspect event-read and backups before event-discard"
    );
    let preview = plan(driver, app, d).await?;
    let dir = crate::paths::config(app)?
        .parent()
        .unwrap()
        .join("event-backups")
        .join(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
                .to_string(),
        );
    crate::paths::private_dir(&dir)?;
    write(&dir.join("before.json"), &preview["before"])?;
    write(&dir.join("request.json"), &serde_json::to_value(d)?)?;
    write(
        &guard(app)?,
        &json!({"app_id":app,"backup":dir,"operation":"event_draft_save"}),
    )?;
    let expected = run(driver, app, "fill", serde_json::to_value(d)?).await?;
    write(&dir.join("filled.json"), &expected)?;
    crate::recording::checkpoint(driver, app, "event-before-save").await?;
    if expected["dirty"] == true {
        run(driver, app, "save-control", Value::Null).await?;
        run(driver, app, "observe", Value::Null).await?;
        let mut ack = Value::Null;
        for _ in 0..300 {
            ack = driver
                .execute("return window.__steamprojectEventSave||null", vec![])
                .await?
                .json()
                .clone();
            if !ack.is_null() {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        }
        write(&dir.join("response.json"), &ack)?;
        ensure!(
            ack["ok"] == true,
            "Native event Save failed or timed out; inspect before retrying"
        );
    }
    let saved = run(driver, app, "read", Value::Null).await?;
    ensure!(
        saved["event_id"]
            .as_str()
            .is_some_and(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())),
        "No saved event ID"
    );
    let target = format!(
        "{}{}{id}?tab=description",
        recipe()?.origin,
        recipe()?.path.replace("{app}", &app.to_string()),
        id = saved["event_id"].as_str().unwrap()
    );
    driver.goto(target).await?;
    let mut after = Value::Null;
    for _ in 0..100 {
        if let Ok(v) = run(driver, app, "read", Value::Null).await {
            after = v;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    write(&dir.join("after.json"), &after)?;
    verify(&expected, &after)?;
    let link = public_url(driver, app).await?;
    std::fs::remove_file(guard(app)?)?;
    Ok(
        json!({"saved":true,"verified_after_reload":true,"event_id":after["event_id"],"event_url":link["event_url"],"publicly_visible":false,"backup":dir,"publication_performed":false}),
    )
}
pub async fn discard(driver: &WebDriver, app: u32) -> Result<Value> {
    let current = read(driver, app).await?;
    if guard(app)?.exists() {
        std::fs::remove_file(guard(app)?)?;
    }
    Ok(
        json!({"current":current,"guard_cleared":true,"note":"Does not undo saved event changes or clear unsaved editor inputs"}),
    )
}

pub async fn attach(driver: &WebDriver, app: u32, event_id: Option<&str>) -> Result<Value> {
    let original = driver.window().await?;
    let p = recipe()?;
    let prefix = p.path.replace("{app}", &app.to_string());
    let mut found = Vec::new();
    for handle in driver.windows().await? {
        driver.switch_to_window(handle.clone()).await?;
        let u = driver.current_url().await?;
        if u.origin().ascii_serialization() == p.origin && u.path().starts_with(&prefix) {
            let id = &u.path()[prefix.len()..];
            if id.bytes().all(|b| b.is_ascii_digit())
                && event_id.is_none_or(|expected| id == expected)
            {
                found.push(handle);
            }
        }
    }
    driver.switch_to_window(original).await?;
    ensure!(
        found.len() == 1,
        "Expected one open event editor for this app; use event_id to disambiguate"
    );
    driver.switch_to_window(found.remove(0)).await?;
    read(driver, app).await
}
pub async fn export(driver: &WebDriver, app: u32) -> Result<Value> {
    let current = read(driver, app).await?;
    ensure!(
        current["dirty"] == false && current["event_id"] != "",
        "Save manual event edits before exporting"
    );
    let dir = crate::paths::config(app)?
        .parent()
        .unwrap()
        .join("events")
        .join(current["event_id"].as_str().context("Missing event ID")?)
        .join("exports")
        .join(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
                .to_string(),
        );
    crate::paths::private_dir(&dir)?;
    write(&dir.join("snapshot.json"), &current)?;
    write(
        &dir.join("event.json"),
        &crate::event_localization::document(&current),
    )?;
    Ok(
        json!({"file":dir.join("event.json"),"snapshot":dir.join("snapshot.json"),"format":"normalized_event_json","source":"fresh native editor model","saved":false,"publication_performed":false}),
    )
}
pub async fn import(
    driver: &WebDriver,
    app: u32,
    job: &std::path::Path,
    save_draft: bool,
) -> Result<Value> {
    let current = read(driver, app).await?;
    let d = crate::event_localization::definition(app, &current, job)?;
    if save_draft {
        save(driver, app, &d).await
    } else {
        plan(driver, app, &d).await
    }
}

pub async fn smoke(driver: &WebDriver) -> Result<()> {
    driver
        .goto("data:text/html,<title>Offline event fixture</title>")
        .await?;
    let mut p = recipe()?;
    // Only the transport and media pre-save routine are simulated; setters/readers
    // retain their exact reviewed native sources.
    p.sources.insert(
        "store.PreSaveActions".into(),
        "async PreSaveActions(e){}".into(),
    );
    p.sources.insert("store.InternalSaveAction".into(),"async InternalSaveAction(t,n,r,i){if(n!==false)throw Error('Publication prohibited');window.eventSaveCalls++;this.m_editModel.m_curModel.GID=this.m_editModel.GetGID()||'456';this.m_editModel.m_bChanged=false;return {success:1,gid:this.m_editModel.GetGID()}}".into());
    driver
        .execute(
            include_str!("events_fixture.js"),
            vec![serde_json::to_value(&p)?],
        )
        .await?;
    async fn run_test(
        driver: &WebDriver,
        p: &crate::templates::Events,
        mode: &str,
        value: Value,
    ) -> Result<Value> {
        Ok(driver
            .execute(
                include_str!("events.js"),
                vec![serde_json::to_value(p)?, json!(42), json!(mode), value],
            )
            .await?
            .json()
            .clone())
    }
    let before = run_test(driver, &p, "read", Value::Null).await?;
    ensure!(
        before["languages"]["french"]["event_title"] == "French title"
            && before["visibility"]["store"] == false,
        "Event fixture read failed"
    );
    let d = Definition {
        languages: BTreeMap::from([(
            "english".into(),
            Text {
                event_title: "New title".into(),
                event_subtitle: "Subtitle".into(),
                event_summary: "Summary".into(),
                event_body: "[p]New body[/p]".into(),
            },
        )]),
        visibility: Some(Visibility {
            store: true,
            library_overview: true,
            library_detail: true,
            spotlight: true,
        }),
    };
    validate(&d, &before)?;
    driver
        .execute("window.holdEventEditorRender=true", vec![])
        .await?;
    let toggle = run_test(driver, &p, "plain-editor", Value::Null).await?;
    ensure!(toggle["clicked"] == true, "Visual editor was not remounted");
    ensure!(
        run_test(driver, &p, "editor-state", Value::Null).await?["ready"] == false,
        "Editor reported ready before the old document unmounted"
    );
    driver
        .execute("window.flushEventEditorRender()", vec![])
        .await?;
    ensure!(
        run_test(driver, &p, "editor-state", Value::Null).await?["ready"] == true,
        "Plain editor did not become ready"
    );
    let expected = run_test(driver, &p, "fill", serde_json::to_value(&d)?).await?;
    run_test(driver, &p, "visual-editor", Value::Null).await?;
    ensure!(
        run_test(driver, &p, "editor-state", Value::Null).await?["ready"] == false,
        "Editor reported ready before the new document mounted"
    );
    driver
        .execute(
            "window.flushEventEditorRender();window.holdEventEditorRender=false",
            vec![],
        )
        .await?;
    ensure!(
        run_test(driver, &p, "editor-state", Value::Null).await?["ready"] == true,
        "Visual editor did not become ready"
    );
    ensure!(
        driver
            .execute(
                "return document.querySelector('.ProseMirror').textContent",
                vec![]
            )
            .await?
            .json()
            == &json!(d.languages["english"].event_body),
        "Visual editor retained its old document"
    );
    ensure!(
        expected["languages"]["french"] == before["languages"]["french"]
            && expected["artwork"] == before["artwork"]
            && expected["jsondata"]["unrelated"] == "preserved",
        "Unrelated event data changed"
    );
    run_test(driver, &p, "save-control", Value::Null).await?;
    run_test(driver, &p, "observe", Value::Null).await?;
    let mut after = Value::Null;
    for _ in 0..50 {
        if let Ok(v) = run_test(driver, &p, "read", Value::Null).await
            && v["dirty"] == false
        {
            after = v;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    verify(&expected, &after)?;
    run_test(driver, &p, "publish-tab", Value::Null).await?;
    let link = run_test(driver, &p, "url", Value::Null).await?;
    ensure!(
        link["event_url"] == "https://store.steampowered.com/news/app/42/view/123"
            && link["publicly_visible"] == false,
        "Wrong event URL"
    );
    ensure!(
        driver
            .execute("return eventSaveCalls===1&&eventPublishCalls===0", vec![])
            .await?
            .json()
            == &json!(true),
        "Publication clicked or incorrect Save count"
    );
    driver.execute("document.querySelector('input[readonly]').value='https://store.steampowered.com/news/app/99/view/123'",vec![]).await?;
    ensure!(
        run_test(driver, &p, "url", Value::Null).await.is_err(),
        "Wrong URL AppID accepted"
    );
    driver
        .execute(
            "g_PartnerEventEditStore.GetEditModel().SetName=function(){}",
            vec![],
        )
        .await?;
    ensure!(
        run_test(driver, &p, "read", Value::Null).await.is_err(),
        "Changed event setter accepted"
    );
    driver
        .execute(
            include_str!("events_fixture.js"),
            vec![serde_json::to_value(&p)?],
        )
        .await?;
    driver
        .execute(
            "g_PartnerEventEditStore.GetEditModel().m_curModel.appid=99",
            vec![],
        )
        .await?;
    ensure!(
        run_test(driver, &p, "read", Value::Null).await.is_err(),
        "Wrong event AppID accepted"
    );
    driver
        .execute(
            include_str!("events_fixture.js"),
            vec![serde_json::to_value(&p)?],
        )
        .await?;
    driver
        .execute(
            "g_PartnerEventEditStore.GetEditModel().m_curModel.visibility_state=2",
            vec![],
        )
        .await?;
    ensure!(
        run_test(driver, &p, "fill", serde_json::to_value(&d)?)
            .await
            .is_err(),
        "Published event mutation accepted"
    );
    driver
        .execute(
            include_str!("events_fixture.js"),
            vec![serde_json::to_value(&p)?],
        )
        .await?;
    driver
        .execute(
            "g_PartnerEventEditStore.GetEditModel().m_curModel.GID=''",
            vec![],
        )
        .await?;
    let new_before = run_test(driver, &p, "read", Value::Null).await?;
    validate(&d, &new_before)?;
    let new_expected = run_test(driver, &p, "fill", serde_json::to_value(&d)?).await?;
    run_test(driver, &p, "observe", Value::Null).await?;
    let mut created = Value::Null;
    for _ in 0..50 {
        if let Ok(v) = run_test(driver, &p, "read", Value::Null).await
            && v["dirty"] == false
        {
            created = v;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    verify(&new_expected, &created)?;
    ensure!(created["event_id"] == "456", "New event ID not assigned");
    driver
        .execute(
            include_str!("events_fixture.js"),
            vec![serde_json::to_value(&p)?],
        )
        .await?;
    driver
        .execute(
            "g_PartnerEventEditStore.GetEditModel().m_curModel.vecTags.push('mod_hide_store')",
            vec![],
        )
        .await?;
    ensure!(
        run_test(driver, &p, "fill", serde_json::to_value(&d)?)
            .await
            .is_err(),
        "Moderation restriction silently ignored"
    );
    driver
        .execute(
            include_str!("events_fixture.js"),
            vec![serde_json::to_value(&p)?],
        )
        .await?;
    driver.execute("document.body.insertAdjacentHTML('beforeend','<button class=r-oWN5-ZWBY- type=button>Save</button>')",vec![]).await?;
    ensure!(
        run_test(driver, &p, "save-control", Value::Null)
            .await
            .is_err(),
        "Ambiguous Save accepted"
    );
    driver
        .execute("window.__eventFixture=false", vec![])
        .await?;
    ensure!(
        run_test(driver, &p, "read", Value::Null).await.is_err(),
        "Wrong origin accepted"
    );
    creation_fixture(driver, &p).await?;
    Ok(())
}
async fn creation_fixture(driver: &WebDriver, p: &crate::templates::Events) -> Result<()> {
    driver
        .execute(
            include_str!("events_creation_fixture.js"),
            vec![serde_json::to_value(p)?],
        )
        .await?;
    async fn step(
        driver: &WebDriver,
        p: &crate::templates::Events,
        name: &str,
        mode: &str,
        app: u32,
    ) -> Result<Value> {
        Ok(driver
            .execute(
                include_str!("events_creation.js"),
                vec![
                    serde_json::to_value(p)?,
                    json!(app),
                    json!(name),
                    json!(mode),
                ],
            )
            .await?
            .json()
            .clone())
    }
    step(driver, p, "category", "identity", 42).await?;
    ensure!(
        driver
            .execute("return eventCreationCategoryCalls", vec![])
            .await?
            .json()
            == &json!(0),
        "Identity read clicked a category"
    );
    step(driver, p, "category", "select", 42).await?;
    step(driver, p, "type", "select", 42).await?;
    ensure!(driver.execute("return eventCreationCategoryCalls===1&&eventCreationType===13&&eventSaveCalls===0&&eventPublishCalls===0",vec![]).await?.json() == &json!(true), "Event chooser performed an unexpected action");
    ensure!(
        step(driver, p, "category", "select", 99).await.is_err(),
        "Wrong chooser AppID accepted"
    );
    driver
        .execute(
            "document.querySelector('.EventCategory').__reactPropsFixture.onClick=()=>{}",
            vec![],
        )
        .await?;
    ensure!(
        step(driver, p, "category", "select", 42).await.is_err(),
        "Changed chooser handler accepted"
    );
    driver
        .execute(
            include_str!("events_creation_fixture.js"),
            vec![serde_json::to_value(p)?],
        )
        .await?;
    driver
        .execute(
            "document.body.append(document.querySelector('.EventCategory').cloneNode(true))",
            vec![],
        )
        .await?;
    ensure!(
        step(driver, p, "category", "select", 42).await.is_err(),
        "Ambiguous category accepted"
    );
    driver
        .execute("window.__eventCreationFixture=false", vec![])
        .await?;
    ensure!(
        step(driver, p, "category", "select", 42).await.is_err(),
        "Wrong chooser origin accepted"
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn saved_editor_ids_cannot_change_the_reviewed_route() {
        let p = recipe().unwrap();
        assert_eq!(
            editor_path(&p, 42, None).unwrap(),
            "/games/42/partnerevents/edit/"
        );
        assert_eq!(
            editor_path(&p, 42, Some("123")).unwrap(),
            "/games/42/partnerevents/edit/123"
        );
        for id in [
            "../publish",
            "123?tab=publish",
            "123#fragment",
            "１２３",
            " 123",
        ] {
            assert!(editor_path(&p, 42, Some(id)).is_err(), "Accepted {id}");
        }
    }
    #[test]
    fn rejects_truncated_or_unrelated_saved_state() {
        let d = json!({"app_id":42,"event_id":"123","event_type":13,"dirty":false,"languages":{"english":{"event_title":"Title"}},"jsondata":{"artwork":"preserve"},"visibility":{},"tags":[],"build_id":0,"build_branch":"","hidden":true,"published":false,"unlisted":false});
        assert!(verify(&d, &d).is_ok());
        assert!(verify(&json!({}), &json!({})).is_err());
        let mut changed = d.clone();
        changed["jsondata"]["artwork"] = json!("changed");
        assert!(verify(&d, &changed).is_err());
        changed = d.clone();
        changed["event_id"] = json!("456");
        assert!(verify(&d, &changed).is_err());
    }
    #[test]
    fn rejects_event_recipe_drift() {
        let s = include_str!("../templates/store.toml");
        assert!(crate::templates::parse(s).is_ok());
        assert!(
            crate::templates::parse(&s.replace(
                "path = \"/games/{app}/partnerevents/edit/\"",
                "path = \"/games/{app}/partnerevents/publish/\""
            ))
            .is_err()
        );
    }
    #[test]
    fn accepts_blank_new_editor_dirty_from_type_choice_only() {
        let d = Definition {
            languages: BTreeMap::from([(
                "english".into(),
                Text {
                    event_title: "Title".into(),
                    event_subtitle: String::new(),
                    event_summary: String::new(),
                    event_body: "[p]Body[/p]".into(),
                },
            )]),
            visibility: None,
        };
        let mut current = json!({"hidden":true,"published":false,"unlisted":false,"event_id":"","dirty":true,"available_languages":["english"],"languages":{"english":{"event_title":"","event_subtitle":"","event_summary":"","event_body":""}}});
        assert!(validate(&d, &current).is_ok());
        current["languages"]["english"]["event_body"] = json!("Manual text");
        assert!(validate(&d, &current).is_err());
        current["languages"]["english"]["event_body"] = json!("");
        current["event_id"] = json!("123");
        assert!(validate(&d, &current).is_err());
    }
}
