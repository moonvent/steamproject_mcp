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
        current["dirty"] == false,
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
    let expected = run_test(driver, &p, "fill", serde_json::to_value(&d)?).await?;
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
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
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
}
