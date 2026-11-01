use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use thirtyfour::prelude::*;

fn recipe() -> Result<crate::templates::PendingDiff> {
    crate::templates::load()?
        .pending_diff
        .context("No reviewed pending-diff recipe")
}

pub async fn identity(driver: &WebDriver, app: u32) -> Result<()> {
    let p = recipe()?;
    let url = driver.current_url().await?;
    ensure!(
        url.origin().ascii_serialization() == "https://partner.steamgames.com"
            && url.path() == p.path.replace("{app}", &app.to_string())
            && url.query().is_none()
            && url.fragment().is_none(),
        "Wrong technical publishing page or AppID"
    );
    crate::templates::unique(driver, &p.root).await?;
    let name = crate::templates::unique(driver, &p.identity)
        .await?
        .text()
        .await?;
    ensure!(
        name.trim().ends_with(&format!("({app})")),
        "Pending diff AppID mismatch"
    );
    ensure!(
        crate::templates::unique(driver, &p.heading)
            .await?
            .text()
            .await?
            .trim()
            == p.heading_text,
        "Pending diff page heading changed"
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

async fn extract(driver: &WebDriver, app: u32, mode: &str) -> Result<Value> {
    let result = driver
        .execute(
            include_str!("pending_diff.js"),
            vec![serde_json::to_value(recipe()?)?, json!(app), json!(mode)],
        )
        .await?;
    Ok(result.json().clone())
}

pub async fn read(driver: &WebDriver, app: u32) -> Result<Value> {
    let p = recipe()?;
    // This is navigation to a page, followed only by its reviewed View Diffs link.
    driver
        .goto(format!(
            "https://partner.steamgames.com{}",
            p.path.replace("{app}", &app.to_string())
        ))
        .await?;
    identity(driver, app).await?;
    extract(driver, app, "controls").await?;
    crate::recording::checkpoint(driver, app, "pending-diff-before-read").await?;
    let button = crate::templates::unique(driver, &p.button).await?;
    ensure!(
        button.is_displayed().await? && button.is_enabled().await?,
        "View Diffs control is unavailable"
    );
    button.click().await?;
    let mut report = Value::Null;
    for _ in 0..150 {
        identity(driver, app).await?;
        report = extract(driver, app, "read").await?;
        if !report.is_null() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    ensure!(
        !report.is_null(),
        "Native diff did not load within 30 seconds; failure is not an empty diff"
    );
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let dir = crate::paths::config(app)?
        .parent()
        .context("Invalid app directory")?
        .join("pending-diffs")
        .join(stamp.to_string());
    crate::paths::private_dir(&dir)?;
    // Keep the exact rendered source privately, including original whitespace.
    std::fs::write(
        dir.join("native-diff.txt"),
        report["source_html"]
            .as_str()
            .context("Missing native diff source")?,
    )?;
    report
        .as_object_mut()
        .context("Invalid diff result")?
        .remove("source_html");
    report["read_only"] = json!(true);
    report["publication_performed"] = json!(false);
    report["coverage"] = json!(
        "Native technical metadata diff only; store page drafts and other scopes are not covered"
    );
    std::fs::write(dir.join("diff.json"), serde_json::to_vec_pretty(&report)?)?;
    crate::recording::event(
        "pending-diff.read",
        json!({"app_id":app,"scope":p.scope,"status":report["status"],"snapshot":dir}),
    )?;
    crate::recording::checkpoint(driver, app, "pending-diff-read").await?;
    report["snapshot"] = json!(dir);
    Ok(report)
}

pub async fn smoke(driver: &WebDriver) -> Result<()> {
    driver
        .goto("data:text/html,<title>Offline pending diff fixture</title>")
        .await?;
    fixture(driver).await?;
    extract(driver, 42, "controls").await?;
    ensure!(
        extract(driver, 43, "controls").await.is_err(),
        "Diff accepted another AppID"
    );
    ensure!(
        extract(driver, 42, "read").await?.is_null(),
        "Unloaded diff was treated as empty"
    );
    crate::templates::unique(driver, &recipe()?.button)
        .await?
        .click()
        .await?;
    let report = extract(driver, 42, "read").await?;
    ensure!(
        report["status"] == "changes"
            && report["sections"][0]["removed"][0] == "\"limit\"\t\"2\"\n"
            && report["sections"][0]["added"][0] == "\"limit\"\t\"3\"\n",
        "Diff lost change direction or formatting"
    );
    let requests = driver.execute("return fixtureRequests", vec![]).await?;
    ensure!(
        requests.json()
            == &json!([{"url":"https://partner.steamgames.com/apps/diff/42","method":"post","section":"technical"}]),
        "Diff used an unexpected endpoint or request method"
    );
    ensure!(
        !report.to_string().contains("fixture-sensitive"),
        "Diff leaked unrelated private controls"
    );
    driver
        .execute(
            "document.querySelector('#appDiff').innerHTML='<pre>[No changes detected.]</pre>'",
            vec![],
        )
        .await?;
    ensure!(
        extract(driver, 42, "read").await?["status"] == "no_changes",
        "Explicit empty diff was not recognized"
    );
    for (script, message) in [
        (
            "document.querySelector('#appDiff').innerHTML='<pre>Request failed</pre>'",
            "error as empty diff",
        ),
        (
            "document.querySelector('#appDiff').innerHTML='<pre></pre>'",
            "empty malformed result",
        ),
        (
            "document.querySelector('#appDiff').innerHTML='Failure<pre>[No changes detected.]</pre>'",
            "error text outside no-changes result",
        ),
        (
            "document.querySelector('#appDiff').innerHTML='<pre><ins class=diff_delete>wrong class</ins></pre>'",
            "reversed change semantics",
        ),
        (
            "document.querySelector('#appDiff').innerHTML='<pre><form>unexpected controls</form></pre>'",
            "unexpected diff markup",
        ),
        (
            "document.querySelector('#diff_link').setAttribute('onclick','PrepareApp(42,\"technical\")')",
            "prepare control substituted for diff",
        ),
        (
            "document.querySelector('#pre_publish_actions').append(document.querySelector('#diff_link').cloneNode(true))",
            "ambiguous diff controls",
        ),
        (
            "window.g_szBaseURL='https://example.invalid'",
            "redirected request origin",
        ),
        (
            "window.DiffApp=function(){throw Error('changed')}",
            "changed native handler",
        ),
    ] {
        driver.execute(script, vec![]).await?;
        ensure!(
            extract(driver, 42, "read").await.is_err(),
            "Diff fixture accepted {message}"
        );
        fixture(driver).await?;
    }
    Ok(())
}

async fn fixture(driver: &WebDriver) -> Result<()> {
    driver
        .execute(
            include_str!("pending_diff_fixture.js"),
            vec![serde_json::to_value(recipe()?)?],
        )
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn diff_recipe_rejects_write_endpoints_and_controls() {
        let source = include_str!("../templates/store.toml");
        for replacement in [
            "/apps/publish/{app}",
            "/apps/prepare/{app}",
            "/apps/revert/{app}",
        ] {
            assert!(
                crate::templates::parse(&source.replace(
                    "request_path = \"/apps/diff/{app}\"",
                    &format!("request_path = \"{replacement}\"")
                ))
                .is_err()
            );
        }
        assert!(
            crate::templates::parse(&source.replace(
                "button_text = \"View Diffs\"",
                "button_text = \"Publish to Steam\""
            ))
            .is_err()
        );
    }
}
