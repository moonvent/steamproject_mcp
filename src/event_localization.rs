use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[derive(clap::Args)]
pub struct EventTranslate {
    /// Event ID from the saved editor. Native CSV files contain no identity.
    #[arg(long)]
    event_id: String,
    #[command(flatten)]
    options: crate::localization::Translate,
}
fn valid_id(id: &str) -> Result<()> {
    ensure!(
        !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()),
        "Event ID must be decimal digits"
    );
    Ok(())
}
pub fn csv_document(bytes: &[u8], app: u32, event: &str) -> Result<Value> {
    valid_id(event)?;
    let mut reader = csv::ReaderBuilder::new().from_reader(bytes);
    ensure!(
        reader
            .headers()?
            .iter()
            .eq(["language", "body", "subtitle", "summary", "title"]),
        "Expected native Language per row event CSV"
    );
    let catalog = crate::events::recipe()?.languages;
    let mut languages = serde_json::Map::new();
    let mut rows = Vec::new();
    for row in reader.records() {
        let row = row?;
        let code = &row[0];
        if !code.is_empty() {
            ensure!(
                catalog.values().any(|v| v == code),
                "Unknown native event language"
            );
            ensure!(
                code.bytes().all(|b| b.is_ascii_lowercase()) && !languages.contains_key(code),
                "Invalid or duplicate event language"
            );
            languages.insert(code.into(),json!({"event_body":row[1],"event_subtitle":row[2],"event_summary":row[3],"event_title":row[4]}));
        } else {
            ensure!(
                row.iter().skip(1).all(str::is_empty),
                "Unknown language has content"
            );
        }
        rows.push(row.iter().map(str::to_owned).collect::<Vec<_>>());
    }
    ensure!(languages.contains_key("english"), "Missing English row");
    Ok(
        json!({"format":"steam_event_localization_v1","app_id":app,"event_id":event,"itemid":event,"languages":languages,"csv_rows":rows}),
    )
}
pub fn csv_bytes(document: &Value) -> Result<Vec<u8>> {
    let mut w = csv::Writer::from_writer(Vec::new());
    w.write_record(["language", "body", "subtitle", "summary", "title"])?;
    for row in document["csv_rows"]
        .as_array()
        .context("Missing original CSV row order")?
    {
        let code = row[0].as_str().context("Missing CSV language")?;
        if code.is_empty() {
            w.write_record([""; 5])?;
            continue;
        }
        let v = &document["languages"][code];
        w.write_record([
            code,
            v["event_body"].as_str().context("Missing event body")?,
            v["event_subtitle"].as_str().context("Missing subtitle")?,
            v["event_summary"].as_str().context("Missing summary")?,
            v["event_title"].as_str().context("Missing title")?,
        ])?;
    }
    Ok(w.into_inner()?)
}
pub async fn translate(app: u32, mut args: EventTranslate) -> Result<Value> {
    valid_id(&args.event_id)?;
    let bytes = std::fs::read(&args.options.file)?;
    let doc = if args
        .options
        .file
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("csv"))
    {
        csv_document(&bytes, app, &args.event_id)?
    } else {
        let doc = crate::localization::document(&args.options.file)?;
        ensure!(
            doc["format"] == "steam_event_localization_v1"
                && doc["app_id"] == app
                && doc["event_id"] == args.event_id,
            "Event localization identity mismatch"
        );
        doc
    };
    let dir = crate::paths::config(app)?
        .parent()
        .unwrap()
        .join("events")
        .join(&args.event_id)
        .join(format!(
            "translation-input-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
        ));
    crate::paths::private_dir(&dir)?;
    std::fs::write(dir.join("original-export"), bytes)?;
    let file = dir.join("event.json");
    std::fs::write(&file, serde_json::to_vec_pretty(&doc)?)?;
    args.options.file = file;
    let mut result = crate::localization::translate(app, args.options).await?;
    if let Some(file) = result["file"].as_str() {
        let file = file.to_owned();
        let d = crate::localization::document(std::path::Path::new(&file))?;
        if d["csv_rows"].is_array() {
            std::fs::write(
                std::path::Path::new(&file).with_extension("csv"),
                csv_bytes(&d)?,
            )?;
            result["csv_file"] = json!(std::path::Path::new(&file).with_extension("csv"));
        }
    }
    Ok(result)
}
pub fn document(current: &Value) -> Value {
    let mut languages = serde_json::Map::new();
    for code in current["available_languages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        languages.insert(code.to_owned(), current["languages"][code].clone());
    }
    json!({"format":"steam_event_localization_v1","app_id":current["app_id"],"event_id":current["event_id"],"itemid":current["event_id"],"languages":languages})
}
pub fn definition(
    app: u32,
    current: &Value,
    job: &std::path::Path,
) -> Result<crate::events::Definition> {
    let base = crate::paths::config(app)?
        .parent()
        .unwrap()
        .join("localization")
        .canonicalize()?;
    ensure!(
        job.canonicalize()?.starts_with(base),
        "Job must be in private app localization storage"
    );
    let info: crate::localization::Job =
        serde_json::from_slice(&std::fs::read(job.join("job.json"))?)?;
    ensure!(
        info.app_id == app && !info.completed.is_empty(),
        "Wrong app or empty translation job"
    );
    let source = crate::localization::document(&job.join("source.json"))?;
    let translated = crate::localization::document(&job.join("translated.json"))?;
    validate_documents(app, current, &info, &source, &translated)
}
fn validate_documents(
    app: u32,
    current: &Value,
    info: &crate::localization::Job,
    source: &Value,
    translated: &Value,
) -> Result<crate::events::Definition> {
    ensure!(
        info.app_id == app && !info.completed.is_empty() && !info.targets.contains(&info.source),
        "Invalid event translation job identity or source target"
    );
    ensure!(
        info.targets.iter().collect::<BTreeSet<_>>().len() == info.targets.len()
            && info.completed.iter().collect::<BTreeSet<_>>().len() == info.completed.len(),
        "Duplicate translation targets"
    );
    ensure!(
        info.completed
            .iter()
            .all(|code| info.targets.contains(code))
            && info.targets.iter().all(|code| info.completed.contains(code)
                || (!info.overwrite
                    && source["languages"][code].as_object().is_some_and(|o| o
                        .values()
                        .any(|v| v.as_str().is_some_and(|s| !s.trim().is_empty()))))),
        "Translation job is incomplete or has unexpected targets"
    );
    ensure!(
        source["format"] == "steam_event_localization_v1"
            && source["app_id"] == app
            && source["event_id"] == current["event_id"]
            && source["itemid"] == current["event_id"],
        "Wrong event translation job"
    );
    let fresh = document(current);
    let original = source["languages"]
        .as_object()
        .context("Missing source languages")?;
    ensure!(
        fresh["languages"]
            .as_object()
            .context("Missing fresh languages")?
            .keys()
            .all(|code| original.contains_key(code)),
        "Event language catalog changed since export"
    );
    // Native CSV may include languages not editable in this editor. Never guess support.
    ensure!(
        original
            .iter()
            .all(|(code, text)| current["languages"][code] == *text),
        "Event source is stale or unsupported language present"
    );
    let mut meta_a = (*source).clone();
    let mut meta_b = (*translated).clone();
    meta_a.as_object_mut().unwrap().remove("languages");
    meta_b.as_object_mut().unwrap().remove("languages");
    ensure!(meta_a == meta_b, "Translated event metadata changed");
    let targets: BTreeSet<_> = info.completed.iter().collect();
    let a = original.keys().collect::<BTreeSet<_>>();
    let b = translated["languages"]
        .as_object()
        .context("Missing translated languages")?
        .keys()
        .collect::<BTreeSet<_>>();
    ensure!(a == b, "Translated language catalog changed");
    let mut languages = std::collections::BTreeMap::new();
    for (code, text) in translated["languages"].as_object().unwrap() {
        if targets.contains(code) {
            ensure!(
                fresh["languages"].get(code).is_some(),
                "Language not editable in this event: {code}"
            );
            crate::localization::validate_translation(&source["languages"][&info.source], text)?;
            languages.insert(code.clone(), serde_json::from_value(text.clone())?);
        } else {
            ensure!(
                original[code] == *text,
                "Unrequested event language changed: {code}"
            );
        }
    }
    Ok(crate::events::Definition {
        languages,
        visibility: None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn csv_preserves_quoted_multiline_bbcode_and_blank_language() {
        let raw=b"language,body,subtitle,summary,title\r\nenglish,\"[p]Hello,\nworld[/p]\",,Summary,Title\r\nfrench,,,,\r\n,,,,\r\n";
        let d = csv_document(raw, 42, "123").unwrap();
        assert_eq!(
            d["languages"]["english"]["event_body"],
            "[p]Hello,\nworld[/p]"
        );
        assert_eq!(csv_document(&csv_bytes(&d).unwrap(), 42, "123").unwrap(), d);
        assert!(csv_document(b"language,title\nenglish,Title", 42, "123").is_err());
        assert!(csv_document(b"language,body,subtitle,summary,title\nenglish,Body,,,Title\nenglish,Other,,,Title",42,"123").is_err());
    }
    #[test]
    fn import_rejects_stale_source_and_unrequested_changes() {
        let text = json!({"event_title":"Title","event_subtitle":"","event_summary":"Summary","event_body":"[p]Body[/p]"});
        let blank =
            json!({"event_title":"","event_subtitle":"","event_summary":"","event_body":""});
        let current = json!({"app_id":42,"event_id":"123","available_languages":["english","french"],"languages":{"english":text,"french":blank}});
        let source = document(&current);
        let mut translated = source.clone();
        translated["languages"]["french"] = text.clone();
        let info = crate::localization::Job {
            app_id: 42,
            source: "english".into(),
            provider: "codex".into(),
            model: None,
            reasoning_effort: None,
            targets: vec!["french".into()],
            completed: vec!["french".into()],
            overwrite: false,
        };
        assert!(validate_documents(42, &current, &info, &source, &translated).is_ok());
        let mut stale = current.clone();
        stale["languages"]["english"]["event_title"] = json!("Changed");
        assert!(validate_documents(42, &stale, &info, &source, &translated).is_err());
        let mut bad = translated.clone();
        bad["event_id"] = json!("456");
        assert!(validate_documents(42, &current, &info, &source, &bad).is_err());
        bad = translated.clone();
        bad["languages"]["english"]["event_title"] = json!("Unrequested");
        assert!(validate_documents(42, &current, &info, &source, &bad).is_err());
        bad = translated.clone();
        bad["languages"]["french"]["event_title"] = json!("x".repeat(81));
        assert!(validate_documents(42, &current, &info, &source, &bad).is_err());
        stale = current.clone();
        stale["available_languages"]
            .as_array_mut()
            .unwrap()
            .push(json!("german"));
        stale["languages"]["german"] = blank;
        assert!(validate_documents(42, &stale, &info, &source, &translated).is_err());
    }
}
