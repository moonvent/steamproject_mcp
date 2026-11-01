use anyhow::{Result, ensure};

pub fn validate(text: &str) -> Result<()> {
    ensure!(
        !text.chars().any(|c| matches!(
            c,
            '\u{2010}'
                ..='\u{2015}'
                    | '\u{2212}'
                    | '\u{2e3a}'
                    | '\u{2e3b}'
                    | '\u{fe58}'
                    | '\u{fe63}'
                    | '\u{ff0d}'
        )),
        "Use ASCII hyphen-minus (-) instead of Unicode dashes"
    );
    Ok(())
}

pub fn validate_value(value: &serde_json::Value) -> Result<()> {
    match value {
        serde_json::Value::String(s) => validate(s)?,
        serde_json::Value::Array(a) => {
            for v in a {
                validate_value(v)?;
            }
        }
        serde_json::Value::Object(o) => {
            for v in o.values() {
                validate_value(v)?;
            }
        }
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn rejects_unicode_dashes_but_preserves_localized_letters() {
        assert!(super::validate("Co-op - multiplayer").is_ok());
        assert!(super::validate("\u{2014}").is_err());
        assert!(super::validate_value(&serde_json::json!({"text":["\u{2013}"]})).is_err());
    }
}
