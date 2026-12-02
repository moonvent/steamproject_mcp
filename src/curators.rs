use anyhow::{Context, Result, ensure};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::PathBuf};
use thirtyfour::prelude::*;

#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Query {
    pub term: String,
    pub language: String,
    pub tags: Vec<String>,
    pub os: Vec<String>,
    pub vr_only: bool,
    pub page: u32,
}
impl Query {
    fn validate(&self) -> Result<()> {
        ensure!(
            self.term.encode_utf16().count() <= 64 && self.page > 0,
            "Invalid curator search term or page"
        );
        ensure!(
            self.tags.len() <= 3
                && self.tags.iter().all(|s| !s.is_empty())
                && self.tags.iter().collect::<BTreeSet<_>>().len() == self.tags.len(),
            "Supply at most three distinct native tag names"
        );
        ensure!(
            self.os
                .iter()
                .all(|s| matches!(s.as_str(), "windows" | "mac" | "linux"))
                && self.os.iter().collect::<BTreeSet<_>>().len() == self.os.len(),
            "Invalid or repeated OS filter"
        );
        Ok(())
    }
    fn canonical(&self) -> Self {
        let mut q = self.clone();
        q.os = ["windows", "mac", "linux"]
            .into_iter()
            .filter(|s| self.os.iter().any(|v| v == s))
            .map(String::from)
            .collect();
        q
    }
}
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Recipient {
    /// Exact native curator ID returned by curator-search.
    pub curator_id: String,
    /// Exact native name returned by curator-search. It is rechecked before send.
    pub expected_name: String,
    pub copies: u32,
    /// Optional complete search that locates this recipient, including its page.
    /// When omitted, search the exact name with no tag, OS or language restriction.
    pub search: Option<Query>,
}
impl Recipient {
    fn query(&self) -> Query {
        self.search.clone().unwrap_or_else(|| Query {
            term: self.expected_name.clone(),
            language: "all".into(),
            tags: vec![],
            os: vec![],
            vr_only: false,
            page: 1,
        })
    }
}
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    pub recipients: Vec<Recipient>,
    pub message: String,
}
fn validate(d: &Definition) -> Result<()> {
    ensure!(
        !d.message.trim().is_empty() && d.message.encode_utf16().count() <= 1800,
        "Curator message must contain 1..1800 UTF-16 units"
    );
    crate::typography::validate(&d.message)?;
    ensure!(
        !d.recipients.is_empty() && d.recipients.len() <= 100,
        "Supply 1..100 specifically authorized curators"
    );
    let mut ids = BTreeSet::new();
    for r in &d.recipients {
        ensure!(
            r.curator_id
                .parse::<u32>()
                .is_ok_and(|n| n > 0 && n.to_string() == r.curator_id),
            "Curator ID must be a canonical positive 32-bit decimal string"
        );
        ensure!(ids.insert(&r.curator_id), "Repeated curator recipient");
        ensure!(
            !r.expected_name.is_empty() && (1..=5).contains(&r.copies),
            "Supply the exact curator name and 1..5 copies"
        );
        r.query().validate()?;
    }
    Ok(())
}
fn recipe() -> Result<crate::templates::Curators> {
    crate::templates::load()?
        .curators
        .context("No reviewed Curator Connect recipe")
}
pub fn guard(app: u32) -> Result<PathBuf> {
    Ok(crate::paths::config(app)?
        .parent()
        .context("Invalid app path")?
        .join("curator-operation.json"))
}
async fn run(driver: &WebDriver, app: u32, mode: &str, value: Value) -> Result<Value> {
    Ok(driver
        .execute(
            include_str!("curators.js"),
            vec![json!(recipe()?), json!(app), json!(mode), value],
        )
        .await?
        .json()
        .clone())
}
pub async fn identity(driver: &WebDriver, app: u32) -> Result<()> {
    run(driver, app, "identity", Value::Null).await?;
    Ok(())
}
async fn wait(driver: &WebDriver, app: u32, query: bool) -> Result<()> {
    for _ in 0..150 {
        let state = run(driver, app, "ready", Value::Null).await?;
        if state["ready"] == true {
            if query {
                let ack = &state["search_ack"];
                ensure!(
                    ack["status"]
                        .as_u64()
                        .is_some_and(|n| (200..300).contains(&n))
                        && ack["parameters"].is_string()
                        && ack["parameters"] == ack["expected"],
                    "Native curator search failed or returned an unrelated response"
                );
            }
            return Ok(());
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    anyhow::bail!("Curator search did not finish; loading is not an empty list")
}
fn write(path: &std::path::Path, value: &Value) -> Result<()> {
    std::fs::write(path, serde_json::to_vec_pretty(value)?)?;
    Ok(())
}
async fn clean_before_navigation(driver: &WebDriver, app: u32) -> Result<()> {
    let p = recipe()?;
    let url = driver.current_url().await?;
    if url.origin().ascii_serialization() == p.origin
        && url.path() == p.search_path.replace("{app}", &app.to_string())
    {
        wait(driver, app, false).await?;
        let state = run(driver, app, "read", Value::Null).await?;
        if !state["selected"]
            .as_array()
            .context("Missing selected list")?
            .is_empty()
            || state["message"] != ""
        {
            let path = guard(app)?;
            ensure!(
                path.exists(),
                "Unsaved curator selection/message exists; finish it manually before navigation"
            );
            let g: Value = serde_json::from_slice(&std::fs::read(path)?)?;
            let d: Definition = serde_json::from_value(g["definition"].clone())?;
            let selected = state["selected"].as_array().unwrap();
            ensure!(
                selected.len() <= d.recipients.len()
                    && selected
                        .iter()
                        .zip(&d.recipients)
                        .all(|(v, r)| v["curator_id"] == r.curator_id
                            && v["expected_name"] == r.expected_name
                            && v["copies"] == r.copies)
                    && (state["message"] == "" || state["message"] == d.message),
                "Curator form contains unrelated manual changes; preserve and finish them manually"
            );
            let dir = g["backup"]
                .as_str()
                .context("Missing curator backup path")?;
            write(&PathBuf::from(dir).join("unsaved-recovery.json"), &state)?;
            // Only the adapter's backed-up pending form can be abandoned on recovery.
            run(driver, app, "recover", json!(d)).await?;
        }
    }
    Ok(())
}
async fn open(driver: &WebDriver, app: u32, kind: &str) -> Result<()> {
    clean_before_navigation(driver, app).await?;
    let p = recipe()?;
    let path = if kind == "manage" {
        p.manage_path
    } else {
        p.search_path
    };
    driver
        .goto(format!(
            "{}{}",
            p.origin,
            path.replace("{app}", &app.to_string())
        ))
        .await?;
    identity(driver, app).await
}
pub async fn inspect(driver: &WebDriver, app: u32) -> Result<Value> {
    open(driver, app, "manage").await?;
    let result = run(driver, app, "read", Value::Null).await?;
    crate::recording::checkpoint(driver, app, "curators-history").await?;
    Ok(result)
}
async fn search_current(driver: &WebDriver, app: u32, query: Option<&Query>) -> Result<Value> {
    wait(driver, app, false).await?;
    let before = run(driver, app, "selection", Value::Null).await?;
    if let Some(query) = query {
        query.validate()?;
        // A list built with curator-add survives searches; a typed message does not.
        let keep = before["selected"].as_array().is_some_and(|a| !a.is_empty());
        let request = if keep {
            json!({"query":query.canonical(),"preserve_selection":true})
        } else {
            json!(query.canonical())
        };
        run(driver, app, "query", request).await?;
        wait(driver, app, true).await?;
    }
    let result = run(driver, app, "read", Value::Null).await?;
    ensure!(
        result["selected"] == before["selected"] && result["message"] == before["message"],
        "Curator search changed the unsaved list or message; inspect the page manually"
    );
    if let Some(query) = query {
        ensure!(
            result["filters"] == json!(query.canonical()),
            "Native curator search readback differs from the requested filters/page"
        );
    }
    Ok(result)
}
pub async fn search(
    driver: &WebDriver,
    app: u32,
    query: Option<&Query>,
    include_options: bool,
) -> Result<Value> {
    if let Some(q) = query {
        q.validate()?;
    }
    let p = recipe()?;
    let url = driver.current_url().await?;
    if url.origin().ascii_serialization() != p.origin
        || url.path() != p.search_path.replace("{app}", &app.to_string())
    {
        open(driver, app, "search").await?;
    }
    let mut result = search_current(driver, app, query).await?;
    if !include_options {
        let object = result.as_object_mut().context("Invalid curator result")?;
        object.remove("languages");
        object.remove("tag_catalog");
    }
    crate::recording::checkpoint(driver, app, "curators-search").await?;
    Ok(result)
}
pub async fn plan(driver: &WebDriver, app: u32, d: &Definition) -> Result<Value> {
    validate(d)?;
    ensure!(
        !guard(app)?.exists(),
        "Inspect offers and private backups before curators-discard; an uncertain send must not be retried"
    );
    let before = inspect(driver, app).await?;
    ensure!(
        before["offers_available"]
            .as_u64()
            .context("Missing offer limit")?
            >= d.recipients.len() as u64,
        "Not enough available curator offers"
    );
    let offers = before["offers"]
        .as_array()
        .context("Missing current offers")?;
    ensure!(
        d.recipients
            .iter()
            .all(|r| !offers.iter().any(|o| o["curator_id"] == r.curator_id)),
        "A recipient already has an offer; changing or resending it is unsupported"
    );
    open(driver, app, "search").await?;
    let mut resolved = Vec::new();
    for r in &d.recipients {
        let result = search_current(driver, app, Some(&r.query())).await?;
        let found = result["curators"].as_array().context("Missing native search results")?.iter().find(|c| c["curator_id"] == r.curator_id).context("Curator ID not found on the specified search page; supply its exact search filters/page")?;
        ensure!(
            found["name"] == r.expected_name,
            "Curator name changed; review a fresh search result"
        );
        resolved.push(json!({"curator_id":r.curator_id,"expected_name":r.expected_name,"copies":r.copies,"url":found["url"]}));
    }
    Ok(
        json!({"app_id":app,"definition":d,"before":before,"recipients":resolved,"sent":false,"operation":"send_curator_offers","immediately_playable":true}),
    )
}
fn verify(before: &Value, after: &Value, d: &Definition) -> Result<()> {
    let old = before["offers"]
        .as_array()
        .context("Missing previous offers")?;
    let new = after["offers"].as_array().context("Missing fresh offers")?;
    ensure!(
        new.len() == old.len() + d.recipients.len(),
        "Unexpected curator offer count after send"
    );
    // Acceptance can race with readback. Quantities, identity and dates must stay
    // fixed; only remaining copies and native status may change for old offers.
    for o in old {
        let n = new
            .iter()
            .find(|n| n["curator_id"] == o["curator_id"])
            .context("An existing curator offer disappeared")?;
        ensure!(
            [
                "curator_id",
                "name",
                "url",
                "copies_offered",
                "date_offered_text"
            ]
            .iter()
            .all(|k| n[k] == o[k])
                && n["copies_remaining"]
                    .as_u64()
                    .zip(o["copies_remaining"].as_u64())
                    .is_some_and(|(n, o)| n <= o),
            "An unrelated curator offer changed unexpectedly"
        );
    }
    for r in &d.recipients {
        let n = new
            .iter()
            .find(|n| n["curator_id"] == r.curator_id)
            .context("Sent curator offer was not found after reload")?;
        ensure!(
            n["name"] == r.expected_name
                && n["copies_offered"] == r.copies
                && n["copies_remaining"]
                    .as_u64()
                    .is_some_and(|n| n <= u64::from(r.copies)),
            "Persisted curator recipient or copy count differs"
        );
    }
    ensure!(
        after["offers_sent"].as_u64()
            == before["offers_sent"]
                .as_u64()
                .map(|n| n + d.recipients.len() as u64)
            && after["offers_available"].as_u64()
                == before["offers_available"]
                    .as_u64()
                    .and_then(|n| n.checked_sub(d.recipients.len() as u64)),
        "Curator offer counters did not match the send"
    );
    Ok(())
}
pub async fn send(driver: &WebDriver, app: u32, d: &Definition) -> Result<Value> {
    let preview = plan(driver, app, d).await?;
    // Recheck management after searches, before filling any recipient controls.
    let current = inspect(driver, app).await?;
    ensure!(
        current == preview["before"],
        "Curator offers changed while planning; inspect again before sending"
    );
    open(driver, app, "search").await?;
    wait(driver, app, false).await?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let dir = crate::paths::config(app)?
        .parent()
        .unwrap()
        .join("curator-backups")
        .join(stamp.to_string());
    crate::paths::private_dir(&dir)?;
    write(&dir.join("before.json"), &preview["before"])?;
    write(&dir.join("request.json"), &json!(d))?;
    write(&dir.join("plan.json"), &preview)?;
    write(
        &guard(app)?,
        &json!({"app_id":app,"backup":dir,"definition":d,"stage":"preparing"}),
    )?;
    for r in preview["recipients"]
        .as_array()
        .context("Missing resolved recipients")?
    {
        run(driver, app, "add", r.clone()).await?;
    }
    run(driver, app, "fill", json!(d)).await?;
    let filled = run(driver, app, "verify", json!(d)).await?;
    write(&dir.join("filled.json"), &filled)?;
    crate::recording::checkpoint(driver, app, "curators-before-send").await?;
    run(driver, app, "arm", json!(d)).await?;
    write(
        &guard(app)?,
        &json!({"app_id":app,"backup":dir,"definition":d,"stage":"submission_attempted"}),
    )?;
    crate::templates::unique(driver, &recipe()?.send_button)
        .await?
        .click()
        .await?;
    let p = recipe()?;
    let allowed = [
        p.send_path.replace("{app}", &app.to_string()),
        p.manage_path.replace("{app}", &app.to_string()),
    ];
    let mut acknowledgement = None;
    for _ in 0..150 {
        let url = driver.current_url().await?;
        ensure!(
            url.origin().ascii_serialization() == p.origin,
            "Curator send left the expected origin; inspect before retrying"
        );
        if allowed.iter().any(|path| path == url.path())
            && url.query().is_none()
            && url.fragment().is_none()
        {
            let response=driver.execute("return {ready:document.readyState==='complete',status:performance.getEntriesByType('navigation')[0]?.responseStatus,identity:document.querySelector(arguments[0])?.textContent.trim(),password:!!document.querySelector('input[type=password]')};",vec![json!(p.identity)]).await?.json().clone();
            if response["ready"] == true {
                ensure!(
                    response["status"]
                        .as_u64()
                        .is_some_and(|n| (200..300).contains(&n))
                        && response["password"] == false
                        && response["identity"]
                            .as_str()
                            .is_some_and(|s| s.ends_with(&format!("({app})"))),
                    "Native curator submission response is not an authenticated acknowledgement; inspect offers before retrying"
                );
                acknowledgement = Some(json!({"http_status":response["status"],"path":url.path()}));
                let html = driver
                    .execute("return document.documentElement.outerHTML", vec![])
                    .await?
                    .json()
                    .as_str()
                    .context("Missing response markup")?
                    .to_owned();
                std::fs::write(dir.join("response.html"), html)?;
                break;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    let acknowledgement = acknowledgement.context(
        "No native curator send acknowledgement; inspect offers/backups before retrying",
    )?;
    write(&dir.join("acknowledgement.json"), &acknowledgement)?;
    let after = inspect(driver, app).await?;
    write(&dir.join("after.json"), &after)?;
    verify(&preview["before"], &after, d)?;
    std::fs::remove_file(guard(app)?)?;
    Ok(
        json!({"app_id":app,"sent":true,"verified":true,"recipients":d.recipients,"acknowledgement":acknowledgement,"after":after,"backup":dir,"message_verification":"Exact native form readback before submission; management does not expose saved message text","publication_performed":false}),
    )
}
/// Message to type into the native form for a list built with curator-add.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MessageRequest {
    /// Complete message, 1..1800 UTF-16 units; the native field must be empty.
    pub message: String,
}

/// Type the message for a list built with curator-add. Never submits the form.
pub async fn fill_message(driver: &WebDriver, app: u32, message: &str) -> Result<Value> {
    ensure!(
        !message.trim().is_empty() && message.encode_utf16().count() <= 1800,
        "Curator message must contain 1..1800 UTF-16 units"
    );
    crate::typography::validate(message)?;
    ensure!(
        !guard(app)?.exists(),
        "Inspect offers and private backups before curators-discard; an uncertain send must not be retried"
    );
    let p = recipe()?;
    let url = driver.current_url().await?;
    ensure!(
        url.origin().ascii_serialization() == p.origin
            && url.path() == p.search_path.replace("{app}", &app.to_string()),
        "Open the Curator Connect search page with a list built by curator-add first"
    );
    wait(driver, app, false).await?;
    let before = run(driver, app, "selection", Value::Null).await?;
    ensure!(
        before["selected"].as_array().is_some_and(|a| !a.is_empty()),
        "The native list is empty; add recipients with curator-add first"
    );
    ensure!(
        before["message"] == "",
        "The native message field already has text; it is left unchanged"
    );
    run(driver, app, "fill", json!({"message":message})).await?;
    let after = run(driver, app, "selection", Value::Null).await?;
    ensure!(
        after["selected"] == before["selected"] && after["message"] == message,
        "Native list or message readback differs; inspect the page"
    );
    crate::recording::checkpoint(driver, app, "curators-message").await?;
    Ok(json!({
        "app_id": app,
        "selected": after["selected"],
        "message": after["message"],
        "sent": false,
        "note": "Only the unsaved native form changed; nothing was sent. Review the page and press Send manually.",
    }))
}

/// One row of the unsaved native list built with curator-add.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListRowRequest {
    /// Exact curator ID of a row in the unsaved list.
    pub curator_id: String,
    /// Exact name shown in that row.
    pub expected_name: String,
}

/// New copies for one row of the unsaved native list.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CopiesRequest {
    /// Exact curator ID of a row in the unsaved list.
    pub curator_id: String,
    /// Exact name shown in that row.
    pub expected_name: String,
    /// New copies for this row, 1..5.
    pub copies: u32,
}

/// Change copies of one listed curator, or remove it (copies None), through the
/// native quantity select or RemoveCurator handler. Never sends or navigates:
/// leaving the search page would lose the unsaved list.
pub async fn edit_list(
    driver: &WebDriver,
    app: u32,
    curator_id: &str,
    expected_name: &str,
    copies: Option<u32>,
) -> Result<Value> {
    ensure!(
        crate::curator_profiles::valid_curator(curator_id)
            && !expected_name.is_empty()
            && copies.is_none_or(|n| (1..=5).contains(&n)),
        "Supply an exact curator ID/name from the unsaved list and 1..5 copies"
    );
    ensure!(
        !guard(app)?.exists(),
        "Inspect offers and private backups before curators-discard; an uncertain send must not be retried"
    );
    let p = recipe()?;
    let url = driver.current_url().await?;
    ensure!(
        url.origin().ascii_serialization() == p.origin
            && url.path() == p.search_path.replace("{app}", &app.to_string()),
        "Open the Curator Connect search page with a list built by curator-add first"
    );
    wait(driver, app, false).await?;
    let before = run(driver, app, "selection", Value::Null).await?;
    let rows = before["selected"]
        .as_array()
        .context("Missing selected list")?;
    let index = rows
        .iter()
        .position(|r| r["curator_id"] == curator_id)
        .context("This curator is not in the unsaved list")?;
    ensure!(
        rows[index]["expected_name"] == expected_name,
        "The listed name differs; read the current list first"
    );
    let mut expected = rows.clone();
    match copies {
        Some(n) => {
            run(
                driver,
                app,
                "quantity",
                json!({"curator_id":curator_id,"copies":n}),
            )
            .await?;
            expected[index]["copies"] = json!(n);
        }
        None => {
            run(driver, app, "remove", json!({"curator_id":curator_id})).await?;
            expected.remove(index);
        }
    }
    let after = run(driver, app, "selection", Value::Null).await?;
    ensure!(
        after["selected"] == json!(expected) && after["message"] == before["message"],
        "Native list after the change differs from the expected recipients; inspect the page"
    );
    crate::recording::checkpoint(
        driver,
        app,
        if copies.is_some() {
            "curators-copies"
        } else {
            "curators-remove"
        },
    )
    .await?;
    Ok(json!({
        "app_id": app,
        "changed": {"curator_id": curator_id, "expected_name": expected_name, "copies": copies, "removed": copies.is_none()},
        "selected": after["selected"],
        "message": after["message"],
        "sent": false,
        "note": "Only the unsaved native list changed; nothing was sent.",
    }))
}

/// One curator to put into the native send list with its "Add to List" control.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AddRequest {
    /// Exact native curator ID from curator-search or curator-screen.
    pub curator_id: String,
    /// Exact native name; rechecked against the search result.
    pub expected_name: String,
    /// Copies for this curator, 1..5. Omitted keeps the native default (1).
    pub copies: Option<u32>,
    /// Complete search that shows this curator when it is not on the current page.
    /// Omitted: search the exact name with no language/tag/OS restriction.
    pub search: Option<Query>,
}
async fn history_in_new_tab(driver: &WebDriver, app: u32) -> Result<Value> {
    // A separate tab reads offers without leaving the search page and its list.
    let original = driver.window().await?;
    let tab = driver.new_tab().await?;
    driver.switch_to_window(tab).await?;
    let result = inspect(driver, app).await;
    let closed = driver.close_window().await;
    driver.switch_to_window(original).await?;
    closed?;
    result
}
/// Clicks the native "Add to List" control for one curator. Nothing is sent:
/// only the unsaved list on the search page changes.
pub async fn add_to_list(driver: &WebDriver, app: u32, r: &AddRequest) -> Result<Value> {
    ensure!(
        crate::curator_profiles::valid_curator(&r.curator_id)
            && !r.expected_name.is_empty()
            && r.copies.is_none_or(|n| (1..=5).contains(&n)),
        "Supply an exact curator ID/name and 1..5 copies"
    );
    if let Some(q) = &r.search {
        q.validate()?;
    }
    ensure!(
        !guard(app)?.exists(),
        "Inspect offers and private backups before curators-discard; an uncertain send must not be retried"
    );
    let p = recipe()?;
    let search_path = p.search_path.replace("{app}", &app.to_string());
    let on_search =
        |u: &reqwest::Url| u.origin().ascii_serialization() == p.origin && u.path() == search_path;
    if !on_search(&driver.current_url().await?) {
        open(driver, app, "search").await?;
    }
    wait(driver, app, false).await?;
    let history = history_in_new_tab(driver, app).await?;
    ensure!(
        on_search(&driver.current_url().await?),
        "Returned to an unexpected page after reading offers"
    );
    ensure!(
        !history["offers"]
            .as_array()
            .context("Missing current offers")?
            .iter()
            .any(|o| o["curator_id"] == r.curator_id),
        "This curator already has an offer; changing or resending it is unsupported"
    );
    // An unreadable results page must not block searching for the curator.
    let mut state = match run(driver, app, "read", Value::Null).await {
        Ok(state) => state,
        Err(_) => run(driver, app, "selection", Value::Null).await?,
    };
    let before = state["selected"]
        .as_array()
        .context("Missing selected list")?
        .clone();
    ensure!(
        !before.iter().any(|s| s["curator_id"] == r.curator_id),
        "This curator is already in the list; use curator-copies to change its copies"
    );
    ensure!(
        history["offers_available"]
            .as_u64()
            .context("Missing offer limit")?
            > before.len() as u64,
        "Not enough available curator offers for another recipient"
    );
    let visible = |state: &Value| {
        state["curators"]
            .as_array()
            .and_then(|a| a.iter().find(|c| c["curator_id"] == r.curator_id).cloned())
    };
    if visible(&state).is_none() {
        let q = r.search.clone().unwrap_or_else(|| Query {
            term: r.expected_name.clone(),
            language: "all".into(),
            tags: vec![],
            os: vec![],
            vr_only: false,
            page: 1,
        });
        state = search_current(driver, app, Some(&q)).await?;
    }
    let found = visible(&state)
        .context("Curator not found on the current or specified search page; supply its exact search filters/page")?;
    ensure!(
        found["name"] == r.expected_name,
        "Curator name changed; review a fresh search result"
    );
    // The reviewed read already checked this control's native AddCurator arguments.
    crate::templates::unique(driver, &format!("#AddCuratorBtn_{}", r.curator_id))
        .await?
        .click()
        .await?;
    let mut after = run(driver, app, "read", Value::Null).await?;
    if let Some(copies) = r.copies.filter(|n| *n != 1) {
        run(
            driver,
            app,
            "quantity",
            json!({"curator_id":r.curator_id,"copies":copies}),
        )
        .await?;
        after = run(driver, app, "read", Value::Null).await?;
    }
    let mut expected = before.clone();
    expected.push(json!({"curator_id":r.curator_id,"expected_name":r.expected_name,"copies":r.copies.unwrap_or(1),"url":found["url"]}));
    ensure!(
        after["selected"] == json!(expected) && after["message"] == state["message"],
        "Native list after Add to List differs from the expected recipients; inspect the page"
    );
    crate::recording::checkpoint(driver, app, "curators-add").await?;
    Ok(json!({
        "app_id": app,
        "added": expected.last(),
        "selected": after["selected"],
        "message_empty": after["message"] == "",
        "offers_available": history["offers_available"],
        "sent": false,
        "note": "Only the unsaved native list changed; nothing was sent. Further searches keep this list. curator-copies and curator-remove edit rows; Send stays a separate action.",
    }))
}
pub async fn discard(driver: &WebDriver, app: u32) -> Result<Value> {
    let current = inspect(driver, app).await?;
    let path = guard(app)?;
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    Ok(
        json!({"guard_cleared":true,"current":current,"note":"Clears local uncertainty only. Sent licenses/offers are not undone. Inspect private backups before another send."}),
    )
}

async fn fixture(driver: &WebDriver, kind: &str) -> Result<()> {
    driver
        .execute(
            include_str!("curators_fixture.js"),
            vec![json!(recipe()?), json!(kind)],
        )
        .await?;
    Ok(())
}
pub async fn smoke(driver: &WebDriver) -> Result<()> {
    driver
        .goto("data:text/html,<title>Offline Curator Connect fixture</title>")
        .await?;
    driver
        .execute(
            "window.fixtureCuratorOffers=[];window.fixtureCuratorPosts=[];",
            vec![],
        )
        .await?;
    fixture(driver, "manage").await?;
    let before = run(driver, 42, "read", Value::Null).await?;
    ensure!(before["offers"] == json!([]), "Invalid empty offer history");
    ensure!(
        run(driver, 43, "read", Value::Null).await.is_err(),
        "Accepted wrong curator AppID"
    );
    fixture(driver, "search").await?;
    let q = Query {
        term: String::new(),
        language: "all".into(),
        tags: vec!["Action".into()],
        os: vec!["linux".into(), "windows".into()],
        vr_only: false,
        page: 1,
    };
    let found = search_current(driver, 42, Some(&q)).await?;
    ensure!(
        found["curators"].as_array().is_some_and(|a| a.len() == 2)
            && !found.to_string().contains("fixtureSensitive"),
        "Invalid/sensitive curator search result"
    );
    let mut empty = q.clone();
    empty.term = "No such example".into();
    ensure!(
        search_current(driver, 42, Some(&empty)).await?["curators"] == json!([]),
        "Native no-results marker rejected"
    );
    driver
        .execute("window.fixtureCuratorFailure=true", vec![])
        .await?;
    ensure!(
        search_current(driver, 42, Some(&q)).await.is_err(),
        "Failed GET returned stale results"
    );
    driver
        .execute("window.fixtureCuratorFailure=false", vec![])
        .await?;
    let found = search_current(driver, 42, Some(&q)).await?;
    let d: Definition = serde_json::from_value(
        json!({"recipients":[{"curator_id":"101","expected_name":"Example Reviewer","copies":2},{"curator_id":"102","expected_name":"Another Reviewer","copies":1}],"message":"Please consider this example game for review."}),
    )?;
    validate(&d)?;
    for r in &d.recipients {
        let c = found["curators"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["curator_id"] == r.curator_id)
            .unwrap();
        let mut input = json!(r);
        input["url"] = c["url"].clone();
        run(driver, 42, "add", input).await?;
    }
    run(driver, 42, "fill", json!(d)).await?;
    let filled = run(driver, 42, "verify", json!(d)).await?;
    ensure!(
        !filled.to_string().contains("fixtureSensitive"),
        "Filled result leaked a session binding"
    );
    ensure!(
        run(driver, 42, "query", json!(q)).await.is_err(),
        "Search overwrote pending recipients/message"
    );
    run(driver, 42, "arm", json!(d)).await?;
    crate::templates::unique(driver, &recipe()?.send_button)
        .await?
        .click()
        .await?;
    let posted = driver
        .execute("return window.fixtureCuratorPosts", vec![])
        .await?
        .json()
        .clone();
    ensure!(
        posted.as_array().is_some_and(|a| a.len() == 1)
            && posted[0]["curator_message"] == d.message
            && posted[0]["curator_quantity_101"] == "2"
            && !posted.to_string().contains("fixtureSensitive"),
        "Native send lost exact fields or leaked a session binding"
    );
    fixture(driver, "manage").await?;
    let after = run(driver, 42, "read", Value::Null).await?;
    verify(&before, &after, &d)?;
    ensure!(
        after["offers"][0]["status_text"].is_null() && after["offers"][0]["copies_accepted"] == 0,
        "Missing native status was invented"
    );
    for script in [
        "document.querySelector('#curatorsendform').action='https://example.invalid/'",
        "document.querySelector('[name=curator_message]').maxLength=9999",
        "document.querySelector('#displayform_term').type='password'",
        "document.querySelector('#displayform_language').options[0].text='Changed'",
        "document.querySelector('#curatorsendform').append(document.querySelector('[name=curator_message]').cloneNode())",
        "window.AddCurator=()=>{}",
        "document.querySelector('#search_results').innerHTML='Loading...'",
        "window.fixtureCuratorPath='/curators/search/43'",
    ] {
        fixture(driver, "search").await?;
        driver.execute(script, vec![]).await?;
        ensure!(
            run(driver, 42, "read", Value::Null).await.is_err(),
            "Curator schema drift accepted: {script}"
        );
    }
    fixture(driver, "search").await?;
    let mut r = json!(d.recipients[0]);
    r["url"] = json!("https://store.steampowered.com/curator/101-Example/");
    run(driver, 42, "add", r).await?;
    let one = Definition {
        recipients: vec![d.recipients[0].clone()],
        message: d.message.clone(),
    };
    run(driver, 42, "fill", json!(one)).await?;
    run(driver, 42, "arm", json!(one)).await?;
    driver.execute("document.querySelector('#curatorsendform').action='https://example.invalid/';document.querySelector('#curatorsendform').requestSubmit();",vec![]).await?;
    ensure!(
        driver
            .execute("return window.fixtureCuratorPosts.length", vec![])
            .await?
            .json()
            == &json!(1),
        "Submission guard allowed a changed destination"
    );
    // Add to List: the native control builds the row; a search keeps the list.
    fixture(driver, "search").await?;
    crate::templates::unique(driver, "#AddCuratorBtn_101")
        .await?
        .click()
        .await?;
    run(
        driver,
        42,
        "quantity",
        json!({"curator_id":"101","copies":3}),
    )
    .await?;
    let listed = run(driver, 42, "read", Value::Null).await?["selected"].clone();
    ensure!(
        listed.as_array().is_some_and(|a| a.len() == 1)
            && listed[0]["curator_id"] == "101"
            && listed[0]["copies"] == 3,
        "Native Add to List row or quantity was not built"
    );
    ensure!(
        run(driver, 42, "query", json!(q)).await.is_err(),
        "A plain search accepted an unsaved list"
    );
    let mut other = q.clone();
    other.term = "Another".into();
    let kept = search_current(driver, 42, Some(&other)).await?;
    ensure!(
        kept["selected"] == listed
            && kept["curators"]
                .as_array()
                .is_some_and(|a| a.len() == 1 && a[0]["curator_id"] == "102"),
        "Selection-preserving search lost the list or returned stale results"
    );
    // Curators that already have the game are counted but not shown.
    driver
        .execute("window.fixtureCuratorHidden=['101']", vec![])
        .await?;
    other.term = "Reviewer".into();
    let partial = search_current(driver, 42, Some(&other)).await?;
    ensure!(
        partial["pagination"]["total"] == 2
            && partial["pagination"]["hidden_existing_offers"] == 1
            && partial["curators"]
                .as_array()
                .is_some_and(|a| a.len() == 1 && a[0]["curator_id"] == "102"),
        "Native omission of curators with the game was not reported"
    );
    driver
        .execute(
            "document.querySelector('.fixture_note').remove();window.fixtureCuratorHidden=[]",
            vec![],
        )
        .await?;
    ensure!(
        run(driver, 42, "read", Value::Null).await.is_err(),
        "Missing result cards accepted without the native note"
    );
    // An unreadable results page can still be searched away from, keeping the list.
    driver
        .execute(
            "document.querySelector('#search_results a.curator_name').href='https://store.steampowered.com/developer/example'",
            vec![],
        )
        .await?;
    ensure!(
        run(driver, 42, "read", Value::Null).await.is_err(),
        "Unexpected curator link accepted"
    );
    other.term = "Another".into();
    let escaped = search_current(driver, 42, Some(&other)).await?;
    ensure!(
        escaped["selected"] == listed && escaped["curators"][0]["curator_id"] == "102",
        "Search could not leave an unreadable results page"
    );
    // Rows are removed only through their own reviewed delete control.
    crate::templates::unique(driver, "#AddCuratorBtn_102")
        .await?
        .click()
        .await?;
    driver
        .execute(
            "document.querySelector('#curator_offer_101 a.icon_delete').setAttribute('onclick','RemoveCurator(102); return false;')",
            vec![],
        )
        .await?;
    ensure!(
        run(driver, 42, "remove", json!({"curator_id":"101"}))
            .await
            .is_err(),
        "A changed delete control was accepted"
    );
    driver
        .execute(
            "document.querySelector('#curator_offer_101 a.icon_delete').setAttribute('onclick','RemoveCurator(101); return false;')",
            vec![],
        )
        .await?;
    ensure!(
        run(driver, 42, "remove", json!({"curator_id":"999"}))
            .await
            .is_err(),
        "Removal of an unlisted curator was accepted"
    );
    let removed = run(driver, 42, "remove", json!({"curator_id":"101"})).await?["selected"].clone();
    ensure!(
        removed.as_array().is_some_and(|a| a.len() == 1)
            && removed[0]["curator_id"] == "102"
            && removed[0]["copies"] == 1,
        "Native removal changed other rows"
    );
    driver.execute("window.onbeforeunload=null", vec![]).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn definition() -> Definition {
        serde_json::from_value(json!({"recipients":[{"curator_id":"101","expected_name":"Example Reviewer","copies":1}],"message":"Please consider the example game."})).unwrap()
    }
    #[test]
    fn sends_require_exact_recipients_limits_and_concrete_messages() {
        let d = definition();
        assert!(validate(&d).is_ok());
        for id in ["0", "01", "101/other", "4294967296", ""] {
            let mut bad = d.clone();
            bad.recipients[0].curator_id = id.into();
            assert!(validate(&bad).is_err());
        }
        let mut bad = d.clone();
        bad.recipients.push(bad.recipients[0].clone());
        assert!(validate(&bad).is_err());
        bad = d.clone();
        bad.recipients[0].copies = 6;
        assert!(validate(&bad).is_err());
        bad = d.clone();
        bad.message = " ".into();
        assert!(validate(&bad).is_err());
        bad = d.clone();
        bad.message = "\u{1f600}".repeat(901);
        assert!(validate(&bad).is_err());
        let mut raw = json!(d);
        raw["recipients"][0]["selector"] = json!("#anything");
        assert!(serde_json::from_value::<Definition>(raw).is_err());
    }
    #[test]
    fn verification_allows_acceptance_but_rejects_unrelated_offer_changes() {
        let d = definition();
        let old = json!({"curator_id":"99","name":"Existing Reviewer","url":"https://store.steampowered.com/curator/99-Example/","copies_offered":2,"copies_remaining":2,"date_offered_text":"1 Jan","status_text":null});
        let before = json!({"offers_sent":1,"offers_available":99,"offers":[old.clone()]});
        let mut accepted = old.clone();
        accepted["copies_remaining"] = json!(1);
        accepted["status_text"] = json!("Accepted");
        let new = json!({"curator_id":"101","name":"Example Reviewer","copies_offered":1,"copies_remaining":0});
        let after = json!({"offers_sent":2,"offers_available":98,"offers":[accepted,new]});
        assert!(verify(&before, &after, &d).is_ok());
        let mut bad = after.clone();
        bad["offers"][0]["copies_offered"] = json!(3);
        assert!(verify(&before, &bad, &d).is_err());
        bad = after.clone();
        bad["offers"][1]["name"] = json!("Other Reviewer");
        assert!(verify(&before, &bad, &d).is_err());
        bad = after;
        bad["offers_available"] = json!(97);
        assert!(verify(&before, &bad, &d).is_err());
        assert!(verify(&before, &before, &d).is_err());
    }
    #[test]
    fn curator_recipes_cannot_change_destinations_or_native_handlers() {
        let source = include_str!("../templates/store.toml");
        for changed in [
            source.replace(
                "send_path = \"/curators/send/{app}\"",
                "send_path = \"/apps/publish/{app}\"",
            ),
            source.replace("message_maxlength = 1800", "message_maxlength = 9999"),
            source.replace(
                "function AddCurator( clanId, clanName, clanUrl )",
                "function AddCurator( other )",
            ),
        ] {
            assert_ne!(changed, source);
            assert!(crate::templates::parse(&changed).is_err());
        }
    }
}

pub struct ScreenOptions<'a> {
    pub profile: Option<&'a str>,
    pub query: Option<&'a Query>,
    pub pages: u32,
    pub limit: usize,
    pub evidence: &'a [crate::curator_profiles::Evidence],
    pub include_excluded: bool,
    pub read_reviews: u32,
}
pub async fn screen(driver: &WebDriver, app: u32, options: ScreenOptions<'_>) -> Result<Value> {
    let (id, profile) = crate::curator_profiles::load(app, options.profile)?;
    let classes = crate::curator_profiles::load_classifications(app)?;
    ensure!(
        (1..=50).contains(&options.pages),
        "Screening is bounded to 1..50 pages per request"
    );
    crate::curator_profiles::evaluate(
        &profile,
        &[],
        options.evidence,
        options.limit,
        options.include_excluded,
        crate::curator_profiles::now()?,
    )?;
    let first = search(driver, app, options.query, false).await?;
    let base: Query = serde_json::from_value(first["filters"].clone())?;
    let total = first["pagination"]["total"]
        .as_u64()
        .context("Missing native search total")?;
    let mut snapshots = Vec::new();
    let mut current = first;
    for offset in 0..options.pages {
        if offset > 0 {
            let mut q = base.clone();
            q.page = base.page.checked_add(offset).context("Page overflow")?;
            current = search(driver, app, Some(&q), false).await?;
        }
        snapshots.push(crate::curator_profiles::Snapshot {
            observed_at: crate::curator_profiles::now()?,
            query: Some(serde_json::from_value(current["filters"].clone())?),
            candidates: serde_json::from_value(current["curators"].clone())?,
        });
        if current["pagination"]["last"]
            .as_u64()
            .context("Missing native page range")?
            >= total
        {
            break;
        }
    }
    // Optionally read public review lists for the best candidates of a first pass.
    let mut evidence = options.evidence.to_vec();
    let mut fetched = Vec::new();
    let mut fetch_errors = Vec::new();
    if options.read_reviews > 0 {
        let first = crate::curator_profiles::evaluate_with(
            &profile,
            &snapshots,
            &evidence,
            &classes,
            100,
            false,
            crate::curator_profiles::now()?,
        )?;
        let supplied: std::collections::BTreeSet<_> =
            evidence.iter().map(|e| e.curator_id.clone()).collect();
        let ids: Vec<String> = first["all_assessments"]
            .as_array()
            .context("Missing first-pass assessments")?
            .iter()
            .filter(|a| a["decision"] != "excluded")
            .filter_map(|a| a["curator_id"].as_str().map(str::to_owned))
            .filter(|id| !supplied.contains(id))
            .take(options.read_reviews as usize)
            .collect();
        for curator in ids {
            let now = crate::curator_profiles::now()?;
            match crate::curator_reviews::fetch(&curator, profile.cadence.window_days, now).await {
                Ok(f) => {
                    evidence.push(f.evidence());
                    fetched.push(f);
                }
                Err(e) => fetch_errors.push(json!({"curator_id":curator,"error":format!("{e:#}")})),
            }
        }
    }
    let mut result = crate::curator_profiles::evaluate_with(
        &profile,
        &snapshots,
        &evidence,
        &classes,
        options.limit,
        options.include_excluded,
        crate::curator_profiles::now()?,
    )?;
    result["coverage"] = json!({"pages_requested":options.pages,"pages_read":snapshots.len(),"first_page":base.page,"last_page":current["pagination"]["page"],"native_total":total,"exhausted":current["pagination"]["last"].as_u64().is_some_and(|n|n>=total),"public_reviews_requested":options.read_reviews,"public_reviews_read":fetched.len(),"scope":"Requested Curator Connect search pages plus, when requested, public recommendation lists of the top candidates; no social crawling"});
    if options.read_reviews > 0 {
        result["public_reviews"] = json!({
            "read": fetched.iter().map(|f| {
                let mut s = f.summary(0, 0);
                s.as_object_mut().map(|o| o.remove("reviews"));
                s
            }).collect::<Vec<_>>(),
            "errors": fetch_errors,
        });
    }
    let result =
        crate::curator_profiles::record_report(app, &id, &profile, &snapshots, &evidence, result)?;
    if !fetched.is_empty() {
        let report =
            std::path::PathBuf::from(result["report"].as_str().context("Missing report path")?);
        crate::curator_reviews::store(
            &report
                .parent()
                .context("Invalid report path")?
                .join("public-reviews"),
            &fetched,
        )?;
    }
    Ok(result)
}
