use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use thirtyfour::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attestations {
    pub tested_on_another_pc: bool,
    pub reviewers_can_access_all_content: bool,
    pub all_listed_features_implemented: bool,
    pub all_promised_languages_present: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    pub notes: String,
    pub attestations: Attestations,
    pub features: Vec<String>,
    pub languages: Vec<String>,
}
fn recipe() -> Result<crate::templates::BuildReview> {
    crate::templates::load()?
        .build_review
        .context("No reviewed build-review recipe")
}
pub fn guard(app: u32) -> Result<PathBuf> {
    Ok(crate::paths::config(app)?
        .parent()
        .context("Invalid app path")?
        .join("build-review-operation.json"))
}
pub async fn identity(driver: &WebDriver, app: u32) -> Result<()> {
    let p = recipe()?;
    let url = driver.current_url().await?;
    ensure!(
        url.origin().ascii_serialization() == "https://partner.steamgames.com"
            && url.path() == p.path.replace("{app}", &app.to_string())
            && url.query().is_none()
            && url.fragment().is_none(),
        "Wrong build-review landing page or AppID"
    );
    crate::templates::unique(driver, &p.root).await?;
    let text = crate::templates::unique(driver, &p.identity)
        .await?
        .text()
        .await?;
    ensure!(
        text.lines()
            .next()
            .is_some_and(|s| s.trim().ends_with(&format!("({app})"))),
        "Build-review AppID mismatch"
    );
    ensure!(
        driver
            .find_all(By::Css("input[type=password]"))
            .await?
            .is_empty(),
        "Not an authenticated page"
    );
    Ok(())
}
async fn run(driver: &WebDriver, app: u32, mode: &str, value: Value) -> Result<Value> {
    let result = driver
        .execute(
            include_str!("build_review.js"),
            vec![
                serde_json::to_value(recipe()?)?,
                json!(app),
                json!(mode),
                value,
            ],
        )
        .await?;
    Ok(result.json().clone())
}
async fn snapshot(driver: &WebDriver, app: u32) -> Result<Value> {
    identity(driver, app).await?;
    run(driver, app, "read", Value::Null).await
}
pub async fn inspect(driver: &WebDriver, app: u32) -> Result<Value> {
    let p = recipe()?;
    driver
        .goto(format!(
            "https://partner.steamgames.com{}",
            p.path.replace("{app}", &app.to_string())
        ))
        .await?;
    let report = snapshot(driver, app).await?;
    crate::recording::checkpoint(driver, app, "build-review-read").await?;
    Ok(report)
}
fn validate(definition: &Definition, current: &Value) -> Result<()> {
    let a = &definition.attestations;
    ensure!(
        a.tested_on_another_pc
            && a.reviewers_can_access_all_content
            && a.all_listed_features_implemented
            && a.all_promised_languages_present,
        "All four build-review attestations require explicit true values based on the user's actual checks"
    );
    crate::typography::validate(&definition.notes)?;
    ensure!(
        definition.notes == definition.notes.trim(),
        "Review notes must not have surrounding whitespace; native submission trims them"
    );
    ensure!(
        !definition
            .notes
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t')),
        "Control character in review notes"
    );
    ensure!(
        current["status"] == "ready_to_submit",
        "Build is already in review or is not ready; do not submit again"
    );
    ensure!(
        current["features"] == json!(definition.features)
            && current["languages"] == json!(definition.languages),
        "Promised features/languages differ from the explicit request; inspect and review the current checklist"
    );
    Ok(())
}
pub async fn plan(driver: &WebDriver, app: u32, definition: &Definition) -> Result<Value> {
    let current = inspect(driver, app).await?;
    validate(definition, &current)?;
    Ok(
        json!({"app_id":app,"operation":"submit_build_for_review","definition":definition,"current":current,"submitted":false,"publication_performed":false,
        "scope":"Native app build-review queue; does not upload a binary or select a build ID/branch"}),
    )
}
fn write(path: &Path, value: &Value) -> Result<()> {
    std::fs::write(path, serde_json::to_vec_pretty(value)?)?;
    Ok(())
}
async fn acknowledgement(driver: &WebDriver) -> Result<Value> {
    let script = "try{return JSON.parse(sessionStorage.getItem('steamprojectBuildReviewAck')||'null')||window.__steamprojectBuildReviewAck||null;}catch(e){return window.__steamprojectBuildReviewAck||null;}";
    for _ in 0..150 {
        if let Ok(result) = driver.execute(script, vec![]).await {
            let ack = result.json();
            if !ack.is_null() {
                ensure!(
                    ack["ok"] == true && ack["success"] == true,
                    "Native build-review submission was not acknowledged; inspect before retrying"
                );
                return Ok(ack.clone());
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    anyhow::bail!(
        "Build-review acknowledgement timed out; inspect current state and private backup before retrying"
    )
}
pub async fn submit(driver: &WebDriver, app: u32, definition: &Definition) -> Result<Value> {
    ensure!(
        !guard(app)?.exists(),
        "Inspect the previous build-review outcome and backup before build-review-discard"
    );
    let preview = plan(driver, app, definition).await?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let dir = crate::paths::config(app)?
        .parent()
        .unwrap()
        .join("build-review-backups")
        .join(stamp.to_string());
    crate::paths::private_dir(&dir)?;
    write(&dir.join("before.json"), &preview)?;
    let p = recipe()?;
    crate::templates::unique(driver, &p.opener)
        .await?
        .click()
        .await?;
    let mut current = Value::Null;
    for _ in 0..50 {
        current = snapshot(driver, app).await?;
        if current["modal_open"] == true {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    ensure!(
        current["modal_open"] == true,
        "Native build-review modal did not open"
    );
    validate(definition, &current)?;
    run(driver, app, "fill", serde_json::to_value(definition)?).await?;
    let filled = snapshot(driver, app).await?;
    validate(definition, &filled)?;
    ensure!(
        filled["assertions"]
            .as_object()
            .context("Missing attestations")?
            .values()
            .all(|a| a["checked"] == true),
        "Attestation readback failed"
    );
    write(&dir.join("filled.json"), &filled)?;
    crate::recording::checkpoint(driver, app, "build-review-before-submit").await?;
    run(driver, app, "observe", Value::Null).await?;
    write(
        &guard(app)?,
        &json!({"app_id":app,"operation":"submit_build_for_review","backup":dir}),
    )?;
    crate::recording::event(
        "build-review.submit.begin",
        json!({"app_id":app,"backup":dir}),
    )?;
    crate::templates::unique(driver, &p.submit)
        .await?
        .click()
        .await?;
    let ack = acknowledgement(driver).await?;
    write(&dir.join("response.json"), &ack)?;
    let mut after = Value::Null;
    for _ in 0..100 {
        if let Ok(s) = snapshot(driver, app).await
            && s["status"] == "in_review"
        {
            after = s;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    ensure!(
        after["status"] == "in_review",
        "Native response succeeded but review-queue state was not verified; inspect before retrying"
    );
    driver.refresh().await?;
    let after = snapshot(driver, app).await?;
    write(&dir.join("after.json"), &after)?;
    ensure!(
        after["status"] == "in_review"
            && after["submitted_on"]
                .as_str()
                .is_some_and(|s| !s.is_empty()),
        "Build-review queue did not persist after reload"
    );
    ensure!(
        after["features"] == filled["features"] && after["languages"] == filled["languages"],
        "Promised checklist changed during review submission"
    );
    driver.execute("$J(document).off('ajaxComplete.steamprojectBuildReview');try{sessionStorage.removeItem('steamprojectBuildReviewAck');}catch(e){}delete window.__steamprojectBuildReviewAck;",vec![]).await?;
    std::fs::remove_file(guard(app)?)?;
    crate::recording::event(
        "build-review.submit.verified",
        json!({"app_id":app,"backup":dir}),
    )?;
    Ok(
        json!({"submitted":true,"verified_after_reload":true,"publication_performed":false,"backup":dir,"current":after,
        "notes_persistence":"Submitted through native form; landing page does not expose saved notes for independent readback"}),
    )
}
pub async fn discard(driver: &WebDriver, app: u32) -> Result<Value> {
    let current = inspect(driver, app).await?;
    let path = guard(app)?;
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    Ok(
        json!({"discarded":true,"current":current,"note":"Clears local uncertainty only; does not cancel or undo a submitted review"}),
    )
}

pub async fn smoke(driver: &WebDriver) -> Result<()> {
    driver
        .goto("data:text/html,<title>Offline build review fixture</title>")
        .await?;
    fixture(driver).await?;
    let initial = run(driver, 42, "read", Value::Null).await?;
    ensure!(
        initial["status"] == "ready_to_submit" && initial["modal_open"] == false,
        "Invalid initial build-review state"
    );
    ensure!(
        run(driver, 43, "read", Value::Null).await.is_err(),
        "Build review accepted another AppID"
    );
    ensure!(
        !initial.to_string().contains("fixtureSensitive"),
        "Build-review read leaked credentials"
    );
    let definition = Definition {
        notes: "Example testing instructions.".into(),
        attestations: Attestations {
            tested_on_another_pc: true,
            reviewers_can_access_all_content: true,
            all_listed_features_implemented: true,
            all_promised_languages_present: true,
        },
        features: vec!["Example feature".into()],
        languages: vec!["English".into()],
    };
    validate(&definition, &initial)?;
    crate::templates::unique(driver, &recipe()?.opener)
        .await?
        .click()
        .await?;
    ensure!(
        run(driver, 42, "read", Value::Null).await?["modal_open"] == true,
        "Native review modal did not open"
    );
    let mut missing = definition.clone();
    missing.attestations.tested_on_another_pc = false;
    ensure!(
        run(driver, 42, "fill", serde_json::to_value(&missing)?)
            .await
            .is_err(),
        "Missing attestation was checked automatically"
    );
    run(driver, 42, "fill", serde_json::to_value(&definition)?).await?;
    run(driver, 42, "observe", Value::Null).await?;
    crate::templates::unique(driver, &recipe()?.submit)
        .await?
        .click()
        .await?;
    let ack = acknowledgement(driver).await?;
    ensure!(
        !ack.to_string().contains("fixtureSensitive"),
        "Build-review acknowledgement leaked credentials"
    );
    let after = run(driver, 42, "read", Value::Null).await?;
    ensure!(
        after["status"] == "in_review" && validate(&definition, &after).is_err(),
        "Duplicate build review was not blocked"
    );
    let requests = driver
        .execute("return fixtureReviewRequests", vec![])
        .await?;
    ensure!(
        requests.json()
            == &json!([{"url":"https://partner.steamgames.com/apps/markbuildforreview/42","method":"POST","notes":definition.notes,"all_checked":true}]),
        "Native build-review submission used unexpected payload or route"
    );
    fixture(driver).await?;
    crate::templates::unique(driver, &recipe()?.opener)
        .await?
        .click()
        .await?;
    run(driver, 42, "fill", serde_json::to_value(&definition)?).await?;
    driver
        .execute("window.fixtureReviewSuccess=false", vec![])
        .await?;
    run(driver, 42, "observe", Value::Null).await?;
    crate::templates::unique(driver, &recipe()?.submit)
        .await?
        .click()
        .await?;
    ensure!(
        acknowledgement(driver).await.is_err(),
        "Rejected submission was reported as accepted"
    );
    for (script, message) in [
        (
            "document.querySelector('label[for=confirm_build_ready_li_1]').textContent='Different assertion'",
            "changed assertion",
        ),
        (
            "document.querySelector('#confirm_build_ready_dialog').insertAdjacentHTML('beforeend','<input class=confirm_build_ready_checkbox type=checkbox>')",
            "new mandatory checkbox",
        ),
        (
            "document.querySelector('#confirm_build_ready_li_1').type='text'",
            "changed control type",
        ),
        (
            "document.querySelector('#confirm_build_ready_submit').setAttribute('onclick','PublishApp()')",
            "publication button substituted",
        ),
        (
            "window.MarkBuildReadyForReview=function(){}",
            "changed submission handler",
        ),
        (
            "document.querySelector('#confirm_build_ready_submit').after(document.querySelector('#confirm_build_ready_submit').cloneNode(true))",
            "ambiguous submit",
        ),
    ] {
        fixture(driver).await?;
        driver.execute(script, vec![]).await?;
        ensure!(
            run(driver, 42, "read", Value::Null).await.is_err(),
            "Build-review fixture accepted {message}"
        );
    }
    Ok(())
}
async fn fixture(driver: &WebDriver) -> Result<()> {
    driver
        .execute(
            include_str!("build_review_fixture.js"),
            vec![serde_json::to_value(recipe()?)?],
        )
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn definition() -> Definition {
        Definition {
            notes: "Testing instructions.".into(),
            attestations: Attestations {
                tested_on_another_pc: true,
                reviewers_can_access_all_content: true,
                all_listed_features_implemented: true,
                all_promised_languages_present: true,
            },
            features: vec!["Example feature".into()],
            languages: vec!["English".into()],
        }
    }
    #[test]
    fn submission_requires_truthful_explicit_attestations_and_current_promises() {
        let d = definition();
        let current =
            json!({"status":"ready_to_submit","features":d.features,"languages":d.languages});
        assert!(validate(&d, &current).is_ok());
        let mut bad = d.clone();
        bad.attestations.all_promised_languages_present = false;
        assert!(validate(&bad, &current).is_err());
        bad = d.clone();
        bad.features.push("New feature".into());
        assert!(validate(&bad, &current).is_err());
        bad = d.clone();
        bad.languages.push("French".into());
        assert!(validate(&bad, &current).is_err());
        bad = d.clone();
        bad.notes = " invented\u{2014}text ".into();
        assert!(validate(&bad, &current).is_err());
        let mut queued = current;
        queued["status"] = json!("in_review");
        assert!(validate(&d, &queued).is_err());
    }
    #[test]
    fn review_recipes_cannot_target_publication_or_change_assertions() {
        let source = include_str!("../templates/store.toml");
        assert!(
            crate::templates::parse(&source.replace(
                "submit_path = \"/apps/markbuildforreview/{app}\"",
                "submit_path = \"/apps/publish/{app}\""
            ))
            .is_err()
        );
        assert!(
            crate::templates::parse(&source.replace(
                "label = \"All promised languages are present in the build\"",
                "label = \"Different claim\""
            ))
            .is_err()
        );
    }
}
