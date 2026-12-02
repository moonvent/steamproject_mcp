//! Public Steam curator recommendation lists, read without the partner session.
//!
//! The store's own curator page loads its "recent" list from the same public
//! endpoint. Results are attributed observations: dates are native calendar days,
//! texts are kept raw, and unknown markup is an error instead of a partial read.
use crate::curator_profiles::{Evidence, RecommendationCounts, Review, ReviewSample};
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

const PAGE_SIZE: u64 = 50;
const MAX_PAGES: u64 = 10;
const DAY: u64 = 86400;
const MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];
pub const SOURCE: &str = "Public Steam curator recommendation list (store.steampowered.com, sort=recent), read automatically; native calendar dates";

#[derive(Clone, Debug, Serialize)]
pub struct PublicReview {
    /// `app:<id>`, `package:<id>` or `bundle:<id>`.
    pub item: String,
    pub item_name: String,
    pub date_text: String,
    /// UTC midnight of the native calendar date.
    pub day_start: u64,
    /// Native class: recommended, not_recommended or informative.
    pub recommendation: String,
    /// Native disclosure classes, e.g. `free` for "received this product for free".
    pub disclosures: Vec<String>,
    pub text: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Fetch {
    pub curator_id: String,
    pub observed_at: u64,
    pub window_days: u32,
    pub window_start: u64,
    pub native_total: u64,
    pub lifetime: Option<RecommendationCounts>,
    /// Newest first; may extend past the window on the last page read.
    pub reviews: Vec<PublicReview>,
    /// True when the list reached past the window start or ended natively.
    pub complete: bool,
    pub pages_read: u64,
    #[serde(skip)]
    pub raw_pages: Vec<Value>,
}

fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = i64::from(m);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
fn year_of(timestamp: u64) -> i64 {
    // Inverse of days_from_civil, year only.
    let z = (timestamp / DAY) as i64 + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    yoe + era * 400 + i64::from(m <= 2)
}
fn days_in_month(y: i64, m: u32) -> u32 {
    match m {
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
/// Parses native English dates: "30 November" (current year) or "24 June, 2024".
pub fn parse_date(text: &str, now: u64) -> Result<u64> {
    let t = text.trim();
    let (day_month, year) = match t.split_once(", ") {
        Some((dm, y)) => (
            dm,
            Some(y.trim().parse::<i64>().context("Invalid review year")?),
        ),
        None => (t, None),
    };
    let (day, month) = day_month
        .split_once(' ')
        .with_context(|| format!("Unrecognized native review date: {t}"))?;
    let day: u32 = day
        .parse()
        .with_context(|| format!("Unrecognized native review date: {t}"))?;
    let month = MONTHS
        .iter()
        .position(|m| m.eq_ignore_ascii_case(month.trim()))
        .with_context(|| format!("Unrecognized native review month: {t}"))? as u32
        + 1;
    let resolve = |y: i64| -> Result<u64> {
        ensure!(
            (1..=days_in_month(y, month)).contains(&day) && (2003..=9999).contains(&y),
            "Invalid native review date: {t}"
        );
        Ok(days_from_civil(y, month, day) as u64 * DAY)
    };
    let tolerance = 2 * DAY;
    let timestamp = match year {
        Some(y) => resolve(y)?,
        None => {
            // Steam omits the current year; a date ahead of now belongs to last year.
            let y = year_of(now);
            let candidate = resolve(y)?;
            if candidate > now + tolerance {
                resolve(y - 1)?
            } else {
                candidate
            }
        }
    };
    ensure!(
        timestamp <= now + tolerance,
        "Native review date is in the future: {t}"
    );
    Ok(timestamp)
}

pub(crate) fn between<'a>(s: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let from = s.find(start)? + start.len();
    let len = s[from..].find(end)?;
    Some(&s[from..from + len])
}
pub(crate) fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(end) = rest[..rest.len().min(12)].find(';') else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let entity = &rest[1..end];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some(' '),
            _ => entity
                .strip_prefix("#x")
                .or_else(|| entity.strip_prefix("#X"))
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| entity.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match decoded {
            Some(c) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}
pub(crate) fn text_of(html: &str) -> String {
    let mut out = String::new();
    let mut depth = false;
    for c in html.chars() {
        match c {
            '<' => {
                depth = true;
                out.push(' ');
            }
            '>' if depth => depth = false,
            _ if !depth => out.push(c),
            _ => (),
        }
    }
    unescape(&out)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
fn number(v: &Value) -> Option<u64> {
    v.as_u64().or_else(|| v.as_str()?.trim().parse().ok())
}

pub fn parse_page(html: &str, now: u64) -> Result<Vec<PublicReview>> {
    const BLOCK: &str = r#"class="recommendation""#;
    let blocks: Vec<_> = html.split(BLOCK).skip(1).collect();
    ensure!(
        blocks.len() == html.matches(r#"class="recommendation_desc""#).count(),
        "Curator recommendation markup changed: block and text counts differ"
    );
    let mut reviews = Vec::new();
    for block in blocks {
        let item = [
            ("app", "data-ds-appid=\""),
            ("package", "data-ds-packageid=\""),
            ("bundle", "data-ds-bundleid=\""),
        ]
        .iter()
        .find_map(|(kind, attr)| {
            between(block, attr, "\"")
                .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
                .map(|id| format!("{kind}:{id}"))
        })
        .context("Curator recommendation without a native item ID")?;
        let item_name = between(block, "alt=\"", "\"")
            .map(unescape)
            .unwrap_or_default();
        let native = between(block, "<span class='color_", "'")
            .context("Curator recommendation without a native type")?;
        // The list markup says "informational"; list facets call it "informative".
        let recommendation = match native {
            "recommended" | "not_recommended" => native,
            "informational" | "informative" => "informative",
            _ => anyhow::bail!("Unknown native recommendation type: {native}"),
        };
        let date_text = between(block, r#"<span class="curator_review_date">"#, "</span>")
            .context("Curator recommendation without a native date")?
            .trim()
            .to_owned();
        let mut disclosures = Vec::new();
        let mut rest = block;
        while let Some(i) = rest.find("curator_received ") {
            rest = &rest[i + "curator_received ".len()..];
            let word: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            ensure!(!word.is_empty(), "Unknown native disclosure markup");
            disclosures.push(word);
        }
        let text = text_of(
            between(block, r#"<div class="recommendation_desc">"#, "</div>")
                .context("Curator recommendation without native text")?,
        );
        reviews.push(PublicReview {
            item,
            item_name,
            day_start: parse_date(&date_text, now)?,
            date_text,
            recommendation: recommendation.into(),
            disclosures,
            text,
        });
    }
    Ok(reviews)
}

fn facets(v: &Value) -> Option<RecommendationCounts> {
    let raw: Value = serde_json::from_str(v["rgFacets"].as_str()?).ok()?;
    let r = &raw["recommend"];
    Some(RecommendationCounts {
        recommended: number(&r["recommend"])?,
        not_recommended: number(&r["notrecommend"])?,
        informative: number(&r["informative"])?,
    })
}

pub async fn fetch(curator_id: &str, window_days: u32, now: u64) -> Result<Fetch> {
    ensure!(
        crate::curator_profiles::valid_curator(curator_id),
        "Invalid curator ID"
    );
    ensure!(
        (7..=365).contains(&window_days),
        "Review window must be 7..365 days"
    );
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(30))
        .user_agent("Mozilla/5.0 (X11; Linux x86_64)")
        .build()?;
    let window_start = now - u64::from(window_days) * DAY;
    let mut fetch = Fetch {
        curator_id: curator_id.into(),
        observed_at: now,
        window_days,
        window_start,
        native_total: 0,
        lifetime: None,
        reviews: Vec::new(),
        complete: false,
        pages_read: 0,
        raw_pages: Vec::new(),
    };
    for page in 0..MAX_PAGES {
        if page > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(700)).await;
        }
        let start = page * PAGE_SIZE;
        let url = reqwest::Url::parse_with_params(
            &format!(
                "https://store.steampowered.com/curator/{curator_id}/ajaxgetfilteredrecommendations/"
            ),
            &[
                ("query", ""),
                ("start", &start.to_string()),
                ("count", &PAGE_SIZE.to_string()),
                ("tagids", ""),
                ("sort", "recent"),
                ("types", "0"),
                ("l", "english"),
            ],
        )?;
        let response = client
            .get(url)
            .header(reqwest::header::COOKIE, "Steam_Language=english")
            .send()
            .await?;
        ensure!(
            response.status() == reqwest::StatusCode::OK,
            "Curator recommendation list returned HTTP {}",
            response.status()
        );
        let body = response.text().await?;
        ensure!(
            body.len() <= 8_000_000,
            "Curator recommendation page too large"
        );
        let v: Value =
            serde_json::from_str(&body).context("Curator recommendation list is not JSON")?;
        ensure!(
            number(&v["success"]) == Some(1),
            "Curator recommendation list reported failure"
        );
        let total = number(&v["total_count"]).context("Missing native recommendation total")?;
        if page == 0 {
            fetch.native_total = total;
            fetch.lifetime = facets(&v);
        }
        let html = v["results_html"]
            .as_str()
            .context("Missing native recommendation markup")?;
        let reviews = parse_page(html, now)?;
        fetch.raw_pages.push(v);
        fetch.pages_read += 1;
        let n = reviews.len() as u64;
        let oldest = reviews.iter().map(|r| r.day_start).min();
        fetch.reviews.extend(reviews);
        if oldest.is_some_and(|t| t < window_start) || n < PAGE_SIZE || start + n >= total {
            fetch.complete = true;
            break;
        }
    }
    Ok(fetch)
}

impl Fetch {
    fn in_window(&self) -> impl Iterator<Item = &PublicReview> {
        self.reviews
            .iter()
            .filter(|r| r.day_start >= self.window_start)
    }
    /// Evidence for profile evaluation. Original texts are kept unchanged.
    pub fn evidence(&self) -> Evidence {
        let mut seen = BTreeSet::new();
        let reviews = self
            .in_window()
            .filter(|r| seen.insert(r.item.clone()))
            .map(|r| Review {
                id: r.item.clone(),
                // Time zones can put a native date slightly after the read time.
                published_at: r.day_start.min(self.observed_at - 1),
                text: if r.text.is_empty() {
                    "[native review text is empty]".into()
                } else {
                    r.text.clone()
                },
            })
            .collect();
        Evidence {
            curator_id: self.curator_id.clone(),
            observed_at: self.observed_at,
            source: SOURCE.into(),
            languages: None,
            review_sample: Some(ReviewSample {
                start: self.window_start,
                end: self.observed_at,
                complete: self.complete,
                reviews,
            }),
            original_texts: None,
            primarily_key_giveaways: None,
            bulk_template_posts: None,
            small_indie_focus: None,
            socials: vec![],
            recommendation_counts: self.lifetime.clone(),
        }
    }
    /// Compact statistics; `texts` bounds how many review texts are included.
    pub fn summary(&self, texts: usize, text_chars: usize) -> Value {
        let window: Vec<_> = self.in_window().collect();
        let mut days: BTreeMap<u64, usize> = BTreeMap::new();
        for r in &window {
            *days.entry(r.day_start / DAY).or_default() += 1;
        }
        let weeks = (self.window_days / 7) as usize;
        let mut weekly = vec![0usize; weeks];
        let start = self.observed_at - weeks as u64 * 7 * DAY;
        for r in &window {
            if r.day_start >= start {
                weekly[((r.day_start.min(self.observed_at - 1) - start) / (7 * DAY)) as usize] += 1;
            }
        }
        let count = |kind: &str| window.iter().filter(|r| r.recommendation == kind).count();
        let free = window
            .iter()
            .filter(|r| r.disclosures.iter().any(|d| d == "free"))
            .count();
        json!({
            "curator_id": self.curator_id,
            "native_total": self.native_total,
            "lifetime": self.lifetime,
            "lifetime_negative_percent": self.lifetime.as_ref().and_then(RecommendationCounts::negative_percent),
            "window_days": self.window_days,
            "window_complete": self.complete,
            "reviews_in_window": window.len(),
            "latest_date_text": self.reviews.first().map(|r| &r.date_text),
            "maximum_reviews_one_day": days.values().max(),
            "days_with_reviews": days.len(),
            "weekly_counts_oldest_first": weekly,
            "window_types": {"recommended": count("recommended"), "not_recommended": count("not_recommended"), "informative": count("informative")},
            "received_free_in_window": free,
            "reviews": window.iter().take(texts).map(|r| json!({
                "date": r.date_text,
                "item": r.item,
                "name": r.item_name,
                "type": r.recommendation,
                "disclosures": r.disclosures,
                "text": r.text.chars().take(text_chars).collect::<String>(),
                "text_truncated": r.text.chars().count() > text_chars,
            })).collect::<Vec<_>>(),
            "dates_note": "Native calendar dates without time zone; per-day counts may shift by one day",
        })
    }
}

/// Private storage for one or more fetches: full parsed lists and raw pages.
pub fn store(dir: &std::path::Path, fetches: &[Fetch]) -> Result<()> {
    crate::paths::private_dir(dir)?;
    for f in fetches {
        crate::curator_profiles::atomic(
            &dir.join(format!("{}.json", f.curator_id)),
            &serde_json::to_vec_pretty(&json!({"fetch": f, "raw_pages": f.raw_pages}))?,
        )?;
    }
    Ok(())
}

/// `curator-reviews`: read one curator's public list and keep it privately.
pub async fn read(app: u32, curator_id: &str, window_days: Option<u32>) -> Result<Value> {
    let now = crate::curator_profiles::now()?;
    let f = fetch(curator_id, window_days.unwrap_or(28), now).await?;
    let dir = crate::curator_profiles::app_dir(app)?
        .join("curator-reviews")
        .join(crate::curator_profiles::stamp()?.to_string());
    store(&dir, std::slice::from_ref(&f))?;
    let mut summary = f.summary(30, 400);
    summary["private_copy"] = json!(dir);
    summary["sent"] = json!(false);
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;
    const NOW: u64 = 1_796_169_600; // 2026-12-02 00:00 UTC

    fn block(app: &str, kind: &str, date: &str, text: &str, free: bool) -> String {
        format!(
            r#"<div data-panel="{{}}" role="button" class="recommendation" ><div><a data-ds-appid="{app}" class="store_capsule"><div class="capsule"><img src="x.jpg" alt="Example &amp; Game"></div></a></div>
<a class="recommendation_link"><div class="recommendation_midcol"><div class="recommendation_disclosures">{}</div>
<div class="recommendation_stats"><div class="recommendation_type_ctn"><img src='up.png'> <span class='color_{kind}'>X</span> <span class="curator_review_date">{date}</span></div></div>
<div class="recommendation_desc">  {text}  </div></div></a></div>"#,
            if free {
                r#"<div class="ttip curator_received free" data-tooltip-text="Received for free"></div>"#
            } else {
                ""
            }
        )
    }

    #[test]
    fn dates_infer_the_current_or_previous_year() {
        assert_eq!(parse_date("1 December", NOW).unwrap(), NOW - DAY);
        assert_eq!(
            parse_date("24 June, 2024", NOW).unwrap(),
            days_from_civil(2024, 6, 24) as u64 * DAY
        );
        // 31 December is ahead of 2 December, so it belongs to the previous year.
        assert_eq!(
            parse_date("31 December", NOW).unwrap(),
            days_from_civil(2025, 12, 31) as u64 * DAY
        );
        assert_eq!(year_of(NOW), 2026);
        assert!(parse_date("31 February", NOW).is_err());
        assert!(parse_date("December 1", NOW).is_err());
        assert!(parse_date("yesterday", NOW).is_err());
    }

    #[test]
    fn page_extracts_raw_fields_and_rejects_drift() {
        let html = format!(
            "<div>{}{}{}</div>",
            block(
                "10",
                "recommended",
                "1 December",
                "Great <b>pushing</b> &quot;fun&quot;",
                true
            ),
            block("11", "not_recommended", "3 May, 2025", "Not for me", false),
            block("12", "informational", "2 May, 2025", "Notes", false)
        );
        let r = parse_page(&html, NOW).unwrap();
        assert_eq!(r.len(), 3);
        assert_eq!(r[2].recommendation, "informative");
        assert_eq!(r[0].item, "app:10");
        assert_eq!(r[0].item_name, "Example & Game");
        assert_eq!(r[0].text, "Great pushing \"fun\"");
        assert_eq!(r[0].disclosures, vec!["free"]);
        assert_eq!(r[1].recommendation, "not_recommended");
        assert!(parse_page("<div></div>", NOW).unwrap().is_empty());
        let drift = html.replace("color_not_recommended", "color_mixed");
        assert!(parse_page(&drift, NOW).is_err());
        let missing = html.replacen(r#"class="recommendation_desc""#, "class=\"other\"", 1);
        assert!(parse_page(&missing, NOW).is_err());
    }

    #[test]
    fn evidence_keeps_only_the_window_and_reports_volume() {
        let mut reviews = Vec::new();
        for (i, days_ago) in [0u64, 0, 0, 0, 0, 0, 3, 10, 40].iter().enumerate() {
            reviews.push(PublicReview {
                item: format!("app:{i}"),
                item_name: String::new(),
                date_text: String::new(),
                day_start: NOW - days_ago * DAY,
                recommendation: "recommended".into(),
                disclosures: vec![],
                text: format!("Text {i}"),
            });
        }
        let f = Fetch {
            curator_id: "101".into(),
            observed_at: NOW + 3600,
            window_days: 28,
            window_start: NOW + 3600 - 28 * DAY,
            native_total: 9,
            lifetime: Some(RecommendationCounts {
                recommended: 95,
                not_recommended: 5,
                informative: 0,
            }),
            reviews,
            complete: true,
            pages_read: 1,
            raw_pages: vec![],
        };
        let e = f.evidence();
        let sample = e.review_sample.as_ref().unwrap();
        assert_eq!(sample.reviews.len(), 8);
        assert_eq!(crate::curator_profiles::max_daily(sample), 6);
        let s = f.summary(2, 3);
        assert_eq!(s["maximum_reviews_one_day"], 6);
        assert_eq!(s["reviews_in_window"], 8);
        assert_eq!(s["lifetime_negative_percent"], 5.0);
        assert_eq!(s["reviews"].as_array().unwrap().len(), 2);
        assert_eq!(s["reviews"][0]["text"], "Tex");
    }
}
