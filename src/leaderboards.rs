use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use thirtyfour::prelude::*;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    #[serde(rename = "newName")]
    pub name: String,
    pub display_name: String,
    pub sortmethod: String,
    pub displaytype: String,
    pub onlytrustedwrites: String,
    pub onlyfriendsreads: String,
    pub onlyusersinsameparty: String,
    pub limitglobaltopentries: i32,
    pub limitrangearounduser: i32,
}
fn recipe() -> Result<crate::templates::Leaderboards> {
    crate::templates::load()?
        .leaderboards
        .context("No reviewed leaderboard recipe")
}
pub fn guard(app: u32) -> Result<PathBuf> {
    Ok(crate::paths::config(app)?
        .parent()
        .context("Invalid app path")?
        .join("leaderboard-operation.json"))
}
pub async fn identity(driver: &WebDriver, app: u32) -> Result<()> {
    let p = recipe()?;
    let url = driver.current_url().await?;
    ensure!(
        url.origin().ascii_serialization() == "https://partner.steamgames.com"
            && url.path() == p.path.replace("{app}", &app.to_string())
            && url.query().is_none()
            && url.fragment().is_none(),
        "Wrong leaderboard page or AppID"
    );
    run(driver, app, "read", Value::Null).await?;
    Ok(())
}
async fn run(driver: &WebDriver, app: u32, mode: &str, value: Value) -> Result<Value> {
    Ok(driver
        .execute(
            include_str!("leaderboards.js"),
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
pub async fn inspect(driver: &WebDriver, app: u32) -> Result<Value> {
    driver
        .goto(format!(
            "https://partner.steamgames.com{}",
            recipe()?.path.replace("{app}", &app.to_string())
        ))
        .await?;
    identity(driver, app).await?;
    let report = run(driver, app, "read", Value::Null).await?;
    crate::recording::checkpoint(driver, app, "leaderboards-read").await?;
    Ok(report)
}
fn validate(d: &Definition, current: &Value) -> Result<()> {
    ensure!(
        !d.name.is_empty()
            && d.name.len() <= 128
            && d.name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_'),
        "Leaderboard API name must use 1..128 ASCII letters, digits or underscores"
    );
    crate::typography::validate(&d.display_name)?;
    ensure!(
        matches!(d.sortmethod.as_str(), "1" | "2")
            && matches!(d.displaytype.as_str(), "1" | "2" | "3")
            && [
                &d.onlytrustedwrites,
                &d.onlyfriendsreads,
                &d.onlyusersinsameparty
            ]
            .iter()
            .all(|s| matches!(s.as_str(), "0" | "1")),
        "Unsupported leaderboard setting"
    );
    ensure!(
        !current["leaderboards"]
            .as_array()
            .context("Missing leaderboard list")?
            .iter()
            .any(|r| r["definition"]["newName"] == d.name),
        "Leaderboard name already exists; creation is not an update"
    );
    Ok(())
}
pub async fn plan(driver: &WebDriver, app: u32, d: &Definition) -> Result<Value> {
    let current = inspect(driver, app).await?;
    validate(d, &current)?;
    Ok(
        json!({"app_id":app,"definition":d,"before":current,"created":false,"operation":"create_leaderboard"}),
    )
}
fn write(path: &Path, value: &Value) -> Result<()> {
    std::fs::write(path, serde_json::to_vec_pretty(value)?)?;
    Ok(())
}
async fn acknowledgement(driver: &WebDriver) -> Result<Value> {
    for _ in 0..150 {
        let v = driver
            .execute("return window.__steamprojectLeaderboardAck", vec![])
            .await?
            .json()
            .clone();
        if !v.is_null() {
            ensure!(
                v["ok"] == true && v["success"] == true,
                "Leaderboard creation rejected; inspect before retrying"
            );
            return Ok(v);
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    anyhow::bail!("Leaderboard acknowledgement timed out; inspect before retrying")
}
fn verify(before: &Value, after: &Value, d: &Definition) -> Result<()> {
    let old = before["leaderboards"]
        .as_array()
        .context("Missing before list")?;
    let new = after["leaderboards"]
        .as_array()
        .context("Missing after list")?;
    let added: Vec<_> = new
        .iter()
        .filter(|r| !old.iter().any(|o| o["id"] == r["id"]))
        .collect();
    ensure!(
        new.len() == old.len() + 1
            && old.iter().all(|r| new.contains(r))
            && added.len() == 1
            && added[0]["definition"] == serde_json::to_value(d)?,
        "Leaderboard persistence mismatch; inspect backups before retrying"
    );
    Ok(())
}
pub async fn create(driver: &WebDriver, app: u32, d: &Definition) -> Result<Value> {
    ensure!(
        !guard(app)?.exists(),
        "Inspect the uncertain leaderboard operation before leaderboards-discard"
    );
    let preview = plan(driver, app, d).await?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let dir = crate::paths::config(app)?
        .parent()
        .unwrap()
        .join("leaderboard-backups")
        .join(stamp.to_string());
    crate::paths::private_dir(&dir)?;
    write(&dir.join("before.json"), &preview)?;
    write(&dir.join("request.json"), &serde_json::to_value(d)?)?;
    let filled = run(driver, app, "fill", serde_json::to_value(d)?).await?;
    write(&dir.join("filled.json"), &filled)?;
    crate::recording::checkpoint(driver, app, "leaderboard-before-create").await?;
    run(driver, app, "observe", Value::Null).await?;
    write(
        &guard(app)?,
        &json!({"app_id":app,"backup":dir,"operation":"create_leaderboard"}),
    )?;
    crate::templates::unique(
        driver,
        &format!("{} {}", recipe()?.create_form, recipe()?.submit),
    )
    .await?
    .click()
    .await?;
    let ack = acknowledgement(driver).await?;
    write(&dir.join("response.json"), &ack)?;
    let after = inspect(driver, app).await?;
    write(&dir.join("after.json"), &after)?;
    verify(&preview["before"], &after, d)?;
    std::fs::remove_file(guard(app)?)?;
    Ok(
        json!({"created":true,"verified_after_reload":true,"backup":dir,"current":after,"publication_performed":false}),
    )
}
pub async fn discard(driver: &WebDriver, app: u32) -> Result<Value> {
    let current = inspect(driver, app).await?;
    if guard(app)?.exists() {
        std::fs::remove_file(guard(app)?)?;
    }
    Ok(
        json!({"discarded":true,"current":current,"note":"Clears local uncertainty only; does not delete or undo a leaderboard"}),
    )
}

async fn fixture(driver: &WebDriver) -> Result<()> {
    driver
        .execute(
            include_str!("leaderboards_fixture.js"),
            vec![serde_json::to_value(recipe()?)?],
        )
        .await?;
    Ok(())
}
pub async fn smoke(driver: &WebDriver) -> Result<()> {
    driver
        .goto("data:text/html,<title>Offline leaderboard fixture</title>")
        .await?;
    fixture(driver).await?;
    let before = run(driver, 42, "read", Value::Null).await?;
    ensure!(
        before["leaderboards"] == json!([]) && !before.to_string().contains("fixtureSensitive"),
        "Invalid or sensitive leaderboard extraction"
    );
    ensure!(
        run(driver, 43, "read", Value::Null).await.is_err(),
        "Accepted wrong leaderboard AppID"
    );
    let d: Definition = serde_json::from_value(
        json!({"newName":"example_score","display_name":"Example Score","sortmethod":"2","displaytype":"1","onlytrustedwrites":"0","onlyfriendsreads":"0","onlyusersinsameparty":"0","limitglobaltopentries":0,"limitrangearounduser":0}),
    )?;
    validate(&d, &before)?;
    run(driver, 42, "fill", serde_json::to_value(&d)?).await?;
    run(driver, 42, "observe", Value::Null).await?;
    crate::templates::unique(
        driver,
        &format!("{} {}", recipe()?.create_form, recipe()?.submit),
    )
    .await?
    .click()
    .await?;
    let ack = acknowledgement(driver).await?;
    ensure!(
        !ack.to_string().contains("fixtureSensitive"),
        "Acknowledgement leaked native binding"
    );
    let after = run(driver, 42, "read", Value::Null).await?;
    verify(&before, &after, &d)?;
    ensure!(
        validate(&d, &after).is_err(),
        "Duplicate leaderboard accepted"
    );
    let requests = driver
        .execute("return window.fixtureLeaderboardRequests", vec![])
        .await?;
    ensure!(
        requests.json().as_array().is_some_and(|r| r.len() == 1),
        "Unexpected creation count"
    );
    for script in [
        "document.querySelector('#create_leaderboard_form').action='https://example.invalid/'",
        "document.querySelector('[name=newName]').type='password'",
        "document.querySelector('[name=sortmethod]').options[0].text='Changed'",
        "document.querySelector('#create_leaderboard_form').append(document.querySelector('[name=newName]').cloneNode())",
        "window.SubmitCreateLeaderboard=()=>{}",
        "Array.from(document.querySelector('.appLeaderboardsDisplay').childNodes).filter(n=>n.nodeType===Node.TEXT_NODE).forEach(n=>n.remove())",
    ] {
        fixture(driver).await?;
        driver.execute(script, vec![]).await?;
        ensure!(
            run(driver, 42, "read", Value::Null).await.is_err(),
            "Leaderboard recipe drift accepted: {script}"
        );
    }
    fixture(driver).await?;
    run(driver, 42, "fill", serde_json::to_value(&d)?).await?;
    run(driver, 42, "observe", Value::Null).await?;
    driver
        .execute(
            "window.fixtureLeaderboardSuccess=false;SubmitCreateLeaderboard()",
            vec![],
        )
        .await?;
    ensure!(
        acknowledgement(driver).await.is_err(),
        "Rejected creation reported as successful"
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recipe_rejects_changed_destinations_and_controls() {
        let text = include_str!("../templates/store.toml");
        assert!(crate::templates::parse(text).is_ok());
        for changed in [
            text.replace(
                "action = \"/apps/editleaderboard/{app}\"",
                "action = \"/apps/publishing/{app}\"",
            ),
            text.replace(
                "empty_text = \"A leaderboard has not been created for this game\"",
                "empty_text = \"Loading\"",
            ),
            text.replace(
                "submit_href = \"javascript:SubmitCreateLeaderboard( );\"",
                "submit_href = \"javascript:DeleteAllLeaderboards();\"",
            ),
        ] {
            assert_ne!(changed, text);
            assert!(crate::templates::parse(&changed).is_err());
        }
    }
    #[test]
    fn strict_definition_and_preserved_records() {
        let value = json!({"newName":"example_score","display_name":"Example Score","sortmethod":"2","displaytype":"1","onlytrustedwrites":"0","onlyfriendsreads":"0","onlyusersinsameparty":"0","limitglobaltopentries":0,"limitrangearounduser":0});
        let d: Definition = serde_json::from_value(value.clone()).unwrap();
        let empty = json!({"leaderboards":[]});
        assert!(validate(&d, &empty).is_ok());
        let mut bad = d.clone();
        bad.sortmethod = "3".into();
        assert!(validate(&bad, &empty).is_err());
        let mut missing = value.clone();
        missing.as_object_mut().unwrap().remove("onlytrustedwrites");
        assert!(serde_json::from_value::<Definition>(missing).is_err());
        let old = json!({"id":"9","definition":{"newName":"existing"}});
        let before = json!({"leaderboards":[old.clone()]});
        let after = json!({"leaderboards":[old,{"id":"10","definition":value}]});
        assert!(verify(&before, &after, &d).is_ok());
        assert!(validate(&d, &after).is_err());
        let mut changed = after.clone();
        changed["leaderboards"][0]["definition"]["newName"] = json!("changed");
        assert!(verify(&before, &changed, &d).is_err());
        assert!(verify(&before, &before, &d).is_err());
    }
}
