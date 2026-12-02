//! Private, per-app selection profiles and evidence-aware curator screening.
use anyhow::{Context, Result, bail, ensure};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{BufRead, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(
    Clone, Copy, Debug, Deserialize, Serialize, JsonSchema, PartialEq, Eq, PartialOrd, Ord,
)]
#[serde(rename_all = "snake_case")]
pub enum Criterion {
    Recency,
    Audience,
    Cadence,
    Topics,
    Editorial,
    Language,
    Social,
}
impl Criterion {
    const ALL: [Self; 7] = [
        Self::Recency,
        Self::Audience,
        Self::Cadence,
        Self::Topics,
        Self::Editorial,
        Self::Language,
        Self::Social,
    ];
    fn key(self) -> &'static str {
        match self {
            Self::Recency => "recency",
            Self::Audience => "audience",
            Self::Cadence => "cadence",
            Self::Topics => "topics",
            Self::Editorial => "editorial",
            Self::Language => "language",
            Self::Social => "social",
        }
    }
}
#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UnknownPolicy {
    Review,
    Exclude,
}
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Recency {
    pub enabled: bool,
    pub ideal_days: u32,
    pub target_days: u32,
    pub exclude_after_days: u32,
}
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Audience {
    pub enabled: bool,
    pub minimum_followers: u64,
    pub preferred_followers: u64,
}
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Cadence {
    pub enabled: bool,
    pub minimum_per_week: f64,
    pub preferred_per_week: f64,
    pub window_days: u32,
}
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Topics {
    pub enabled: bool,
    pub preferred_tags: Vec<String>,
    pub minimum_matches: usize,
    pub prefer_small_indie_games: bool,
}
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Editorial {
    pub enabled: bool,
    pub require_original_texts: bool,
    pub exclude_key_giveaways: bool,
    pub exclude_bulk_templates: bool,
    pub repeated_posts_per_day: u32,
    /// Maximum reviews of any text published on one calendar day.
    #[serde(default = "default_daily_volume")]
    pub daily_volume: Rule,
    /// Minimum lifetime share of not-recommended reviews, in percent.
    #[serde(default = "default_negative_share")]
    pub negative_share: Rule,
}
/// How a measurable rule affects the decision: ignored, ranked lower or excluded.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RuleMode {
    Off,
    Penalize,
    Exclude,
}
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub mode: RuleMode,
    pub threshold: f64,
}
fn default_daily_volume() -> Rule {
    Rule {
        mode: RuleMode::Off,
        threshold: 5.0,
    }
}
fn default_negative_share() -> Rule {
    Rule {
        mode: RuleMode::Off,
        threshold: 5.0,
    }
}
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Language {
    pub enabled: bool,
    pub game_languages: Vec<String>,
    pub require_overlap: bool,
}
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Social {
    pub enabled: bool,
    pub preferred_platforms: Vec<String>,
    pub prefer_active: bool,
    pub active_within_days: u32,
}
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub version: u32,
    pub name: String,
    pub priority: Vec<Criterion>,
    pub unknown_policy: UnknownPolicy,
    pub evidence_max_age_days: u32,
    pub recency: Recency,
    pub audience: Audience,
    pub cadence: Cadence,
    pub topics: Topics,
    pub editorial: Editorial,
    pub language: Language,
    pub social: Social,
}
impl Profile {
    pub fn blank() -> Self {
        Self {
            version: 1,
            name: "New selection profile".into(),
            priority: Criterion::ALL.to_vec(),
            unknown_policy: UnknownPolicy::Review,
            evidence_max_age_days: 14,
            recency: Recency {
                enabled: false,
                ideal_days: 7,
                target_days: 14,
                exclude_after_days: 30,
            },
            audience: Audience {
                enabled: false,
                minimum_followers: 0,
                preferred_followers: 0,
            },
            cadence: Cadence {
                enabled: false,
                minimum_per_week: 0.0,
                preferred_per_week: 0.0,
                window_days: 28,
            },
            topics: Topics {
                enabled: false,
                preferred_tags: vec![],
                minimum_matches: 0,
                prefer_small_indie_games: false,
            },
            editorial: Editorial {
                enabled: false,
                require_original_texts: false,
                exclude_key_giveaways: false,
                exclude_bulk_templates: false,
                repeated_posts_per_day: 20,
                daily_volume: default_daily_volume(),
                negative_share: default_negative_share(),
            },
            language: Language {
                enabled: false,
                game_languages: vec![],
                require_overlap: false,
            },
            social: Social {
                enabled: false,
                preferred_platforms: vec![],
                prefer_active: true,
                active_within_days: 30,
            },
        }
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.version == 1 && !self.name.trim().is_empty() && self.name.len() <= 200,
            "Invalid profile version or name"
        );
        crate::typography::validate(&self.name)?;
        ensure!(
            self.priority.len() == 7
                && self.priority.iter().copied().collect::<BTreeSet<_>>()
                    == Criterion::ALL.into_iter().collect(),
            "Priority must list all seven criteria exactly once"
        );
        ensure!(
            self.evidence_max_age_days > 0 && self.evidence_max_age_days <= 365,
            "Evidence freshness must be 1..365 days"
        );
        ensure!(
            self.recency.ideal_days <= self.recency.target_days
                && self.recency.target_days <= self.recency.exclude_after_days
                && self.recency.exclude_after_days <= 3650,
            "Recency thresholds must be ordered and at most 3650 days"
        );
        ensure!(
            self.audience.minimum_followers <= self.audience.preferred_followers,
            "Preferred followers must be at least the minimum"
        );
        ensure!(
            self.cadence.minimum_per_week.is_finite()
                && self.cadence.minimum_per_week >= 0.0
                && self.cadence.preferred_per_week.is_finite()
                && self.cadence.preferred_per_week >= self.cadence.minimum_per_week
                && (7..=365).contains(&self.cadence.window_days),
            "Invalid publication rate or sampling window"
        );
        ensure!(
            self.topics.preferred_tags.len() <= 100
                && self.topics.minimum_matches <= self.topics.preferred_tags.len(),
            "Invalid topic match threshold"
        );
        distinct(&self.topics.preferred_tags)?;
        distinct(&self.language.game_languages)?;
        distinct(&self.social.preferred_platforms)?;
        if self.topics.enabled {
            ensure!(
                !self.topics.preferred_tags.is_empty(),
                "Enabled topics need preferred tags"
            );
        }
        if self.language.enabled && self.language.require_overlap {
            ensure!(
                !self.language.game_languages.is_empty(),
                "Confirm in-game languages before requiring overlap"
            );
        }
        ensure!(
            self.language
                .game_languages
                .iter()
                .all(|s| s.bytes().all(|c| c.is_ascii_lowercase() || c == b'_')),
            "Use native Steam language codes"
        );
        ensure!(
            self.social.active_within_days > 0 && self.social.active_within_days <= 365,
            "Social activity window must be 1..365 days"
        );
        ensure!(
            self.editorial.repeated_posts_per_day >= 2,
            "Repeated daily posts threshold must be at least two"
        );
        ensure!(
            self.editorial.daily_volume.threshold.is_finite()
                && (1.0..=1000.0).contains(&self.editorial.daily_volume.threshold),
            "Daily review volume threshold must be 1..1000"
        );
        ensure!(
            self.editorial.negative_share.threshold.is_finite()
                && (0.0..=100.0).contains(&self.editorial.negative_share.threshold),
            "Negative review share threshold must be 0..100 percent"
        );
        Ok(())
    }
}
fn distinct(values: &[String]) -> Result<()> {
    let keys: BTreeSet<_> = values.iter().map(|s| s.to_lowercase()).collect();
    ensure!(
        values
            .iter()
            .all(|s| !s.trim().is_empty() && s.len() <= 200)
            && keys.len() == values.len(),
        "Values must be nonempty, distinct strings of at most 200 bytes"
    );
    Ok(())
}
fn id_valid(id: &str) -> Result<()> {
    ensure!(
        !id.is_empty()
            && id.len() <= 64
            && id
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_' || c == b'-'),
        "Profile ID must contain 1..64 lowercase ASCII letters, digits, underscores or hyphens"
    );
    Ok(())
}
pub(crate) fn app_dir(app: u32) -> Result<PathBuf> {
    Ok(crate::paths::config(app)?
        .parent()
        .context("Invalid app path")?
        .to_owned())
}
fn directory(app: u32) -> Result<PathBuf> {
    let p = app_dir(app)?.join("curator-profiles");
    crate::paths::private_dir(&p)?;
    Ok(p)
}
fn active_path(app: u32) -> Result<PathBuf> {
    Ok(app_dir(app)?.join("active-curator-profile"))
}
pub fn selected_id(app: u32, id: Option<&str>) -> Result<String> {
    let id=match id {Some(id)=>id.to_owned(),None=>std::fs::read_to_string(active_path(app)?).context("No active curator profile; create one with curator-profile wizard or curator-profile-save")?.trim().to_owned()};
    id_valid(&id)?;
    Ok(id)
}
pub fn load(app: u32, id: Option<&str>) -> Result<(String, Profile)> {
    let id = selected_id(app, id)?;
    let p: Profile =
        serde_json::from_slice(&std::fs::read(directory(app)?.join(format!("{id}.json")))?)?;
    p.validate()?;
    Ok((id, p))
}
pub(crate) fn stamp() -> Result<u128> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos())
}
pub fn now() -> Result<u64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}
pub(crate) fn atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension(format!("{}.tmp", stamp()?));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let result = (|| -> Result<()> {
        let mut file = options.open(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(tmp);
    }
    result
}
pub fn save(app: u32, id: &str, p: &Profile) -> Result<Value> {
    id_valid(id)?;
    p.validate()?;
    let path = directory(app)?.join(format!("{id}.json"));
    let active = active_path(app)?;
    let backup = app_dir(app)?
        .join("curator-profile-backups")
        .join(stamp()?.to_string());
    crate::paths::private_dir(&backup)?;
    if path.exists() {
        std::fs::copy(&path, backup.join("profile.json"))?;
    }
    if active.exists() {
        std::fs::copy(&active, backup.join("active-profile"))?;
    }
    atomic(&path, &serde_json::to_vec_pretty(p)?)?;
    atomic(&active, id.as_bytes())?;
    Ok(
        json!({"saved":true,"remote_changes":false,"profile_id":id,"path":path,"backup":backup,"definition":p}),
    )
}
pub fn list(app: u32) -> Result<Value> {
    let mut ids = Vec::new();
    for entry in std::fs::read_dir(directory(app)?)? {
        let entry = entry?;
        if entry.file_type()?.is_file() && entry.path().extension().is_some_and(|e| e == "json") {
            let id = entry
                .path()
                .file_stem()
                .context("Invalid profile filename")?
                .to_string_lossy()
                .to_string();
            id_valid(&id)?;
            ids.push(id);
        }
    }
    ids.sort();
    let active = if active_path(app)?.exists() {
        Some(selected_id(app, None)?)
    } else {
        None
    };
    Ok(json!({"profiles":ids,"active":active}))
}
pub fn show(app: u32, id: Option<&str>) -> Result<Value> {
    let available = list(app)?;
    if id.is_none() && available["active"].is_null() {
        return Ok(
            json!({"exists":false,"available":available,"template":Profile::blank(),"questions":questions(&Profile::blank())}),
        );
    }
    let (id, p) = load(app, id)?;
    Ok(
        json!({"exists":true,"profile_id":id,"definition":p,"available":available,"questions":questions(&p)}),
    )
}
pub fn edit(app: u32, id: Option<&str>, section: &str, changes: Value) -> Result<Value> {
    let (id, p) = load(app, id)?;
    let updated = patched(&p, section, changes)?;
    save(app, &id, &updated)
}
fn patched(p: &Profile, section: &str, changes: Value) -> Result<Profile> {
    let changes = changes.as_object().context("changes must be an object")?;
    let mut value = json!(p);
    if section == "priority" {
        ensure!(
            changes.len() == 1 && changes.contains_key("order"),
            "Priority changes require only order"
        );
        value["priority"] = changes["order"].clone();
    } else if section == "general" {
        for (key, v) in changes {
            ensure!(
                ["name", "unknown_policy", "evidence_max_age_days"].contains(&key.as_str()),
                "Unknown general setting"
            );
            value[key] = v.clone();
        }
    } else {
        ensure!(
            Criterion::ALL.iter().any(|c| c.key() == section),
            "Unknown criterion section"
        );
        let target = value[section]
            .as_object_mut()
            .context("Invalid criterion")?;
        for (key, v) in changes {
            ensure!(target.contains_key(key), "Unknown criterion setting: {key}");
            target.insert(key.clone(), v.clone());
        }
    }
    let p: Profile = serde_json::from_value(value)?;
    p.validate()?;
    Ok(p)
}
pub fn questions(p: &Profile) -> Value {
    let value = json!(p);
    let mut result = Vec::new();
    let descriptions = [
        (
            "recency",
            "Review activity: ideal/target age and inactivity exclusion, in days.",
        ),
        (
            "audience",
            "Steam followers: hard minimum and preferred audience.",
        ),
        (
            "cadence",
            "Publication rate: minimum/preferred reviews per week and a complete sampling window.",
        ),
        (
            "topics",
            "Preferred native genre tags, minimum overlap and optional small-indie focus.",
        ),
        (
            "editorial",
            "Review originality, giveaway exclusion, repeated-template posting, maximum reviews per day and minimum negative share. Rules use mode off/penalize/exclude, e.g. {\"mode\":\"penalize\",\"threshold\":5}.",
        ),
        (
            "language",
            "Confirmed in-game Steam language codes, not store translation languages.",
        ),
        (
            "social",
            "Optional preferred social platforms; links alone do not prove activity.",
        ),
    ];
    result.push(json!({"section":"general","prompt":"Profile name, unknown-data policy (review/exclude), evidence freshness in days.","values":{"name":p.name,"unknown_policy":p.unknown_policy,"evidence_max_age_days":p.evidence_max_age_days}}));
    result.push(json!({"section":"priority","prompt":"Order all seven criterion keys by descending importance.","values":{"order":p.priority}}));
    for (section, prompt) in descriptions {
        result.push(json!({"section":section,"prompt":prompt,"values":value[section]}));
    }
    json!(result)
}

#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Candidate {
    pub curator_id: String,
    pub name: String,
    pub url: String,
    pub description: String,
    pub followers_text: String,
    pub reviews_and_updated_text: String,
    pub review_language_text: String,
    pub tags: Vec<String>,
}
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub observed_at: u64,
    pub query: Option<crate::curators::Query>,
    pub candidates: Vec<Candidate>,
}
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Review {
    pub id: String,
    pub published_at: u64,
    pub text: String,
}
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewSample {
    pub start: u64,
    pub end: u64,
    pub complete: bool,
    pub reviews: Vec<Review>,
}
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SocialEvidence {
    pub platform: String,
    pub url: String,
    pub last_activity_at: Option<u64>,
}
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub curator_id: String,
    pub observed_at: u64,
    pub source: String,
    pub languages: Option<Vec<String>>,
    pub review_sample: Option<ReviewSample>,
    pub original_texts: Option<bool>,
    pub primarily_key_giveaways: Option<bool>,
    pub bulk_template_posts: Option<bool>,
    pub small_indie_focus: Option<bool>,
    #[serde(default)]
    pub socials: Vec<SocialEvidence>,
    /// Lifetime native recommendation totals from the curator's public list.
    #[serde(default)]
    pub recommendation_counts: Option<RecommendationCounts>,
}
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RecommendationCounts {
    pub recommended: u64,
    pub not_recommended: u64,
    pub informative: u64,
}
impl RecommendationCounts {
    /// Not-recommended share among recommended and not-recommended reviews.
    pub fn negative_percent(&self) -> Option<f64> {
        let total = self.recommended + self.not_recommended;
        (total > 0).then(|| self.not_recommended as f64 * 100.0 / total as f64)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Rating {
    Disabled,
    Unknown,
    Weak,
    Match,
    Ideal,
    Exclude,
}
impl Rating {
    fn rank(self) -> i32 {
        match self {
            Self::Disabled => 0,
            Self::Unknown => 0,
            Self::Weak => 1,
            Self::Match => 2,
            Self::Ideal => 3,
            Self::Exclude => -1,
        }
    }
}
#[derive(Serialize)]
struct Check {
    criterion: Criterion,
    rating: Rating,
    requires_review: bool,
    reason: String,
    details: Value,
}
fn check(
    criterion: Criterion,
    rating: Rating,
    requires_review: bool,
    reason: &str,
    details: Value,
) -> Check {
    Check {
        criterion,
        rating,
        requires_review,
        reason: reason.into(),
        details,
    }
}
fn disabled(c: Criterion) -> Check {
    check(
        c,
        Rating::Disabled,
        false,
        "Criterion disabled",
        Value::Null,
    )
}
fn unknown(c: Criterion, required: bool, why: &str) -> Check {
    check(c, Rating::Unknown, required, why, Value::Null)
}

// Native English counts are parsed strictly; other formats remain unavailable.
fn followers(s: &str) -> Option<u64> {
    let digits = s.trim().strip_suffix(" followers")?.trim();
    if digits.contains(',') {
        let groups: Vec<_> = digits.split(',').collect();
        if groups[0].is_empty()
            || groups[0].len() > 3
            || groups.iter().skip(1).any(|g| g.len() != 3)
        {
            return None;
        }
    }
    let value = digits.replace(',', "");
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}
#[derive(Clone, Copy, Debug, Serialize)]
struct Age {
    minimum_days: f64,
    maximum_days: f64,
}
fn age(text: &str) -> Option<Age> {
    let lower = text.to_ascii_lowercase();
    let s = lower
        .split_once("last updated:")?
        .1
        .trim()
        .strip_suffix(" ago")?;
    let words: Vec<_> = s.split_whitespace().filter(|w| *w != "and").collect();
    if words.is_empty() || !words.len().is_multiple_of(2) {
        return None;
    }
    let mut min = 0.0;
    let mut max = 0.0;
    let mut last_unit = None;
    for (index, pair) in words.as_chunks::<2>().0.iter().enumerate() {
        let n = pair[0].parse::<u32>().ok()?;
        let (lo, hi) = match pair[1].trim_end_matches('s') {
            "second" => (1.0 / 86400.0, 1.0 / 86400.0),
            "minute" => (1.0 / 1440.0, 1.0 / 1440.0),
            "hour" => (1.0 / 24.0, 1.0 / 24.0),
            "day" => (1.0, 1.0),
            "week" => (7.0, 7.0),
            "month" => (28.0, 31.0),
            "year" => (365.0, 366.0),
            _ => return None,
        };
        if last_unit.is_some_and(|unit: f64| lo >= unit) {
            return None;
        }
        last_unit = Some(lo);
        min += f64::from(n) * lo;
        max += f64::from(n) * hi;
        if index * 2 + 2 == words.len() {
            max += hi;
        }
    }
    Some(Age {
        minimum_days: min,
        maximum_days: max,
    })
}
pub(crate) fn valid_curator(id: &str) -> bool {
    id.parse::<u32>()
        .is_ok_and(|n| n > 0 && n.to_string() == id)
}
fn validate_evidence(e: &Evidence, now: u64) -> Result<()> {
    ensure!(
        valid_curator(&e.curator_id)
            && !e.source.trim().is_empty()
            && e.source.len() <= 2000
            && e.observed_at <= now,
        "Invalid curator evidence identity, source or timestamp"
    );
    if let Some(languages) = &e.languages {
        distinct(languages)?;
        ensure!(
            languages
                .iter()
                .all(|s| s.bytes().all(|c| c.is_ascii_lowercase() || c == b'_')),
            "Evidence languages must use native lowercase codes"
        );
    }
    if let Some(s) = &e.review_sample {
        ensure!(
            s.start < s.end && s.end <= e.observed_at && s.reviews.len() <= 10000,
            "Invalid review sampling window"
        );
        ensure!(
            s.reviews
                .iter()
                .map(|r| &r.id)
                .collect::<BTreeSet<_>>()
                .len()
                == s.reviews.len()
                && s.reviews.iter().all(|r| !r.id.is_empty()
                    && r.published_at >= s.start
                    && r.published_at < s.end
                    && !r.text.trim().is_empty()
                    && r.text.len() <= 50000),
            "Review is outside its sample window or has invalid text"
        );
    }
    for s in &e.socials {
        let url = reqwest::Url::parse(&s.url)?;
        ensure!(
            url.scheme() == "https"
                && url.host_str().is_some()
                && s.last_activity_at.is_none_or(|t| t <= e.observed_at)
                && !s.platform.trim().is_empty(),
            "Invalid social evidence"
        );
        let host = url.host_str().unwrap();
        match s.platform.to_ascii_lowercase().as_str() {
            "youtube" => ensure!(
                [
                    "youtube.com",
                    "www.youtube.com",
                    "m.youtube.com",
                    "youtu.be"
                ]
                .contains(&host),
                "YouTube evidence URL uses a different platform"
            ),
            "twitch" => ensure!(
                ["twitch.tv", "www.twitch.tv", "m.twitch.tv"].contains(&host),
                "Twitch evidence URL uses a different platform"
            ),
            _ => (),
        }
    }
    if let Some(c) = &e.recommendation_counts {
        ensure!(
            c.recommended + c.not_recommended + c.informative <= 10_000_000,
            "Implausible recommendation totals"
        );
    }
    Ok(())
}
fn repeated_daily(sample: &ReviewSample) -> usize {
    let mut groups = BTreeMap::new();
    for r in &sample.reviews {
        let normalized = r
            .text
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        *groups
            .entry((r.published_at / 86400, normalized))
            .or_insert(0usize) += 1;
    }
    groups.values().copied().max().unwrap_or(0)
}
/// Largest number of reviews of any text published on one UTC calendar day.
pub fn max_daily(sample: &ReviewSample) -> usize {
    let mut days = BTreeMap::new();
    for r in &sample.reviews {
        *days.entry(r.published_at / 86400).or_insert(0usize) += 1;
    }
    days.values().copied().max().unwrap_or(0)
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum RuleOutcome {
    Pass,
    Penalize,
    Exclude,
    Missing,
}
/// `violated` is None when the measurement is unavailable.
fn apply(rule: &Rule, violated: Option<bool>) -> RuleOutcome {
    match (rule.mode, violated) {
        (RuleMode::Off, _) | (_, Some(false)) => RuleOutcome::Pass,
        (_, None) => RuleOutcome::Missing,
        (RuleMode::Penalize, Some(true)) => RuleOutcome::Penalize,
        (RuleMode::Exclude, Some(true)) => RuleOutcome::Exclude,
    }
}
fn checks(
    p: &Profile,
    c: &Candidate,
    observed_at: u64,
    filter_languages: &BTreeSet<String>,
    e: Option<&Evidence>,
    now: u64,
) -> Vec<Check> {
    let fresh = now.saturating_sub(observed_at) <= u64::from(p.evidence_max_age_days) * 86400;
    let mut checks = Vec::new();
    let relative = age(&c.reviews_and_updated_text).map(|mut a| {
        let elapsed = now.saturating_sub(observed_at) as f64 / 86400.0;
        a.minimum_days += elapsed;
        a.maximum_days += elapsed;
        a
    });
    checks.push(if !p.recency.enabled {
        disabled(Criterion::Recency)
    } else if !fresh {
        unknown(
            Criterion::Recency,
            true,
            "Native activity snapshot is stale",
        )
    } else if let Some(a) = relative {
        let rating = if a.minimum_days > f64::from(p.recency.exclude_after_days) {
            Rating::Exclude
        } else if a.maximum_days <= f64::from(p.recency.ideal_days) {
            Rating::Ideal
        } else if a.maximum_days <= f64::from(p.recency.target_days) {
            Rating::Match
        } else if a.maximum_days > f64::from(p.recency.exclude_after_days) {
            Rating::Unknown
        } else {
            Rating::Weak
        };
        check(
            Criterion::Recency,
            rating,
            rating == Rating::Unknown,
            "Native last-updated activity is a bounded proxy; it does not independently verify the latest review timestamp",
            json!({"age":a,"raw":c.reviews_and_updated_text,"timestamp_basis":"native_last_updated","latest_review_timestamp_verified":false}),
        )
    } else {
        unknown(
            Criterion::Recency,
            true,
            "Native last-review age is unavailable or unrecognized",
        )
    });
    checks.push(if !p.audience.enabled {
        disabled(Criterion::Audience)
    } else if !fresh {
        unknown(Criterion::Audience, true, "Follower snapshot is stale")
    } else if let Some(n) = followers(&c.followers_text) {
        check(
            Criterion::Audience,
            if n < p.audience.minimum_followers {
                Rating::Exclude
            } else if n >= p.audience.preferred_followers {
                Rating::Ideal
            } else {
                Rating::Match
            },
            false,
            "Steam follower count",
            json!({"followers":n,"raw":c.followers_text}),
        )
    } else {
        unknown(
            Criterion::Audience,
            true,
            "Steam follower count could not be parsed without guessing",
        )
    });
    let sample = e.and_then(|e| e.review_sample.as_ref());
    checks.push(if !p.cadence.enabled{disabled(Criterion::Cadence)}else if let Some(s)=sample.filter(|s|s.complete && s.end-s.start>=u64::from(p.cadence.window_days)*86400 && now.saturating_sub(s.end)<=u64::from(p.evidence_max_age_days)*86400){
        let weeks=p.cadence.window_days/7;
        let start=s.end-u64::from(weeks)*7*86400;
        let mut counts=vec![0usize;weeks as usize];
        for review in s.reviews.iter().filter(|r|r.published_at>=start) {counts[((review.published_at-start)/(7*86400)) as usize]+=1;}
        let minimum=counts.iter().copied().min().unwrap_or(0) as f64;
        let average=counts.iter().sum::<usize>() as f64/f64::from(weeks);
        check(Criterion::Cadence,if minimum<p.cadence.minimum_per_week{Rating::Exclude}else if minimum>=p.cadence.preferred_per_week{Rating::Ideal}else{Rating::Match},false,"Every complete week must meet the threshold; a burst of reviews does not establish regular publication",json!({"minimum_per_week":minimum,"average_per_week":average,"weekly_counts_oldest_first":counts,"window_days":weeks*7,"source":"supplied_evidence"}))
    }else{unknown(Criterion::Cadence,true,"A complete, recent review sample is required; lifetime totals do not establish weekly regularity")});
    checks.push(if !p.topics.enabled{disabled(Criterion::Topics)}else if !fresh{unknown(Criterion::Topics,true,"Native topic snapshot is stale")}else{
        let matched:Vec<_>=p.topics.preferred_tags.iter().filter(|tag|c.tags.iter().any(|t|t.eq_ignore_ascii_case(tag))).collect();
        let indie=e.and_then(|e|e.small_indie_focus);
        check(Criterion::Topics,if matched.len()<p.topics.minimum_matches{Rating::Exclude}else if !p.topics.prefer_small_indie_games||indie==Some(true){Rating::Ideal}else{Rating::Match},false,"Exact native tag overlap; small-indie specialization is a separate supplied observation",json!({"matched_tags":matched,"small_indie_focus":indie,"small_indie_focus_supplied":indie.is_some()}))
    });
    checks.push(if !p.editorial.enabled{disabled(Criterion::Editorial)}else{
        let original=e.and_then(|e|e.original_texts);let giveaway=e.and_then(|e|e.primarily_key_giveaways);let templates=e.and_then(|e|e.bulk_template_posts);
        let repeated=sample.map(repeated_daily);
        let daily=sample.map(max_daily);
        let counts=e.and_then(|e|e.recommendation_counts.as_ref());
        let negative=counts.and_then(RecommendationCounts::negative_percent);
        // A partial sample can still prove a burst, but not its absence.
        let daily_violated=match (daily,sample) {(Some(n),_) if n as f64>p.editorial.daily_volume.threshold=>Some(true),(Some(_),Some(s)) if s.complete=>Some(false),_=>None};
        let rules=[apply(&p.editorial.daily_volume,daily_violated),apply(&p.editorial.negative_share,negative.map(|n|n<p.editorial.negative_share.threshold))];
        let exclude=(p.editorial.require_original_texts&&original==Some(false))||(p.editorial.exclude_key_giveaways&&giveaway==Some(true))||(p.editorial.exclude_bulk_templates&&(templates==Some(true)||repeated.is_some_and(|n|n>=p.editorial.repeated_posts_per_day as usize)))||rules.contains(&RuleOutcome::Exclude);
        let missing=(p.editorial.require_original_texts&&original.is_none())||(p.editorial.exclude_key_giveaways&&giveaway.is_none())||(p.editorial.exclude_bulk_templates&&templates.is_none())||rules.contains(&RuleOutcome::Missing);
        let penalized=rules.contains(&RuleOutcome::Penalize);
        check(Criterion::Editorial,if exclude{Rating::Exclude}else if missing{Rating::Unknown}else if penalized{Rating::Weak}else{Rating::Match},!exclude&&missing,"Originality and giveaway focus require supplied observations. Only exact repeated texts support the automatic repetition flag; daily volume and negative share use the review sample and lifetime native totals",json!({"original_texts":original,"primarily_key_giveaways":giveaway,"bulk_template_posts":templates,"maximum_identical_posts_one_day":repeated,"maximum_reviews_one_day":daily,"negative_percent":negative,"recommendation_counts":counts,"daily_volume_rule":p.editorial.daily_volume,"negative_share_rule":p.editorial.negative_share,"source":"supplied_evidence"}))
    });
    checks.push(if !p.language.enabled{disabled(Criterion::Language)}else{
        let mut known=if fresh{filter_languages.clone()}else{BTreeSet::new()};if let Some(langs)=e.and_then(|e|e.languages.as_ref()){known.extend(langs.iter().cloned());}
        let matched:Vec<_>=p.language.game_languages.iter().filter(|l|known.contains(*l)).collect();
        let rating=if !matched.is_empty(){Rating::Match}else if !p.language.require_overlap{Rating::Weak}else if e.and_then(|e|e.languages.as_ref()).is_some_and(|l|!l.is_empty()){Rating::Exclude}else{Rating::Unknown};
        check(Criterion::Language,rating,p.language.require_overlap&&rating==Rating::Unknown,"Language membership comes from a verified native filter or supplied evidence; numeric native display tokens are not decoded",json!({"matched_languages":matched,"known_languages":known,"raw_native_language":c.review_language_text}))
    });
    checks.push(if !p.social.enabled {
        disabled(Criterion::Social)
    } else {
        let socials = e.map(|e| e.socials.as_slice()).unwrap_or_default();
        let active: Vec<_> = socials
            .iter()
            .filter(|s| {
                p.social
                    .preferred_platforms
                    .iter()
                    .any(|platform| platform.eq_ignore_ascii_case(&s.platform))
                    && (!p.social.prefer_active
                        || s.last_activity_at.is_some_and(|t| {
                            now.saturating_sub(t) <= u64::from(p.social.active_within_days) * 86400
                        }))
            })
            .collect();
        check(
            Criterion::Social,
            if !active.is_empty() {
                Rating::Ideal
            } else if socials.is_empty() {
                // No channel observations (e.g. review-list evidence) is unknown, not absent.
                Rating::Unknown
            } else {
                Rating::Weak
            },
            false,
            "Optional social bonus; a channel link alone does not prove activity; no supplied channels is unknown",
            json!({"qualifying_channels":active,"source":"supplied_evidence"}),
        )
    });
    checks
}
#[derive(Serialize)]
struct Assessment {
    curator_id: String,
    name: String,
    url: String,
    /// Native description, shortened, for reading the curator's focus.
    description: String,
    decision: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    classification: Option<Classification>,
    priority_ranks: Vec<i32>,
    checks: Vec<Check>,
    evidence_source: Option<String>,
}
fn assess(
    p: &Profile,
    c: &Candidate,
    observed: u64,
    languages: &BTreeSet<String>,
    e: Option<&Evidence>,
    class: Option<&Classification>,
    now: u64,
) -> Assessment {
    let fresh = e.filter(|e| {
        now.saturating_sub(e.observed_at) <= u64::from(p.evidence_max_age_days) * 86400
    });
    let checks = checks(p, c, observed, languages, fresh, now);
    let excluded = checks.iter().any(|c| c.rating == Rating::Exclude);
    let unknown = checks.iter().any(|c| c.requires_review);
    let weak = checks.iter().any(|c| c.rating == Rating::Weak);
    let verdict = class.map(|c| c.verdict);
    let decision = if excluded
        || (unknown && p.unknown_policy == UnknownPolicy::Exclude)
        || verdict == Some(Verdict::Unsuitable)
    {
        "excluded"
    } else if verdict == Some(Verdict::Disputed) {
        "disputed"
    } else if unknown {
        "needs_review"
    } else if weak {
        "consider"
    } else {
        "recommended"
    };
    let priority_ranks = p
        .priority
        .iter()
        .map(|criterion| {
            checks
                .iter()
                .find(|c| c.criterion == *criterion)
                .unwrap()
                .rating
                .rank()
        })
        .collect();
    Assessment {
        curator_id: c.curator_id.clone(),
        name: c.name.clone(),
        url: c.url.clone(),
        description: c.description.chars().take(240).collect(),
        decision: decision.into(),
        classification: class.cloned(),
        priority_ranks,
        checks,
        evidence_source: fresh.map(|e| e.source.clone()),
    }
}
pub fn evaluate(
    p: &Profile,
    snapshots: &[Snapshot],
    evidence: &[Evidence],
    limit: usize,
    include_excluded: bool,
    now: u64,
) -> Result<Value> {
    evaluate_with(
        p,
        snapshots,
        evidence,
        &Classifications::new(),
        limit,
        include_excluded,
        now,
    )
}
/// Like `evaluate`, applying the app's private curator classifications.
pub fn evaluate_with(
    p: &Profile,
    snapshots: &[Snapshot],
    evidence: &[Evidence],
    classes: &Classifications,
    limit: usize,
    include_excluded: bool,
    now: u64,
) -> Result<Value> {
    p.validate()?;
    ensure!(
        p.recency.enabled
            || p.audience.enabled
            || p.cadence.enabled
            || p.topics.enabled
            || p.editorial.enabled
            || p.language.enabled
            || p.social.enabled,
        "Enable at least one selection criterion before screening"
    );
    ensure!(
        (1..=100).contains(&limit) && snapshots.len() <= 100,
        "Limit must be 1..100 and at most 100 snapshots may be evaluated"
    );
    let mut evidence_map = BTreeMap::new();
    for e in evidence {
        validate_evidence(e, now)?;
        ensure!(
            evidence_map.insert(e.curator_id.clone(), e).is_none(),
            "Duplicate evidence for one curator; merge it explicitly"
        );
    }
    let mut candidates: BTreeMap<String, (&Candidate, u64, BTreeSet<String>)> = BTreeMap::new();
    for s in snapshots {
        ensure!(
            s.observed_at <= now && s.candidates.len() <= 3000,
            "Invalid candidate snapshot timestamp or size"
        );
        let mut seen = BTreeSet::new();
        for c in &s.candidates {
            ensure!(
                valid_curator(&c.curator_id) && !c.name.is_empty() && seen.insert(&c.curator_id),
                "Invalid or duplicate native curator identity"
            );
            let u = reqwest::Url::parse(&c.url)?;
            ensure!(
                u.origin().ascii_serialization() == "https://store.steampowered.com"
                    && u.path().strip_prefix("/curator/").is_some_and(|tail| tail
                        .strip_prefix(&c.curator_id)
                        .is_some_and(|suffix| suffix.starts_with('/') || suffix.starts_with('-')))
                    && u.query().is_none()
                    && u.fragment().is_none(),
                "Curator URL does not match its identity"
            );
            let entry = candidates.entry(c.curator_id.clone()).or_insert((
                c,
                s.observed_at,
                BTreeSet::new(),
            ));
            ensure!(
                entry.0.name == c.name && entry.0.url == c.url,
                "Conflicting curator identities across snapshots"
            );
            if s.observed_at >= entry.1 {
                entry.0 = c;
                entry.1 = s.observed_at;
            }
            if now.saturating_sub(s.observed_at) <= u64::from(p.evidence_max_age_days) * 86400
                && let Some(q) = &s.query
                && q.language != "all"
            {
                entry.2.insert(q.language.clone());
            }
        }
    }
    let mut ranked: Vec<_> = candidates
        .values()
        .map(|(c, observed, languages)| {
            assess(
                p,
                c,
                *observed,
                languages,
                evidence_map.get(&c.curator_id).copied(),
                classes.get(&c.curator_id),
                now,
            )
        })
        .collect();
    let group = |a: &Assessment| match a.decision.as_str() {
        "excluded" => 2,
        "disputed" => 1,
        _ => 0,
    };
    ranked.sort_by(|a, b| {
        group(a)
            .cmp(&group(b))
            .then_with(|| b.priority_ranks.cmp(&a.priority_ranks))
            .then_with(|| a.curator_id.cmp(&b.curator_id))
    });
    let counts = ranked.iter().fold(BTreeMap::new(), |mut counts, c| {
        *counts.entry(c.decision.clone()).or_insert(0usize) += 1;
        counts
    });
    let skipped: Vec<_> = ranked
        .iter()
        .filter(|c| c.decision == "excluded")
        .map(|c| {
            let mut reasons: Vec<_> = c
                .checks
                .iter()
                .filter(|c| c.rating == Rating::Exclude || c.requires_review)
                .map(|c| json!({"criterion":c.criterion,"reason":c.reason}))
                .collect();
            if let Some(k) = c
                .classification
                .as_ref()
                .filter(|k| k.verdict == Verdict::Unsuitable)
            {
                reasons.insert(0, json!({"criterion":"classification","reason":k.reason}));
            }
            json!({"curator_id":c.curator_id,"name":c.name,"reasons":reasons})
        })
        .collect();
    let all_assessments = json!(&ranked);
    let excluded_count = skipped.len();
    let skipped: Vec<_> = skipped.into_iter().take(limit).collect();
    let results: Vec<_> = ranked
        .into_iter()
        .filter(|c| include_excluded || c.decision != "excluded")
        .take(limit)
        .collect();
    Ok(
        json!({"profile_name":p.name,"evaluated_at":now,"priority":p.priority,"ranking":"Lexicographic priority: an earlier criterion outranks every later criterion; disputed curators follow the others and exclusions always sort last","classifications_applied":classes.len(),"evaluated":candidates.len(),"counts":counts,"results":results,"excluded":skipped,"excluded_count":excluded_count,"excluded_details_truncated":excluded_count>limit,"all_assessments":all_assessments,"sent":false,"evidence_note":"Supplied snapshots and review/quality/social observations are attributed, not independently verified. Unknown required facts never count as a confirmed match."}),
    )
}
pub fn record_report(
    app: u32,
    id: &str,
    p: &Profile,
    snapshots: &[Snapshot],
    evidence: &[Evidence],
    mut result: Value,
) -> Result<Value> {
    let path = app_dir(app)?
        .join("curator-screenings")
        .join(stamp()?.to_string());
    crate::paths::private_dir(&path)?;
    for (name, value) in [
        ("profile.json", json!(p)),
        ("snapshots.json", json!(snapshots)),
        ("evidence.json", json!(evidence)),
    ] {
        atomic(&path.join(name), &serde_json::to_vec_pretty(&value)?)?;
    }
    result["profile_id"] = json!(id);
    result["report"] = json!(path.join("report.json"));
    atomic(
        &path.join("report.json"),
        &serde_json::to_vec_pretty(&result)?,
    )?;
    result
        .as_object_mut()
        .context("Invalid screening report")?
        .remove("all_assessments");
    Ok(result)
}
pub fn evaluate_saved(
    app: u32,
    id: Option<&str>,
    snapshots: &[Snapshot],
    evidence: &[Evidence],
    limit: usize,
    include_excluded: bool,
) -> Result<Value> {
    let (id, p) = load(app, id)?;
    let classes = load_classifications(app)?;
    let result = evaluate_with(
        &p,
        snapshots,
        evidence,
        &classes,
        limit,
        include_excluded,
        now()?,
    )?;
    record_report(app, &id, &p, snapshots, evidence, result)
}

/// A judgment about whether a curator fits this game, kept per app.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// Hidden from results (excluded), with the reason in exclusion details.
    Unsuitable,
    /// Shown separately after other results for a human decision.
    Disputed,
    /// Checked and accepted; ranking is unchanged.
    Suitable,
}
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Classification {
    /// Exact native curator ID.
    pub curator_id: String,
    /// Native curator name, for readability.
    pub name: String,
    pub verdict: Verdict,
    /// Why, e.g. "Not a review curator: list of discounted games".
    pub reason: String,
    /// Who judged it and from what, e.g. "Assistant reading of description and reviews".
    pub source: String,
    /// Set by the tool when saved (Unix seconds).
    #[serde(default)]
    pub classified_at: u64,
}
pub type Classifications = BTreeMap<String, Classification>;
fn classifications_path(app: u32) -> Result<PathBuf> {
    Ok(app_dir(app)?.join("curator-classifications.json"))
}
pub fn load_classifications(app: u32) -> Result<Classifications> {
    let path = classifications_path(app)?;
    if !path.exists() {
        return Ok(Classifications::new());
    }
    let v: Value = serde_json::from_slice(&std::fs::read(&path)?)?;
    ensure!(v["version"] == 1, "Unknown curator classification version");
    let entries: Classifications = serde_json::from_value(v["entries"].clone())?;
    for (id, c) in &entries {
        validate_classification(c)?;
        ensure!(
            *id == c.curator_id,
            "Classification key differs from its ID"
        );
    }
    Ok(entries)
}
fn validate_classification(c: &Classification) -> Result<()> {
    ensure!(
        valid_curator(&c.curator_id),
        "Classification needs an exact native curator ID"
    );
    for (label, text, max) in [
        ("name", &c.name, 200),
        ("reason", &c.reason, 500),
        ("source", &c.source, 200),
    ] {
        ensure!(
            !text.trim().is_empty() && text.chars().count() <= max,
            "Classification {label} must contain 1..{max} characters"
        );
    }
    crate::typography::validate(&c.reason)?;
    crate::typography::validate(&c.source)?;
    Ok(())
}
/// Adds/replaces and removes classifications; with neither, reads them.
pub fn classify(app: u32, set: &[Classification], remove: &[String]) -> Result<Value> {
    let mut all = load_classifications(app)?;
    let mut touched = BTreeSet::new();
    for c in set {
        validate_classification(c)?;
        ensure!(
            touched.insert(c.curator_id.clone()),
            "Repeated curator in one classification request"
        );
    }
    for id in remove {
        ensure!(
            touched.insert(id.clone()),
            "A curator is both set and removed, or removed twice"
        );
        ensure!(all.contains_key(id), "No classification to remove for {id}");
    }
    let changed = !set.is_empty() || !remove.is_empty();
    if changed {
        let path = classifications_path(app)?;
        if path.exists() {
            let backup = app_dir(app)?
                .join("curator-classification-backups")
                .join(stamp()?.to_string());
            crate::paths::private_dir(&backup)?;
            std::fs::copy(&path, backup.join("curator-classifications.json"))?;
        }
        let now = now()?;
        for c in set {
            let mut c = c.clone();
            c.classified_at = now;
            all.insert(c.curator_id.clone(), c);
        }
        for id in remove {
            all.remove(id);
        }
        atomic(
            &path,
            &serde_json::to_vec_pretty(&json!({"version":1,"entries":all}))?,
        )?;
    }
    let count = |v: Verdict| all.values().filter(|c| c.verdict == v).count();
    Ok(json!({
        "saved": changed,
        "remote_changes": false,
        "counts": {"unsuitable": count(Verdict::Unsuitable), "disputed": count(Verdict::Disputed), "suitable": count(Verdict::Suitable)},
        "classifications": all.values().collect::<Vec<_>>(),
    }))
}

#[derive(clap::Args)]
pub struct Options {
    #[command(subcommand)]
    action: Action,
}
#[derive(clap::Subcommand)]
enum Action {
    /// List private profiles and the active selection.
    List,
    /// Show a profile and its questionnaire, or a neutral template if none exists.
    Show {
        #[arg(long)]
        profile: Option<String>,
    },
    /// Create/configure a profile interactively; --section edits one section only.
    Wizard {
        #[arg(long)]
        profile: Option<String>,
        #[arg(long)]
        section: Option<String>,
    },
    /// Save a complete JSON definition and select it as active. Keeps a backup.
    Save {
        #[arg(long)]
        profile: String,
        file: PathBuf,
    },
    /// Change one section with a JSON object. Other settings are preserved.
    Edit {
        #[arg(long)]
        profile: Option<String>,
        section: String,
        #[arg(long)]
        changes: String,
    },
    /// Evaluate private timestamped snapshots without Chrome or network requests.
    Evaluate {
        #[arg(long)]
        profile: Option<String>,
        input: PathBuf,
        #[arg(long)]
        evidence: Option<PathBuf>,
        #[arg(long, default_value_t = 20)]
        limit: usize,
        #[arg(long)]
        include_excluded: bool,
    },
}
fn answer(
    input: &mut impl BufRead,
    output: &mut impl Write,
    prompt: &str,
    current: &Value,
) -> Result<Value> {
    write!(output, "{prompt} [{current}]: ")?;
    output.flush()?;
    let mut line = String::new();
    ensure!(
        input.read_line(&mut line)? > 0,
        "Questionnaire ended before completion; no profile was saved"
    );
    let line = line.trim();
    if line.is_empty() {
        return Ok(current.clone());
    }
    if current.is_string() {
        return Ok(serde_json::from_str::<Value>(line)
            .ok()
            .filter(Value::is_string)
            .unwrap_or_else(|| json!(line)));
    }
    if current.is_boolean() {
        return match line.to_ascii_lowercase().as_str() {
            "y" | "yes" | "true" => Ok(json!(true)),
            "n" | "no" | "false" => Ok(json!(false)),
            _ => bail!("Use yes/no or true/false"),
        };
    }
    serde_json::from_str(line)
        .context("Enter a JSON number or array, or press Enter to retain the current value")
}
fn questionnaire(
    p: &Profile,
    section: Option<&str>,
    input: &mut impl BufRead,
    output: &mut impl Write,
) -> Result<Profile> {
    let mut result = p.clone();
    let groups = questions(p);
    let mut matched = false;
    writeln!(
        output,
        "Private curator selection questionnaire. Enter retains a value; arrays use JSON syntax. No game is sent."
    )?;
    for group in groups.as_array().unwrap() {
        let key = group["section"].as_str().unwrap();
        if section.is_some_and(|s| s != key) {
            continue;
        }
        matched = true;
        writeln!(output, "\n{}", group["prompt"].as_str().unwrap())?;
        let mut values = group["values"].as_object().unwrap().clone();
        if let Some(enabled) = values.get("enabled").cloned() {
            let enabled = answer(input, output, &format!("{key}.enabled"), &enabled)?;
            values.insert("enabled".into(), enabled.clone());
            if enabled == false {
                result = patched(&result, key, json!({"enabled":false}))?;
                continue;
            }
        }
        for (field, value) in &mut values {
            if field == "enabled" {
                continue;
            }
            *value = answer(input, output, &format!("{key}.{field}"), value)?;
        }
        // Validate once at the end, so related thresholds can be edited together.
        let mut full = json!(result);
        if key == "general" {
            for (field, value) in values {
                full[field] = value;
            }
        } else if key == "priority" {
            full["priority"] = values["order"].clone();
        } else {
            full[key] = json!(values);
        }
        result = serde_json::from_value(full)?;
    }
    ensure!(matched, "Unknown questionnaire section");
    result.validate()?;
    Ok(result)
}
pub fn cli(app: u32, options: Options) -> Result<Value> {
    match options.action {
        Action::List => list(app),
        Action::Show { profile } => show(app, profile.as_deref()),
        Action::Save { profile, file } => {
            let p: Profile = serde_json::from_slice(&std::fs::read(file)?)?;
            save(app, &profile, &p)
        }
        Action::Edit {
            profile,
            section,
            changes,
        } => edit(
            app,
            profile.as_deref(),
            &section,
            serde_json::from_str(&changes)?,
        ),
        Action::Wizard { profile, section } => {
            let profile = match profile {
                Some(profile) => profile,
                None if active_path(app)?.exists() => selected_id(app, None)?,
                None => "primary".into(),
            };
            id_valid(&profile)?;
            let path = directory(app)?.join(format!("{profile}.json"));
            let initial = if path.exists() {
                load(app, Some(&profile))?.1
            } else {
                ensure!(
                    section.is_none(),
                    "Create the profile before editing one section"
                );
                Profile::blank()
            };
            let p = questionnaire(
                &initial,
                section.as_deref(),
                &mut std::io::stdin().lock(),
                &mut std::io::stdout().lock(),
            )?;
            save(app, &profile, &p)
        }
        Action::Evaluate {
            profile,
            input,
            evidence,
            limit,
            include_excluded,
        } => {
            let snapshots: Vec<Snapshot> = serde_json::from_slice(&std::fs::read(input)?)?;
            let evidence: Vec<Evidence> = match evidence {
                Some(path) => serde_json::from_slice(&std::fs::read(path)?)?,
                None => vec![],
            };
            evaluate_saved(
                app,
                profile.as_deref(),
                &snapshots,
                &evidence,
                limit,
                include_excluded,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn profile() -> Profile {
        let mut p = Profile::blank();
        p.recency.enabled = true;
        p.audience = Audience {
            enabled: true,
            minimum_followers: 100,
            preferred_followers: 200,
        };
        p
    }
    fn candidate(id: &str, followers: u64, age: &str) -> Candidate {
        Candidate {
            curator_id: id.into(),
            name: format!("Example reviewer {id}"),
            url: format!("https://store.steampowered.com/curator/{id}-Example/"),
            description: String::new(),
            followers_text: format!("{followers} followers"),
            reviews_and_updated_text: format!("reviews: 500 | last updated: {age} ago"),
            review_language_text: "0".into(),
            tags: vec!["Strategy".into()],
        }
    }
    fn snapshot(now: u64, candidates: Vec<Candidate>) -> Snapshot {
        Snapshot {
            observed_at: now,
            query: None,
            candidates,
        }
    }
    #[test]
    fn intervals_and_followers_do_not_guess_uncertain_formats() {
        assert_eq!(followers("1,234 followers"), Some(1234));
        assert_eq!(followers("1,23 followers"), None);
        assert_eq!(followers("1.2K followers"), None);
        let a = age("reviews: 99 | last updated: 1 day and 16 hours ago").unwrap();
        assert!((a.minimum_days - 1.6666666667).abs() < 0.0001);
        assert!(a.maximum_days > a.minimum_days);
        let a = age("last updated: 1 month ago").unwrap();
        assert!(a.minimum_days <= 30.0 && a.maximum_days > 30.0);
        assert!(age("last updated: recently").is_none());
    }
    #[test]
    fn ranking_is_lexicographic_and_hard_exclusions_win() {
        let p = profile();
        let now = 2_000_000;
        let s = snapshot(
            now,
            vec![
                candidate("101", 150, "2 days"),
                candidate("102", 10000, "8 days"),
                candidate("103", 10000, "6 weeks"),
                candidate("104", 99, "1 day"),
            ],
        );
        let r = evaluate(&p, &[s], &[], 20, false, now).unwrap();
        assert_eq!(r["results"][0]["curator_id"], "101");
        assert_eq!(r["counts"]["excluded"], 2);
    }
    #[test]
    fn unknown_quality_cadence_and_language_never_pass_from_description_or_totals() {
        let mut p = profile();
        p.editorial.enabled = true;
        p.editorial.require_original_texts = true;
        p.cadence.enabled = true;
        p.cadence.minimum_per_week = 2.0;
        p.cadence.preferred_per_week = 3.0;
        p.language = Language {
            enabled: true,
            game_languages: vec!["english".into()],
            require_overlap: true,
        };
        let now = 3_000_000;
        let r = evaluate(
            &p,
            &[snapshot(now, vec![candidate("101", 500, "1 day")])],
            &[],
            20,
            false,
            now,
        )
        .unwrap();
        assert_eq!(r["results"][0]["decision"], "needs_review");
        for criterion in ["cadence", "editorial", "language"] {
            assert_eq!(
                r["results"][0]["checks"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|c| c["criterion"] == criterion)
                    .unwrap()["rating"],
                "unknown"
            );
        }
    }
    #[test]
    fn criterion_patch_preserves_unrelated_settings_and_rejects_invalid_priority() {
        let p = profile();
        let edited = patched(&p, "audience", json!({"minimum_followers":150})).unwrap();
        assert_eq!(edited.audience.minimum_followers, 150);
        assert_eq!(json!(edited.recency), json!(p.recency));
        assert!(patched(&p, "audience", json!({"minimum_followers":999})).is_err());
        assert!(patched(&p, "audience", json!({"unknown":true})).is_err());
        assert!(patched(&p, "priority", json!({"order":["recency"]})).is_err());
        assert!(id_valid("../../other").is_err());
    }
    #[test]
    fn questionnaire_can_edit_one_section_and_eof_never_saves() {
        let p = profile();
        let mut output = Vec::new();
        let mut input = std::io::Cursor::new(b"yes\n150\n250\n");
        let updated = questionnaire(&p, Some("audience"), &mut input, &mut output).unwrap();
        assert_eq!(updated.audience.minimum_followers, 150);
        assert_eq!(updated.audience.preferred_followers, 250);
        assert_eq!(json!(updated.recency), json!(p.recency));
        assert!(
            questionnaire(
                &p,
                Some("audience"),
                &mut std::io::Cursor::new(b"yes\n"),
                &mut Vec::new()
            )
            .is_err()
        );
    }
    #[test]
    fn stale_evidence_and_incomplete_samples_remain_unknown() {
        let mut p = profile();
        p.cadence.enabled = true;
        let now = 10_000_000;
        let e = Evidence {
            curator_id: "101".into(),
            observed_at: now,
            source: "Manually inspected example".into(),
            languages: None,
            review_sample: Some(ReviewSample {
                start: now - 86400,
                end: now,
                complete: false,
                reviews: vec![],
            }),
            original_texts: None,
            primarily_key_giveaways: None,
            bulk_template_posts: None,
            small_indie_focus: None,
            socials: vec![],
            recommendation_counts: None,
        };
        let r = evaluate(
            &p,
            &[snapshot(now, vec![candidate("101", 500, "1 day")])],
            &[e],
            20,
            false,
            now,
        )
        .unwrap();
        assert_eq!(r["results"][0]["decision"], "needs_review");
        let r = evaluate(
            &p,
            &[snapshot(1, vec![candidate("101", 500, "1 day")])],
            &[],
            20,
            false,
            now,
        )
        .unwrap();
        assert_eq!(r["results"][0]["decision"], "needs_review");
    }
    fn evidence(now: u64) -> Evidence {
        Evidence {
            curator_id: "101".into(),
            observed_at: now,
            source: "Supplied example review inspection".into(),
            languages: None,
            review_sample: None,
            original_texts: None,
            primarily_key_giveaways: None,
            bulk_template_posts: None,
            small_indie_focus: None,
            socials: vec![],
            recommendation_counts: None,
        }
    }
    #[test]
    fn regularity_requires_each_week_and_not_a_single_burst() {
        let mut p = profile();
        p.cadence = Cadence {
            enabled: true,
            minimum_per_week: 2.0,
            preferred_per_week: 3.0,
            window_days: 28,
        };
        let now = 10_000_000;
        let mut e = evidence(now);
        let start = now - 28 * 86400;
        e.review_sample = Some(ReviewSample {
            start,
            end: now,
            complete: true,
            reviews: (0..8)
                .map(|i| Review {
                    id: i.to_string(),
                    published_at: start + ((i / 2) * 7 + 1) * 86400,
                    text: format!("Individual example review {i}"),
                })
                .collect(),
        });
        let snap = snapshot(now, vec![candidate("101", 500, "1 day")]);
        let r = evaluate(
            &p,
            std::slice::from_ref(&snap),
            std::slice::from_ref(&e),
            20,
            false,
            now,
        )
        .unwrap();
        assert_eq!(r["results"][0]["decision"], "recommended");
        for review in &mut e.review_sample.as_mut().unwrap().reviews {
            review.published_at = now - 86400;
        }
        let r = evaluate(&p, &[snap], &[e], 20, false, now).unwrap();
        assert_eq!(r["counts"]["excluded"], 1);
    }
    #[test]
    fn daily_volume_and_negative_share_rules_follow_their_modes() {
        let now = 10_000_000;
        let decide = |daily: RuleMode, negative: RuleMode, e: &Evidence| {
            let mut p = profile();
            p.editorial.enabled = true;
            p.editorial.daily_volume = Rule {
                mode: daily,
                threshold: 5.0,
            };
            p.editorial.negative_share = Rule {
                mode: negative,
                threshold: 5.0,
            };
            let r = evaluate(
                &p,
                &[snapshot(now, vec![candidate("101", 500, "1 day")])],
                std::slice::from_ref(e),
                20,
                true,
                now,
            )
            .unwrap();
            r["results"][0]["decision"].as_str().unwrap().to_owned()
        };
        let sample = |per_day: u64, complete: bool| ReviewSample {
            start: now - 7 * 86400,
            end: now,
            complete,
            reviews: (0..per_day)
                .map(|i| Review {
                    id: i.to_string(),
                    published_at: now - 1,
                    text: format!("Distinct text {i}"),
                })
                .collect(),
        };
        let mut busy = evidence(now);
        busy.review_sample = Some(sample(6, false));
        busy.recommendation_counts = Some(RecommendationCounts {
            recommended: 99,
            not_recommended: 1,
            informative: 0,
        });
        assert_eq!(decide(RuleMode::Off, RuleMode::Off, &busy), "recommended");
        assert_eq!(decide(RuleMode::Penalize, RuleMode::Off, &busy), "consider");
        assert_eq!(decide(RuleMode::Exclude, RuleMode::Off, &busy), "excluded");
        assert_eq!(decide(RuleMode::Off, RuleMode::Penalize, &busy), "consider");
        assert_eq!(decide(RuleMode::Off, RuleMode::Exclude, &busy), "excluded");
        // A partial sample without a burst cannot prove the rule is met.
        let mut calm = evidence(now);
        calm.review_sample = Some(sample(2, false));
        assert_eq!(
            decide(RuleMode::Exclude, RuleMode::Off, &calm),
            "needs_review"
        );
        calm.review_sample = Some(sample(2, true));
        assert_eq!(
            decide(RuleMode::Exclude, RuleMode::Off, &calm),
            "recommended"
        );
        // Missing lifetime totals stay unknown rather than passing.
        assert_eq!(
            decide(RuleMode::Off, RuleMode::Penalize, &calm),
            "needs_review"
        );
    }
    #[test]
    fn classifications_hide_unsuitable_and_separate_disputed() {
        let now = 10_000_000;
        let p = profile();
        let classify = |id: &str, verdict| Classification {
            curator_id: id.into(),
            name: format!("Example reviewer {id}"),
            verdict,
            reason: "Example reason".into(),
            source: "Example inspection".into(),
            classified_at: 0,
        };
        let classes: Classifications = [
            ("101".to_string(), classify("101", Verdict::Unsuitable)),
            ("102".to_string(), classify("102", Verdict::Disputed)),
            ("103".to_string(), classify("103", Verdict::Suitable)),
        ]
        .into();
        let snap = snapshot(
            now,
            vec![
                candidate("101", 900, "1 day"),
                candidate("102", 900, "1 day"),
                candidate("103", 150, "1 day"),
            ],
        );
        let r = evaluate_with(&p, &[snap], &[], &classes, 20, false, now).unwrap();
        let ids: Vec<_> = r["results"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| {
                (
                    c["curator_id"].as_str().unwrap(),
                    c["decision"].as_str().unwrap(),
                )
            })
            .collect();
        // The disputed one ranks after the others despite more followers.
        assert_eq!(ids, vec![("103", "recommended"), ("102", "disputed")]);
        assert_eq!(r["excluded"][0]["curator_id"], "101");
        assert_eq!(
            r["excluded"][0]["reasons"][0]["criterion"],
            "classification"
        );
        let mut bad = classify("104", Verdict::Disputed);
        bad.reason = " ".into();
        assert!(validate_classification(&bad).is_err());
        bad = classify("0104", Verdict::Disputed);
        assert!(validate_classification(&bad).is_err());
    }
    #[test]
    fn profiles_saved_before_volume_rules_still_load() {
        let mut value = json!(Profile::blank());
        let editorial = value["editorial"].as_object_mut().unwrap();
        editorial.remove("daily_volume");
        editorial.remove("negative_share");
        let p: Profile = serde_json::from_value(value).unwrap();
        assert_eq!(p.editorial.daily_volume.mode, RuleMode::Off);
        p.validate().unwrap();
        let edited = patched(
            &p,
            "editorial",
            json!({"daily_volume":{"mode":"penalize","threshold":5}}),
        )
        .unwrap();
        assert_eq!(edited.editorial.daily_volume.mode, RuleMode::Penalize);
        assert!(
            patched(
                &p,
                "editorial",
                json!({"negative_share":{"mode":"exclude","threshold":150}})
            )
            .is_err()
        );
    }
    #[test]
    fn observed_template_bursts_override_positive_editorial_claims() {
        let mut p = profile();
        p.editorial = Editorial {
            enabled: true,
            require_original_texts: true,
            exclude_key_giveaways: true,
            exclude_bulk_templates: true,
            repeated_posts_per_day: 10,
            daily_volume: default_daily_volume(),
            negative_share: default_negative_share(),
        };
        let now = 10_000_000;
        let mut e = evidence(now);
        e.original_texts = Some(true);
        e.primarily_key_giveaways = Some(false);
        e.bulk_template_posts = Some(false);
        e.review_sample = Some(ReviewSample {
            start: now - 86400,
            end: now,
            complete: false,
            reviews: (0..10)
                .map(|i| Review {
                    id: i.to_string(),
                    published_at: now - 1,
                    text: "Same example text".into(),
                })
                .collect(),
        });
        let r = evaluate(
            &p,
            &[snapshot(now, vec![candidate("101", 500, "1 day")])],
            &[e],
            20,
            true,
            now,
        )
        .unwrap();
        assert_eq!(r["results"][0]["decision"], "excluded");
    }
    #[test]
    fn language_filters_supply_membership_and_priority_order_is_editable() {
        let mut p = profile();
        p.language = Language {
            enabled: true,
            game_languages: vec!["english".into()],
            require_overlap: true,
        };
        let now = 10_000_000;
        let mut snap = snapshot(
            now,
            vec![
                candidate("101", 150, "1 day"),
                candidate("102", 5000, "8 days"),
            ],
        );
        snap.query = Some(crate::curators::Query {
            term: String::new(),
            language: "english".into(),
            tags: vec![],
            os: vec![],
            vr_only: false,
            page: 1,
        });
        let r = evaluate(&p, std::slice::from_ref(&snap), &[], 20, false, now).unwrap();
        assert_eq!(r["results"][0]["decision"], "recommended");
        assert_eq!(r["results"][0]["curator_id"], "101");
        p.priority.swap(0, 1);
        let r = evaluate(&p, &[snap], &[], 20, false, now).unwrap();
        assert_eq!(r["results"][0]["curator_id"], "102");
    }
    #[test]
    fn duplicate_reviews_and_wrong_platform_links_are_rejected() {
        let now = 10_000_000;
        let mut e = evidence(now);
        e.socials = vec![SocialEvidence {
            platform: "youtube".into(),
            url: "https://example.invalid/channel".into(),
            last_activity_at: Some(now),
        }];
        assert!(validate_evidence(&e, now).is_err());
        e.socials.clear();
        e.review_sample = Some(ReviewSample {
            start: now - 86400,
            end: now,
            complete: true,
            reviews: vec![
                Review {
                    id: "one".into(),
                    published_at: now - 1,
                    text: "Example".into(),
                },
                Review {
                    id: "one".into(),
                    published_at: now - 1,
                    text: "Example".into(),
                },
            ],
        });
        assert!(validate_evidence(&e, now).is_err());
    }
}
