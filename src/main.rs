mod achievement_icons;
mod browser;
mod build_review;
mod client_images;
mod description_media;
mod curator_contacts;
mod curator_profiles;
mod curator_reviews;
mod curators;
mod event_localization;
mod events;
mod graphical_assets;
mod leaderboards;
mod localization;
mod localization_import;
mod mcp;
mod paths;
mod pending_diff;
mod recording;
mod store;
mod tags;
mod technical;
mod templates;
mod trailers;
mod typography;
use anyhow::{Context, Result, bail, ensure};
use clap::{Parser, Subcommand};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    io::Write,
    path::{Path, PathBuf},
};
use thirtyfour::prelude::*;

#[derive(Parser)]
#[command(
    version,
    about = "Audit and edit Steamworks store drafts using your own browser session"
)]
struct Cli {
    #[arg(long, global = true)]
    config: Option<PathBuf>,
    #[arg(long, global = true)]
    app: Option<u32>,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Initialize private app config (does not contact Steam).
    Init,
    /// Print private storage locations.
    Paths,
    /// Validate an achievement icon locally without opening a browser.
    ValidateAchievementIcon {
        file: PathBuf,
    },
    TranslateLocalization(localization::Translate),
    TranslateEventLocalization(event_localization::EventTranslate),
    LocalizationImportCheck(localization::ImportCheck),
    Check,
    /// Configure private curator selection profiles without opening Chrome.
    CuratorProfile(curator_profiles::Options),
    /// Serve MCP tools over stdio. Browser calls open only their target page.
    Mcp(mcp::Options),
    Open {
        #[arg(long, default_value = "http://127.0.0.1:9515")]
        webdriver: String,
        #[arg(long)]
        profile: Option<PathBuf>,
        #[arg(long)]
        headless: bool,
        /// Record each authenticated operation using native Chrome video.
        #[arg(long)]
        video: bool,
        /// Read JSON requests and write JSON responses, one per line.
        #[arg(long)]
        json: bool,
    },
}
#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(tag = "command", rename_all = "kebab-case", deny_unknown_fields)]
enum Request {
    Audit,
    CuratorProfile {
        profile: Option<String>,
    },
    CuratorProfileSave {
        profile: String,
        definition: curator_profiles::Profile,
    },
    CuratorProfileEdit {
        profile: Option<String>,
        section: String,
        changes: Value,
    },
    CuratorEvaluate {
        profile: Option<String>,
        snapshots: Vec<curator_profiles::Snapshot>,
        #[serde(default)]
        evidence: Vec<curator_profiles::Evidence>,
        limit: Option<usize>,
        #[serde(default)]
        include_excluded: bool,
    },
    CuratorScreen {
        profile: Option<String>,
        query: Option<curators::Query>,
        pages: Option<u32>,
        limit: Option<usize>,
        #[serde(default)]
        evidence: Vec<curator_profiles::Evidence>,
        #[serde(default)]
        include_excluded: bool,
        read_reviews: Option<u32>,
    },
    CuratorReviews {
        curator_id: String,
        window_days: Option<u32>,
    },
    CuratorContacts {
        curator_ids: Vec<String>,
    },
    CuratorClassify {
        #[serde(default)]
        set: Vec<curator_profiles::Classification>,
        #[serde(default)]
        remove: Vec<String>,
    },
    CuratorAdd {
        curator_id: String,
        expected_name: String,
        copies: Option<u32>,
        search: Option<curators::Query>,
    },
    CuratorMessage {
        message: String,
    },
    CuratorCopies {
        curator_id: String,
        expected_name: String,
        copies: u32,
    },
    CuratorRemove {
        curator_id: String,
        expected_name: String,
    },
    Curators,
    CuratorSearch {
        query: Option<curators::Query>,
        #[serde(default)]
        include_options: bool,
    },
    CuratorSendPlan {
        definition: curators::Definition,
    },
    CuratorSend {
        definition: curators::Definition,
    },
    CuratorsDiscard,
    EventOpen {
        event_id: Option<String>,
    },
    EventAttach {
        event_id: Option<String>,
    },
    EventRead,
    EventUrl,
    EventExportLocalization,
    EventPlan {
        definition: events::Definition,
    },
    EventFill {
        definition: events::Definition,
    },
    EventSave {
        definition: events::Definition,
    },
    EventImportPlan {
        job: PathBuf,
    },
    EventImport {
        job: PathBuf,
    },
    EventDiscard,
    BuildReview,
    BuildReviewPlan {
        definition: build_review::Definition,
    },
    BuildReviewSubmit {
        definition: build_review::Definition,
    },
    BuildReviewDiscard,
    Leaderboards,
    LeaderboardPlan {
        definition: leaderboards::Definition,
    },
    LeaderboardCreate {
        definition: leaderboards::Definition,
    },
    LeaderboardsDiscard,
    PendingDiff,
    Trailers,
    TrailerDelete {
        trailer_id: String,
        expected_name: String,
    },
    TrailerPlan {
        definition: trailers::Upload,
    },
    TrailerUpload {
        definition: trailers::Upload,
        #[serde(default = "trailer_timeout")]
        timeout_seconds: u64,
    },
    TrailerConfigure {
        trailer_id: String,
        settings: trailers::Settings,
        thumbnail: Option<PathBuf>,
    },
    TrailerWait {
        trailer_id: String,
        #[serde(default = "trailer_timeout")]
        timeout_seconds: u64,
    },
    TrailersDiscard,
    Tags,
    GraphicalAssets,
    GraphicalAssetPlan {
        assets: Vec<graphical_assets::Asset>,
    },
    GraphicalAssetUpload {
        assets: Vec<graphical_assets::Asset>,
    },
    GraphicalAssetsDiscard,
    GraphicalAssetsVerify,
    ClientImages,
    ClientIconUpload {
        slot: String,
        file: PathBuf,
    },
    ClientImagesDiscard,
    DescriptionMedia,
    DescriptionMediaPlan {
        definition: description_media::Definition,
    },
    DescriptionMediaUpload {
        definition: description_media::Definition,
        timeout_seconds: Option<u64>,
    },
    DescriptionMediaDiscard,
    TechnicalInspect {
        section: String,
    },
    Stats,
    Achievements,
    AchievementDelete {
        api_name: String,
    },
    StatDelete {
        api_name: String,
    },
    AchievementIconUpload {
        api_name: String,
        file: PathBuf,
        #[serde(default)]
        gray: bool,
    },
    StatPlan {
        definition: technical::Stat,
    },
    AchievementPlan {
        definition: technical::Achievement,
    },
    SchemaSave,
    SchemaDiscard,
    StoreOpen {
        #[serde(default)]
        item_id: Option<u64>,
    },
    Read,
    Pull,
    ExportLocalization,
    LocalizationInspect,
    LocalizationImportPlan {
        job: PathBuf,
    },
    ImportLocalization {
        job: PathBuf,
    },
    LocalizationImportDiscard,
    Plan,
    Fill,
    Save,
    Discard,
    Inspect,
    SelfTest,
    Help,
    Quit,
    Fields {
        tab: String,
    },
    Tab {
        tab: String,
    },
    Get {
        tab: String,
        field: String,
    },
    Set {
        tab: String,
        field: String,
        value: Value,
    },
    Upload {
        tab: String,
        field: String,
        file: PathBuf,
    },
}
fn trailer_timeout() -> u64 {
    1800
}
#[derive(Default)]
struct Pending {
    localization_attempted: bool,
    icon_attempted: bool,
    client_attempted: bool,
    store: Option<(store::Store, store::Snapshot)>,
    fields: Vec<browser::Change>,
    schema: Option<technical::Plan>,
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let result = runtime.block_on(run());
    runtime.shutdown_timeout(std::time::Duration::from_millis(100));
    result
}
fn config_path(cli: &Cli) -> Result<PathBuf> {
    if let Some(path) = &cli.config {
        return Ok(path.clone());
    }
    let active = paths::root()?.join("active-app");
    let app = if let Some(app) = cli.app {
        app
    } else {
        std::fs::read_to_string(&active)
            .context("Choose an app: ./run.sh --app YOUR_APP_ID")?
            .trim()
            .parse::<u32>()
            .context("Invalid active app")?
    };
    ensure!(app > 0, "AppID must be positive");
    let path = paths::config(app)?;
    if !path.exists() {
        let initial = store::Store {
            app_id: app,
            language: "english".into(),
            name: String::new(),
            short_description: String::new(),
            description_file: "about.bbcode".into(),
        };
        std::fs::write(&path, toml::to_string_pretty(&initial)?)?;
        std::fs::write(
            path.parent()
                .context("Invalid config path")?
                .join("about.bbcode"),
            "",
        )?;
    }
    std::fs::write(active, app.to_string())?;
    Ok(path)
}
async fn run() -> Result<()> {
    let cli = Cli::parse();
    if let Command::ValidateAchievementIcon { file } = &cli.command {
        println!("{}", achievement_icons::validate(file)?);
        return Ok(());
    }
    if matches!(cli.command, Command::Paths) {
        println!(
            "{}",
            json!({"private_root":paths::root()?,"runtime":paths::runtime()?})
        );
        return Ok(());
    }
    let headless = matches!(cli.command, Command::Open { headless: true, .. });
    let config_path = if headless {
        None
    } else {
        Some(config_path(&cli)?)
    };
    let config = if let Some(path) = &config_path {
        Some(store::load(path)?)
    } else {
        None
    };
    if let (Some(app), Some(config)) = (cli.app, &config) {
        ensure!(app == config.app_id, "--app and config AppID disagree");
    }
    match cli.command {
        Command::Init => println!(
            "Config: {}",
            config_path.context("Missing config")?.display()
        ),
        Command::LocalizationImportCheck(options) => {
            let app = config.context("Missing config")?.app_id;
            println!("{}", localization::import_check(app, options)?);
        }
        Command::TranslateEventLocalization(options) => {
            let app = config.context("Missing config")?.app_id;
            println!("{}", event_localization::translate(app, options).await?);
        }
        Command::TranslateLocalization(options) => {
            let app = config.context("Missing config")?.app_id;
            println!("{}", localization::translate(app, options).await?);
        }
        Command::Check => {
            let config = config.context("Missing config")?;
            store::desired(&config_path.context("Missing path")?, &config)?;
            println!("{}", json!({"valid":true,"app_id":config.app_id}));
        }
        Command::CuratorProfile(options) => println!(
            "{}",
            curator_profiles::cli(config.context("Missing config")?.app_id, options)?
        ),
        Command::Paths => {}
        Command::ValidateAchievementIcon { .. } => unreachable!(),
        Command::Mcp(options) => {
            mcp::run(
                options,
                config_path.context("Missing config path")?,
                config.context("Missing config")?,
            )
            .await?;
        }
        Command::Open {
            webdriver,
            profile,
            headless,
            video,
            json: json_mode,
        } => {
            let driver = open_driver(&webdriver, profile, headless).await?;
            let capture_dir = recording::init(video)?;
            eprintln!("Private recording: {}", capture_dir.display());
            let result=async{
                if headless{return smoke(&driver,video).await;}
                let config=config.context("Missing config")?;
                let config_path=config_path.context("Missing config path")?;
                if !json_mode {
                    let template = templates::load()?;
                    driver.goto(format!("{}{}{}", template.page.origin, template.page.entry_path, config.app_id)).await?;
                }
                if json_mode{println!("{}",json!({"event":"ready","app_id":config.app_id,"config":config_path}));}
                else{println!("Steamworks: sign in, then open Edit Store Page. help lists commands. Config: {}",config_path.display());}
                let mut pending=Pending::default();
                loop{
                    if !json_mode{print!("steamworks> ");std::io::stdout().flush()?;}
                    let input=tokio::task::spawn_blocking(||{let mut line=String::new();std::io::stdin().read_line(&mut line).map(|n|(n,line))});
                    let (n,line)=tokio::select!{_=tokio::signal::ctrl_c()=>break,line=input=>line??};
                    if n==0{break;}
                    let parsed=parse_request(&line,json_mode);
                    let request=match parsed{Ok(r)=>r,Err(e)=>{respond(json_mode,Err(e));continue;}};
                    if matches!(request,Request::Quit){respond(json_mode,Ok(json!({"closed":true})));break;}
                    let result=execute_recorded(&driver,&config_path,config.app_id,request,&mut pending).await;
                    respond(json_mode,result);
                }
                Ok(())
            }.await;
            let cleanup = driver.quit().await;
            result?;
            cleanup?;
        }
    }
    Ok(())
}
async fn open_driver(
    webdriver: &str,
    profile: Option<PathBuf>,
    headless: bool,
) -> Result<WebDriver> {
    let profile = profile.unwrap_or(paths::root()?.join("browser-profile"));
    paths::private_dir(&profile)?;
    let mut caps = DesiredCapabilities::chrome();
    caps.add_arg(&format!(
        "--user-data-dir={}",
        std::fs::canonicalize(profile)?.display()
    ))?;
    if headless {
        caps.add_arg("--headless=new")?;
    }
    WebDriver::new(webdriver, caps)
        .await
        .context("Cannot connect to ChromeDriver; use ./run.sh")
}

fn needs_store_entry(request: &Request, url: &str) -> bool {
    matches!(
        url,
        "about:blank" | "data:," | "chrome://new-tab-page/" | "chrome://newtab/"
    ) && matches!(
        request,
        Request::Audit
            | Request::Fields { .. }
            | Request::Get { .. }
            | Request::Set { .. }
            | Request::Read
            | Request::Pull
            | Request::Plan
            | Request::Fill
            | Request::Save
            | Request::Discard
    )
}

pub(crate) fn local_request(app: u32, request: &Request) -> Option<Result<Value>> {
    Some(match request {
        Request::CuratorProfile { profile } => curator_profiles::show(app, profile.as_deref()),
        Request::CuratorProfileSave {
            profile,
            definition,
        } => curator_profiles::save(app, profile, definition),
        Request::CuratorProfileEdit {
            profile,
            section,
            changes,
        } => curator_profiles::edit(app, profile.as_deref(), section, changes.clone()),
        Request::CuratorEvaluate {
            profile,
            snapshots,
            evidence,
            limit,
            include_excluded,
        } => curator_profiles::evaluate_saved(
            app,
            profile.as_deref(),
            snapshots,
            evidence,
            limit.unwrap_or(20),
            *include_excluded,
        ),
        Request::CuratorClassify { set, remove } => curator_profiles::classify(app, set, remove),
        _ => return None,
    })
}

/// Public, read-only network requests that need neither Chrome nor the partner session.
pub(crate) async fn local_network_request(app: u32, request: &Request) -> Option<Result<Value>> {
    match request {
        Request::CuratorReviews {
            curator_id,
            window_days,
        } => Some(curator_reviews::read(app, curator_id, *window_days).await),
        Request::CuratorContacts { curator_ids } => {
            Some(curator_contacts::read(app, curator_ids).await)
        }
        _ => None,
    }
}

async fn execute_recorded(
    driver: &WebDriver,
    path: &Path,
    app: u32,
    request: Request,
    pending: &mut Pending,
) -> Result<Value> {
    if let Some(result) = local_request(app, &request) {
        return result;
    }
    if let Some(result) = local_network_request(app, &request).await {
        return result;
    }
    // Agent interfaces start at the requested page, without a store-wide audit.
    // Field adapters need an editor entry only when the browser is still blank.
    let current_url = driver.current_url().await?;
    if needs_store_entry(&request, current_url.as_str()) {
        let template = templates::load()?;
        driver
            .goto(format!(
                "{}{}{}",
                template.page.origin, template.page.entry_path, app
            ))
            .await?;
    }
    let action = serde_json::to_value(&request)?["command"]
        .as_str()
        .context("Request has no command")?
        .to_string();
    recording::event("operation.begin", json!({"command":action}))?;
    recording::checkpoint(driver, app, &format!("{action}-before")).await?;
    let capture = recording::start_video(driver, app, &action).await?;
    let result = match store::load(path) {
        Ok(current) if current.app_id == app => {
            handle(driver, path, &current, request, pending).await
        }
        Ok(_) => Err(anyhow::anyhow!(
            "AppID changed; restart the browser for another app"
        )),
        Err(error) => Err(error),
    };
    if let Err(error) = recording::stop_video(driver, capture).await {
        recording::event("video.error", json!({"error":error.to_string()}))?;
        eprintln!("Video could not be finalized: {error}");
    }
    let phase = if result.is_ok() { "after" } else { "error" };
    recording::event(
        "operation.end",
        json!({"command":action,"ok":result.is_ok(),"error":result.as_ref().err().map(|e|format!("{e:#}"))}),
    )?;
    recording::checkpoint(driver, app, &format!("{action}-{phase}")).await?;
    result
}
fn parse_request(line: &str, json_mode: bool) -> Result<Request> {
    let line = line.trim();
    if json_mode || line.starts_with('{') {
        let value: Value = serde_json::from_str(line)?;
        let object = value.as_object().context("Request must be a JSON object")?;
        let command = object
            .get("command")
            .and_then(Value::as_str)
            .context("Request needs command")?;
        let allowed: &[&str] = match command {
            "curator-profile" => &["command", "profile"],
            "curator-profile-save" => &["command", "profile", "definition"],
            "curator-profile-edit" => &["command", "profile", "section", "changes"],
            "curator-evaluate" => &[
                "command",
                "profile",
                "snapshots",
                "evidence",
                "limit",
                "include_excluded",
            ],
            "curator-screen" => &[
                "command",
                "profile",
                "query",
                "pages",
                "limit",
                "evidence",
                "include_excluded",
                "read_reviews",
            ],
            "curator-reviews" => &["command", "curator_id", "window_days"],
            "curator-contacts" => &["command", "curator_ids"],
            "curator-classify" => &["command", "set", "remove"],
            "curator-add" => &["command", "curator_id", "expected_name", "copies", "search"],
            "curator-message" => &["command", "message"],
            "curator-copies" => &["command", "curator_id", "expected_name", "copies"],
            "curator-remove" => &["command", "curator_id", "expected_name"],
            "graphical-asset-plan" | "graphical-asset-upload" => &["command", "assets"],
            "event-attach" | "event-open" => &["command", "event_id"],
            "event-plan" | "event-fill" | "event-save" => &["command", "definition"],
            "event-import-plan" | "event-import" => &["command", "job"],
            "trailer-plan" => &["command", "definition"],
            "leaderboard-plan"
            | "leaderboard-create"
            | "build-review-plan"
            | "build-review-submit"
            | "curator-send-plan"
            | "curator-send" => &["command", "definition"],
            "curator-search" => &["command", "query", "include_options"],
            "trailer-delete" => &["command", "trailer_id", "expected_name"],
            "trailer-upload" => &["command", "definition", "timeout_seconds"],
            "trailer-configure" => &["command", "trailer_id", "settings", "thumbnail"],
            "trailer-wait" => &["command", "trailer_id", "timeout_seconds"],
            "stat-plan" | "achievement-plan" => &["command", "definition"],
            "client-icon-upload" => &["command", "slot", "file"],
            "description-media-plan" => &["command", "definition"],
            "description-media-upload" => &["command", "definition", "timeout_seconds"],
            "technical-inspect" => &["command", "section"],
            "achievement-delete" | "stat-delete" => &["command", "api_name"],
            "achievement-icon-upload" => &["command", "api_name", "file", "gray"],
            "localization-import-plan" | "import-localization" => &["command", "job"],
            "store-open" => &["command", "item_id"],
            "fields" | "tab" => &["command", "tab"],
            "get" => &["command", "tab", "field"],
            "set" => &["command", "tab", "field", "value"],
            "upload" => &["command", "tab", "field", "file"],
            _ => &["command"],
        };
        ensure!(
            object.keys().all(|key| allowed.contains(&key.as_str())),
            "Unexpected request field"
        );
        return Ok(serde_json::from_value(value)?);
    }
    match line {
        "event-open" => Ok(Request::EventOpen { event_id: None }),
        "event-attach" => Ok(Request::EventAttach { event_id: None }),
        "event-read" => Ok(Request::EventRead),
        "event-url" => Ok(Request::EventUrl),
        "event-export-localization" => Ok(Request::EventExportLocalization),
        "event-discard" => Ok(Request::EventDiscard),
        "trailers" => Ok(Request::Trailers),
        "trailers-discard" => Ok(Request::TrailersDiscard),
        "store-open" => Ok(Request::StoreOpen { item_id: None }),
        "stats" => Ok(Request::Stats),
        "achievements" => Ok(Request::Achievements),
        "schema-save" => Ok(Request::SchemaSave),
        "schema-discard" => Ok(Request::SchemaDiscard),
        "audit" => Ok(Request::Audit),
        "curators" => Ok(Request::Curators),
        "curator-profile" => Ok(Request::CuratorProfile { profile: None }),
        "curator-classify" => Ok(Request::CuratorClassify {
            set: vec![],
            remove: vec![],
        }),
        "curator-screen" => Ok(Request::CuratorScreen {
            profile: None,
            query: None,
            pages: None,
            limit: None,
            evidence: vec![],
            include_excluded: false,
            read_reviews: None,
        }),
        "curator-search" => Ok(Request::CuratorSearch {
            query: None,
            include_options: false,
        }),
        "curators-discard" => Ok(Request::CuratorsDiscard),
        "build-review" => Ok(Request::BuildReview),
        "build-review-discard" => Ok(Request::BuildReviewDiscard),
        "leaderboards" => Ok(Request::Leaderboards),
        "leaderboards-discard" => Ok(Request::LeaderboardsDiscard),
        "pending-diff" => Ok(Request::PendingDiff),
        "tags" => Ok(Request::Tags),
        "graphical-assets" => Ok(Request::GraphicalAssets),
        "graphical-assets-verify" => Ok(Request::GraphicalAssetsVerify),
        "graphical-assets-discard" => Ok(Request::GraphicalAssetsDiscard),
        "client-images" => Ok(Request::ClientImages),
        "client-images-discard" => Ok(Request::ClientImagesDiscard),
        "description-media" => Ok(Request::DescriptionMedia),
        "description-media-discard" => Ok(Request::DescriptionMediaDiscard),
        "read" => Ok(Request::Read),
        "pull" => Ok(Request::Pull),
        "export-localization" => Ok(Request::ExportLocalization),
        "localization-inspect" => Ok(Request::LocalizationInspect),
        "plan" => Ok(Request::Plan),
        "fill" => Ok(Request::Fill),
        "save" => Ok(Request::Save),
        "discard" => Ok(Request::Discard),
        "inspect" => Ok(Request::Inspect),
        "self-test" => Ok(Request::SelfTest),
        "quit" => Ok(Request::Quit),
        "help" | "" => Ok(Request::Help),
        _ if line.starts_with("fields ") => Ok(Request::Fields {
            tab: line[7..].trim().into(),
        }),
        _ if line.starts_with("tab ") => Ok(Request::Tab {
            tab: line[4..].trim().into(),
        }),
        _ => bail!("Unknown command; type help or send a JSON request"),
    }
}
fn respond(json_mode: bool, result: Result<Value>) {
    match result {
        Ok(value) => {
            if json_mode {
                println!("{}", json!({"ok":true,"result":value}));
            } else if value.get("tabs").is_some() {
                println!("{}", browser::summary(&value));
            } else {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&value).unwrap_or_default()
                );
            }
        }
        Err(e) => {
            if json_mode {
                println!("{}", json!({"ok":false,"error":format!("{e:#}")}));
            } else {
                eprintln!("{e:#}");
            }
        }
    }
}
async fn handle(
    driver: &WebDriver,
    path: &Path,
    config: &store::Store,
    request: Request,
    pending: &mut Pending,
) -> Result<Value> {
    if let Some(result) = local_request(config.app_id, &request) {
        return result;
    }
    if curators::guard(config.app_id)?.exists() {
        ensure!(
            matches!(
                request,
                Request::Audit
                    | Request::Curators
                    | Request::CuratorSearch { .. }
                    | Request::CuratorScreen { .. }
                    | Request::CuratorsDiscard
                    | Request::Help
                    | Request::Quit
            ),
            "Uncertain Curator Connect send: inspect offers and private backups before curators-discard; do not resend blindly"
        );
    }
    if matches!(
        request,
        Request::Curators
            | Request::CuratorSearch { .. }
            | Request::CuratorScreen { .. }
            | Request::CuratorAdd { .. }
            | Request::CuratorMessage { .. }
            | Request::CuratorCopies { .. }
            | Request::CuratorRemove { .. }
            | Request::CuratorSendPlan { .. }
            | Request::CuratorSend { .. }
            | Request::CuratorsDiscard
    ) {
        ensure!(
            pending.store.is_none() && pending.fields.is_empty() && pending.schema.is_none(),
            "Save or discard pending store/schema edits before Curator Connect"
        );
    }
    if graphical_assets::guard(config.app_id)?.exists() {
        ensure!(
            matches!(
                request,
                Request::GraphicalAssets
                    | Request::GraphicalAssetsVerify
                    | Request::GraphicalAssetsDiscard
                    | Request::Help
                    | Request::Quit
            ),
            "Uncertain graphical asset upload: inspect current artwork and private backups before graphical-assets-discard"
        );
    }
    if matches!(
        request,
        Request::GraphicalAssets
            | Request::GraphicalAssetsVerify
            | Request::GraphicalAssetPlan { .. }
            | Request::GraphicalAssetUpload { .. }
            | Request::GraphicalAssetsDiscard
    ) {
        ensure!(
            pending.store.is_none() && pending.fields.is_empty() && pending.schema.is_none(),
            "Save or discard pending store/schema edits before graphical asset commands"
        );
    }
    if events::guard(config.app_id)?.exists() {
        ensure!(
            matches!(
                request,
                Request::EventAttach { .. }
                    | Request::EventOpen { event_id: Some(_) }
                    | Request::EventRead
                    | Request::EventUrl
                    | Request::EventExportLocalization
                    | Request::EventDiscard
                    | Request::Help
                    | Request::Quit
            ),
            "Uncertain event Save: inspect current draft and backups before event-discard; never retry creation blindly"
        );
    }
    if matches!(
        request,
        Request::EventAttach { .. }
            | Request::EventOpen { .. }
            | Request::EventRead
            | Request::EventUrl
            | Request::EventExportLocalization
            | Request::EventPlan { .. }
            | Request::EventFill { .. }
            | Request::EventSave { .. }
            | Request::EventImportPlan { .. }
            | Request::EventImport { .. }
            | Request::EventDiscard
    ) {
        ensure!(
            pending.store.is_none() && pending.fields.is_empty() && pending.schema.is_none(),
            "Save or discard pending store/schema edits before event commands"
        );
    }
    if leaderboards::guard(config.app_id)?.exists() {
        ensure!(
            matches!(
                request,
                Request::Leaderboards
                    | Request::LeaderboardsDiscard
                    | Request::Help
                    | Request::Quit
            ),
            "Uncertain leaderboard creation: inspect leaderboards and private backups before leaderboards-discard; discard does not undo creation"
        );
    }
    if matches!(
        request,
        Request::Leaderboards
            | Request::LeaderboardPlan { .. }
            | Request::LeaderboardCreate { .. }
            | Request::LeaderboardsDiscard
    ) {
        ensure!(
            pending.store.is_none() && pending.fields.is_empty() && pending.schema.is_none(),
            "Save or discard local store/schema edits before leaderboard commands"
        );
    }
    if build_review::guard(config.app_id)?.exists() {
        ensure!(
            matches!(
                request,
                Request::BuildReview | Request::BuildReviewDiscard | Request::Help | Request::Quit
            ),
            "Previous build-review submission is uncertain. Inspect current state and backups before build-review-discard; discard does not cancel a review"
        );
    }
    if matches!(
        request,
        Request::BuildReview
            | Request::BuildReviewPlan { .. }
            | Request::BuildReviewSubmit { .. }
            | Request::BuildReviewDiscard
    ) {
        ensure!(
            pending.store.is_none() && pending.fields.is_empty() && pending.schema.is_none(),
            "Save or discard pending local store/schema edits before using build-review commands"
        );
    }
    if matches!(request, Request::PendingDiff) {
        ensure!(
            pending.store.is_none() && pending.fields.is_empty() && pending.schema.is_none(),
            "Save or discard pending local edits before navigating to the technical diff"
        );
    }
    if trailers::guard(config.app_id)?.exists() {
        ensure!(
            matches!(
                request,
                Request::Trailers
                    | Request::TrailerWait { .. }
                    | Request::TrailersDiscard
                    | Request::Help
                    | Request::Quit
            ),
            "An uncertain trailer operation is recorded privately. Inspect trailers and backups before trailers-discard. Discard does not undo remote changes"
        );
    }
    if matches!(
        request,
        Request::Trailers
            | Request::TrailerDelete { .. }
            | Request::TrailerPlan { .. }
            | Request::TrailerUpload { .. }
            | Request::TrailerConfigure { .. }
            | Request::TrailerWait { .. }
            | Request::TrailersDiscard
    ) {
        ensure!(
            pending.store.is_none() && pending.fields.is_empty() && pending.schema.is_none(),
            "Save or discard pending store/schema edits before using trailers"
        );
    }
    if pending.client_attempted {
        ensure!(
            matches!(
                request,
                Request::ClientImages
                    | Request::ClientImagesDiscard
                    | Request::Help
                    | Request::Quit
            ),
            "Client icon upload was attempted; inspect current images and backups before client-images-discard and another write"
        );
    }
    if matches!(
        request,
        Request::DescriptionMedia
            | Request::DescriptionMediaPlan { .. }
            | Request::DescriptionMediaUpload { .. }
            | Request::DescriptionMediaDiscard
    ) {
        ensure!(
            pending.store.is_none() && pending.fields.is_empty() && pending.schema.is_none(),
            "Save or discard pending edits before using description media"
        );
    }
    if matches!(
        request,
        Request::ClientImages | Request::ClientIconUpload { .. } | Request::ClientImagesDiscard
    ) {
        ensure!(
            pending.store.is_none() && pending.fields.is_empty() && pending.schema.is_none(),
            "Save or discard pending edits before using Client Images"
        );
    }
    if pending.localization_attempted {
        ensure!(
            matches!(
                request,
                Request::Audit
                    | Request::Fields { .. }
                    | Request::Get { .. }
                    | Request::Read
                    | Request::ExportLocalization
                    | Request::LocalizationInspect
                    | Request::LocalizationImportDiscard
                    | Request::Help
                    | Request::Quit
                    | Request::StoreOpen { .. }
            ),
            "Localization import was attempted; inspect fresh export and private backups before localization-import-discard. Discard does not undo an upload"
        );
    }
    if pending.icon_attempted {
        ensure!(
            matches!(
                request,
                Request::Stats
                    | Request::Achievements
                    | Request::TechnicalInspect { .. }
                    | Request::SchemaDiscard
                    | Request::Help
                    | Request::Quit
            ),
            "Previous icon upload was attempted; schema-discard and inspect current state before another mutation"
        );
    }
    let schema_command = matches!(
        request,
        Request::Stats
            | Request::Achievements
            | Request::AchievementDelete { .. }
            | Request::StatDelete { .. }
            | Request::AchievementIconUpload { .. }
            | Request::StatPlan { .. }
            | Request::AchievementPlan { .. }
            | Request::SchemaSave
            | Request::SchemaDiscard
            | Request::TechnicalInspect { .. }
    );
    if schema_command {
        ensure!(
            pending.store.is_none() && pending.fields.is_empty(),
            "Save or discard store edits before using technical settings"
        );
    } else if !matches!(request, Request::Help | Request::Quit) {
        ensure!(
            pending.schema.is_none(),
            "Use schema-save or schema-discard before returning to store operations"
        );
    }
    match request {
        Request::CuratorProfile { .. }
        | Request::CuratorProfileSave { .. }
        | Request::CuratorProfileEdit { .. }
        | Request::CuratorEvaluate { .. }
        | Request::CuratorReviews { .. }
        | Request::CuratorContacts { .. }
        | Request::CuratorClassify { .. } => {
            unreachable!("Local requests return before browser dispatch")
        }
        Request::CuratorScreen {
            profile,
            query,
            pages,
            limit,
            evidence,
            include_excluded,
            read_reviews,
        } => {
            curators::screen(
                driver,
                config.app_id,
                curators::ScreenOptions {
                    profile: profile.as_deref(),
                    query: query.as_ref(),
                    pages: pages.unwrap_or(1),
                    limit: limit.unwrap_or(20),
                    evidence: &evidence,
                    include_excluded,
                    read_reviews: read_reviews.unwrap_or(0),
                },
            )
            .await
        }
        Request::CuratorAdd {
            curator_id,
            expected_name,
            copies,
            search,
        } => {
            curators::add_to_list(
                driver,
                config.app_id,
                &curators::AddRequest {
                    curator_id,
                    expected_name,
                    copies,
                    search,
                },
            )
            .await
        }
        Request::CuratorMessage { message } => {
            curators::fill_message(driver, config.app_id, &message).await
        }
        Request::CuratorCopies {
            curator_id,
            expected_name,
            copies,
        } => {
            curators::edit_list(
                driver,
                config.app_id,
                &curator_id,
                &expected_name,
                Some(copies),
            )
            .await
        }
        Request::CuratorRemove {
            curator_id,
            expected_name,
        } => curators::edit_list(driver, config.app_id, &curator_id, &expected_name, None).await,
        Request::EventOpen { event_id } => {
            ensure!(
                !events::guard(config.app_id)?.exists()
                    || event_id.as_deref().is_some_and(|id| !id.is_empty()),
                "Inspect the saved event before opening a new editor after an uncertain Save"
            );
            events::open(driver, config.app_id, event_id.as_deref()).await
        }
        Request::EventAttach { event_id } => {
            events::attach(driver, config.app_id, event_id.as_deref()).await
        }
        Request::EventRead => events::read(driver, config.app_id).await,
        Request::EventUrl => events::url(driver, config.app_id).await,
        Request::EventExportLocalization => events::export(driver, config.app_id).await,
        Request::EventPlan { definition } => events::plan(driver, config.app_id, &definition).await,
        Request::EventFill { definition } => events::fill(driver, config.app_id, &definition).await,
        Request::EventSave { definition } => events::save(driver, config.app_id, &definition).await,
        Request::EventImportPlan { job } => {
            events::import(driver, config.app_id, &job, false).await
        }
        Request::EventImport { job } => events::import(driver, config.app_id, &job, true).await,
        Request::EventDiscard => events::discard(driver, config.app_id).await,
        Request::BuildReview => build_review::inspect(driver, config.app_id).await,
        Request::BuildReviewPlan { definition } => {
            build_review::plan(driver, config.app_id, &definition).await
        }
        Request::BuildReviewSubmit { definition } => {
            build_review::submit(driver, config.app_id, &definition).await
        }
        Request::BuildReviewDiscard => build_review::discard(driver, config.app_id).await,
        Request::Curators => curators::inspect(driver, config.app_id).await,
        Request::CuratorSearch {
            query,
            include_options,
        } => curators::search(driver, config.app_id, query.as_ref(), include_options).await,
        Request::CuratorSendPlan { definition } => {
            curators::plan(driver, config.app_id, &definition).await
        }
        Request::CuratorSend { definition } => {
            curators::send(driver, config.app_id, &definition).await
        }
        Request::CuratorsDiscard => curators::discard(driver, config.app_id).await,
        Request::Leaderboards => leaderboards::inspect(driver, config.app_id).await,
        Request::LeaderboardPlan { definition } => {
            leaderboards::plan(driver, config.app_id, &definition).await
        }
        Request::LeaderboardCreate { definition } => {
            leaderboards::create(driver, config.app_id, &definition).await
        }
        Request::LeaderboardsDiscard => leaderboards::discard(driver, config.app_id).await,
        Request::PendingDiff => pending_diff::read(driver, config.app_id).await,
        Request::Trailers => trailers::inspect(driver, config.app_id).await,
        Request::TrailerDelete {
            trailer_id,
            expected_name,
        } => trailers::delete(driver, config.app_id, &trailer_id, &expected_name).await,
        Request::TrailerPlan { definition } => {
            trailers::plan(driver, config.app_id, &definition).await
        }
        Request::TrailerUpload {
            definition,
            timeout_seconds,
        } => trailers::upload(driver, config.app_id, &definition, timeout_seconds).await,
        Request::TrailerConfigure {
            trailer_id,
            settings,
            thumbnail,
        } => {
            trailers::configure(
                driver,
                config.app_id,
                &trailer_id,
                &settings,
                thumbnail.as_deref(),
            )
            .await
        }
        Request::TrailerWait {
            trailer_id,
            timeout_seconds,
        } => trailers::wait(driver, config.app_id, &trailer_id, timeout_seconds).await,
        Request::TrailersDiscard => trailers::discard(driver, config.app_id).await,
        Request::GraphicalAssets => graphical_assets::inspect(driver, config.app_id).await,
        Request::GraphicalAssetPlan { assets } => {
            graphical_assets::plan(driver, config.app_id, &assets).await
        }
        Request::GraphicalAssetUpload { assets } => {
            graphical_assets::upload(driver, config.app_id, &assets).await
        }
        Request::GraphicalAssetsVerify => graphical_assets::verify(driver, config.app_id).await,
        Request::GraphicalAssetsDiscard => graphical_assets::discard(driver, config.app_id).await,
        Request::ClientImages => client_images::inspect(driver, config.app_id).await,
        Request::DescriptionMedia => description_media::inspect(driver, config.app_id).await,
        Request::DescriptionMediaPlan { definition } => {
            description_media::plan(driver, config.app_id, &definition).await
        }
        Request::DescriptionMediaUpload {
            definition,
            timeout_seconds,
        } => {
            description_media::upload(driver, config.app_id, &definition, timeout_seconds).await
        }
        Request::DescriptionMediaDiscard => description_media::discard(driver, config.app_id).await,
        Request::ClientImagesDiscard => {
            client_images::inspect(driver, config.app_id).await?;
            pending.client_attempted = false;
            Ok(
                json!({"discarded":true,"note":"Only clears the local failure guard. Uploaded icons are not rolled back."}),
            )
        }
        Request::ClientIconUpload { slot, file } => {
            let result = client_images::upload(
                driver,
                config.app_id,
                &slot,
                &file,
                &mut pending.client_attempted,
            )
            .await;
            if result.is_ok() {
                pending.client_attempted = false;
            }
            result
        }
        Request::AchievementIconUpload {
            api_name,
            file,
            gray,
        } => {
            ensure!(
                pending.schema.is_none(),
                "Save or discard the existing schema plan first"
            );
            ensure!(
                !pending.icon_attempted,
                "Previous icon upload was attempted; schema-discard, inspect current schemas and backup before another upload"
            );
            let result = technical::upload_icon(
                driver,
                config.app_id,
                &api_name,
                &file,
                gray,
                &mut pending.icon_attempted,
            )
            .await;
            if result.is_ok() {
                pending.icon_attempted = false;
            }
            result
        }
        Request::StoreOpen { item_id } => {
            ensure!(
                pending.store.is_none() && pending.fields.is_empty(),
                "Save or discard store edits before navigation"
            );
            let t = templates::load()?;
            let url = if let Some(item) = item_id {
                ensure!(item > 0, "Store item ID must be positive");
                format!("{}{}{}", t.page.origin, t.page.path_prefix, item)
            } else {
                format!("{}{}{}", t.page.origin, t.page.entry_path, config.app_id)
            };
            driver.goto(url).await?;
            store::identity(driver, config.app_id).await?;
            Ok(json!({"editor":"store","app_id":config.app_id}))
        }
        Request::Stats => technical::list(driver, config.app_id, "stats").await,
        Request::Achievements => technical::list(driver, config.app_id, "achievements").await,
        Request::AchievementDelete { api_name } => {
            ensure!(
                pending.schema.is_none(),
                "Save or discard the existing schema plan first"
            );
            technical::delete_achievement(driver, config.app_id, &api_name).await
        }
        Request::StatDelete { api_name } => {
            ensure!(
                pending.schema.is_none(),
                "Save or discard the existing schema plan first"
            );
            technical::delete_stat(driver, config.app_id, &api_name).await
        }
        Request::StatPlan { definition } => {
            typography::validate_value(&serde_json::to_value(&definition)?)?;
            ensure!(
                pending.schema.is_none(),
                "Save or discard the existing schema plan first"
            );
            let (plan, preview) = technical::plan(
                driver,
                config.app_id,
                technical::Definition::Stats(definition),
            )
            .await?;
            pending.schema = Some(plan);
            Ok(preview)
        }
        Request::AchievementPlan { definition } => {
            typography::validate_value(&serde_json::to_value(&definition)?)?;
            ensure!(
                pending.schema.is_none(),
                "Save or discard the existing schema plan first"
            );
            let (plan, preview) = technical::plan(
                driver,
                config.app_id,
                technical::Definition::Achievements(definition),
            )
            .await?;
            pending.schema = Some(plan);
            Ok(preview)
        }
        Request::SchemaSave => {
            let plan = pending.schema.as_mut().context("No pending schema plan")?;
            let result = technical::save(driver, plan).await?;
            pending.schema = None;
            Ok(result)
        }
        Request::SchemaDiscard => {
            if pending.icon_attempted || pending.schema.as_ref().is_some_and(|p| p.attempted) {
                let section = technical::current_section(driver, config.app_id).await?;
                technical::identity(driver, config.app_id, section).await?;
                driver.refresh().await?;
                technical::page(driver, config.app_id, section).await?;
            }
            pending.schema = None;
            pending.icon_attempted = false;
            Ok(
                json!({"plan_discarded":true,"note":"Drops the local plan and unsaved inputs only. Already allocated or saved Steam draft records are not deleted or rolled back."}),
            )
        }
        Request::Help => Ok(
            json!({"commands":["curator-profile","curator-profile-save (JSON)","curator-profile-edit (JSON)","curator-evaluate (JSON)","curator-screen (JSON)","curator-reviews (JSON)","curator-contacts (JSON)","curator-classify (JSON)","curator-add (JSON)","curator-message (JSON)","curator-copies (JSON)","curator-remove (JSON)","curators","curator-search (JSON)","curator-send-plan (JSON)","curator-send (JSON)","curators-discard","graphical-assets","graphical-asset-plan (JSON)","graphical-asset-upload (JSON)","graphical-assets-discard","graphical-assets-verify","event-open","event-attach","event-read","event-url","event-export-localization","event-plan (JSON)","event-fill (JSON)","event-save (JSON)","event-import-plan (JSON)","event-import (JSON)","event-discard","leaderboards","leaderboard-plan (JSON)","leaderboard-create (JSON)","leaderboards-discard","build-review","build-review-plan (JSON)","build-review-submit (JSON)","build-review-discard","pending-diff","trailers","trailer-plan (JSON)","trailer-upload (JSON)","trailer-configure (JSON)","trailer-delete (JSON)","trailer-wait (JSON)","trailers-discard","client-images","client-icon-upload (JSON)","client-images-discard","description-media","description-media-plan (JSON)","description-media-upload (JSON)","description-media-discard","tags","audit","fields basic","tab description","read","pull","export-localization","localization-inspect","localization-import-plan (JSON)","import-localization (JSON)","localization-import-discard","plan","fill","save","discard","inspect","self-test","stats","achievements","stat-plan (JSON)","achievement-plan (JSON)","schema-save","schema-discard","technical-inspect (JSON)","store-open","quit"],"json_examples":[{"command":"fields","tab":"basic"},{"command":"get","tab":"basic","field":"name:app[name]"},{"command":"set","tab":"basic","field":"name:app[name]","value":"Your Game"}],"save":"Saves a draft only. Publish stays manual."}),
        ),
        Request::TechnicalInspect { section } => {
            ensure!(
                pending.store.is_none() && pending.fields.is_empty(),
                "Save or discard pending edits before changing editors"
            );
            technical::inspect(driver, config.app_id, &section).await
        }
        Request::Tags => {
            ensure!(
                pending.store.is_none() && pending.fields.is_empty() && pending.schema.is_none(),
                "Finish pending edits before reading Tag Wizard"
            );
            tags::read(driver, config.app_id).await
        }
        Request::Audit => browser::audit(driver, config.app_id).await,
        Request::Fields { tab } => browser::fields(driver, config.app_id, &tab).await,
        Request::LocalizationImportPlan { job } => {
            ensure!(
                pending.store.is_none() && pending.fields.is_empty(),
                "Finish pending edits before localization import"
            );
            localization_import::plan(driver, config.app_id, &job).await
        }
        Request::ImportLocalization { job } => {
            ensure!(
                pending.store.is_none() && pending.fields.is_empty(),
                "Finish pending edits before localization import"
            );
            localization_import::upload(
                driver,
                config.app_id,
                &job,
                &mut pending.localization_attempted,
            )
            .await
        }
        Request::LocalizationImportDiscard => {
            store::identity(driver, config.app_id).await?;
            pending.localization_attempted = false;
            Ok(json!({"failure_guard_cleared":true,"rolled_back":false}))
        }
        Request::LocalizationInspect => {
            ensure!(
                pending.store.is_none() && pending.fields.is_empty() && pending.schema.is_none(),
                "Finish pending edits before localization inspection"
            );
            browser::localization_inspect(driver, config.app_id).await
        }
        Request::ExportLocalization => {
            ensure!(
                pending.store.is_none() && pending.fields.is_empty(),
                "Save or discard edits before exporting localization"
            );
            browser::export_localization(driver, config.app_id).await
        }
        Request::Tab { tab } => {
            browser::tab(driver, config.app_id, &tab).await?;
            Ok(json!({"tab":tab}))
        }
        Request::Get { tab, field } => {
            Ok(json!({"field":field,"value":browser::get(driver,config.app_id,&tab,&field).await?}))
        }
        Request::Set { tab, field, value } => {
            ensure!(
                pending.store.is_none(),
                "Save or discard the text patch before editing generic fields"
            );
            let mut change = browser::set(driver, config.app_id, &tab, &field, &value).await?;
            if let Some(i) = pending
                .fields
                .iter()
                .position(|c| c.tab == tab && c.field == field)
            {
                change.before = pending.fields.remove(i).before;
            }
            pending.fields.push(change);
            Ok(json!({"filled":true,"saved":false,"pending_fields":pending.fields.len()}))
        }
        Request::Upload { tab, field, file } => {
            ensure!(
                pending.store.is_none() && pending.fields.is_empty(),
                "Save or discard edits before uploading"
            );
            browser::upload(driver, config.app_id, &tab, &field, &file).await
        }
        Request::Read => Ok(serde_json::to_value(store::read(driver, config).await?)?),
        Request::Pull => {
            ensure!(
                pending.store.is_none() && pending.fields.is_empty(),
                "Save or discard pending edits first"
            );
            store::pull(path, &store::read(driver, config).await?)?;
            Ok(json!({"downloaded":true,"config":path}))
        }
        Request::Plan => {
            let local = store::desired(path, config)?;
            let remote = store::read(driver, config).await?;
            store::validate_pair(&remote, &local)?;
            Ok(
                json!({"changed":remote!=local,"current":remote,"local":local,"pending_save":pending.store.is_some()||!pending.fields.is_empty()}),
            )
        }
        Request::Fill => {
            ensure!(
                pending.fields.is_empty(),
                "Save or discard generic field edits first"
            );
            let target = store::desired(path, config)?;
            if let Some((old, _)) = &pending.store {
                ensure!(
                    old.language == config.language,
                    "Save or discard before switching language"
                );
            }
            let old = store::read(driver, config).await?;
            if old != target {
                store::backup(&old)?;
                store::fill(driver, config, &target).await?;
                pending.store = Some((config.clone(), target));
            }
            Ok(json!({"filled":pending.store.is_some(),"saved":false}))
        }
        Request::Save => {
            if let Some((previous, target)) = &pending.store {
                ensure!(
                    store::desired(path, config)? == *target,
                    "Local texts changed after fill; run fill again"
                );
                store::save(driver, previous, target).await?;
                pending.store = None;
                Ok(json!({"saved":true,"published":false}))
            } else {
                let result = browser::save(driver, config.app_id, &pending.fields).await?;
                pending.fields.clear();
                Ok(result)
            }
        }
        Request::Discard => {
            store::identity(driver, config.app_id).await?;
            driver.refresh().await?;
            *pending = Pending::default();
            Ok(json!({"discarded":true}))
        }
        Request::SelfTest => {
            ensure!(
                pending.store.is_none() && pending.fields.is_empty(),
                "Save or discard edits before self-test"
            );
            store::roundtrip(driver, config).await?;
            Ok(json!({"verified":true,"saved":false}))
        }
        Request::Inspect => {
            store::identity(driver, config.app_id).await?;
            let result=driver.execute("return Array.from(document.querySelectorAll('div.tab[id^=tab_]')).map(e=>({tab:e.id.slice(4),title:e.innerText.trim()}));",vec![]).await?;
            Ok(result.json().clone())
        }
        Request::Quit => Ok(json!({"closed":true})),
    }
}
async fn smoke(driver: &WebDriver, video: bool) -> Result<()> {
    driver.goto("data:text/html,<title>Driver check</title><section id='test'><h2>Required<span class='required_status'><span>*</span></span></h2><input id='public' value=''><input id='password' type='password' value='secret'><input type='hidden' name='sessionid' value='secret'></section>").await?;
    ensure!(
        driver.title().await? == "Driver check",
        "Unexpected browser title"
    );
    let root = driver.find(By::Id("test")).await?;
    let report = driver
        .execute(include_str!("audit.js"), vec![root.to_json()?])
        .await?;
    ensure!(
        report.json()["required"][0]["state"] == "missing",
        "Required audit failed"
    );
    let output = report.json().to_string();
    ensure!(
        !output.contains("secret") && !output.contains("sessionid") && !output.contains("password"),
        "Audit leaked sensitive controls"
    );
    driver.execute("document.body.insertAdjacentHTML('beforeend', '<div id=tab_basic_content><input name=app[name] type=password></div>');",vec![]).await?;
    ensure!(
        templates::field(driver, "name").await.is_err(),
        "Template accepted a changed input type"
    );
    driver.execute("document.querySelector('#tab_basic_content').innerHTML='<input name=app[name]><input name=app[name]>';",vec![]).await?;
    ensure!(
        templates::field(driver, "name").await.is_err(),
        "Template accepted an ambiguous field"
    );
    technical::smoke(driver).await?;
    tags::smoke(driver).await?;
    client_images::smoke(driver).await?;
    description_media::smoke(driver).await?;
    graphical_assets::smoke(driver).await?;
    localization_import::smoke(driver).await?;
    trailers::smoke(driver).await?;
    pending_diff::smoke(driver).await?;
    build_review::smoke(driver).await?;
    leaderboards::smoke(driver).await?;
    curators::smoke(driver).await?;
    events::smoke(driver).await?;
    let recording = if video {
        recording::probe(driver).await?
    } else {
        json!({"requested":false})
    };
    println!(
        "{}",
        json!({"ok":true,"browser":true,"audit_fixture":true,"technical_fixture":true,"tags_fixture":true,"client_images_fixture":true,"description_media_fixture":true,"graphical_assets_fixture":true,"localization_import_fixture":true,"trailers_fixture":true,"pending_diff_fixture":true,"build_review_fixture":true,"leaderboards_fixture":true,"curators_fixture":true,"events_fixture":true,"recording":recording})
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cold_start_opens_only_the_requested_page_from_chrome_new_tabs() {
        for url in [
            "about:blank",
            "data:,",
            "chrome://new-tab-page/",
            "chrome://newtab/",
        ] {
            assert!(needs_store_entry(&Request::Read, url));
            assert!(!needs_store_entry(&Request::Curators, url));
            assert!(!needs_store_entry(&Request::Stats, url));
        }
        assert!(!needs_store_entry(
            &Request::Read,
            "https://partner.steamgames.com/curators/manage/42"
        ));
    }
    #[test]
    fn rejects_unknown_json_fields() {
        assert!(parse_request(r#"{"command":"audit","save":true}"#, true).is_err());
    }
    #[test]
    fn diff_is_read_only_and_publication_commands_are_rejected() {
        assert!(parse_request(r#"{"command":"pending-diff"}"#, true).is_ok());
        assert!(parse_request(r#"{"command":"pending-diff","publish":true}"#, true).is_err());
        for command in [
            "publish",
            "event-publish",
            "prepare-publish",
            "really-publish",
            "revert",
        ] {
            assert!(parse_request(&json!({"command":command}).to_string(), true).is_err());
        }
    }
    #[test]
    fn build_review_requires_all_explicit_request_fields() {
        let mut request = json!({"command":"build-review-submit","definition":{
            "notes":"Example instructions.","features":[],"languages":["English"],"attestations":{
                "tested_on_another_pc":true,"reviewers_can_access_all_content":true,
                "all_listed_features_implemented":true,"all_promised_languages_present":true}}});
        assert!(parse_request(&request.to_string(), true).is_ok());
        request["definition"]["publish"] = json!(true);
        assert!(parse_request(&request.to_string(), true).is_err());
        request["definition"]
            .as_object_mut()
            .unwrap()
            .remove("publish");
        request["definition"]["attestations"]
            .as_object_mut()
            .unwrap()
            .remove("tested_on_another_pc");
        assert!(parse_request(&request.to_string(), true).is_err());
    }
    #[test]
    fn trailer_requests_require_explicit_settings_and_reject_extra_writes() {
        let settings = json!({"name":"Example","category":"1","language":"english","visible":true,"highlighted":true,"all_ages":true});
        let mut request = json!({"command":"trailer-upload","definition":{"file":"/private/trailer.mp4","settings":settings}});
        assert!(parse_request(&request.to_string(), true).is_ok());
        request["definition"]["publish"] = json!(true);
        assert!(parse_request(&request.to_string(), true).is_err());
        request["definition"]
            .as_object_mut()
            .unwrap()
            .remove("publish");
        request["definition"]["settings"]
            .as_object_mut()
            .unwrap()
            .remove("all_ages");
        assert!(parse_request(&request.to_string(), true).is_err());
        assert!(parse_request(r#"{"command":"trailer-delete","trailer_id":"101"}"#, true).is_err());
    }
    #[test]
    fn graphical_asset_requests_require_explicit_assets_and_rules() {
        let mut request = json!({"command":"graphical-asset-upload","assets":[{"slot":"header_capsule","file":"/private/header.png","rules_confirmed":true}]});
        assert!(parse_request(&request.to_string(), true).is_ok());
        request["assets"][0]
            .as_object_mut()
            .unwrap()
            .remove("rules_confirmed");
        assert!(parse_request(&request.to_string(), true).is_err());
        request["assets"][0]["rules_confirmed"] = json!(true);
        request["publish"] = json!(true);
        assert!(parse_request(&request.to_string(), true).is_err());
    }
    #[test]
    fn preserves_unicode_json_values() {
        let r = parse_request(
            r#"{"command":"set","tab":"basic","field":"name:app[name]","value":"Game 🛡️"}"#,
            true,
        )
        .unwrap();
        assert!(matches!(r,Request::Set{value,..}if value=="Game 🛡️"));
    }
}
