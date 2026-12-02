//! MCP is a transport for the existing adapters, with one browser owner.
use crate::{Pending, Request, store, technical};
use anyhow::{Context, Result, ensure};
use rmcp::{
    ErrorData, RoleServer, ServerHandler, ServiceExt,
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, Implementation, ListToolsResult,
        PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool, ToolAnnotations,
    },
    service::RequestContext,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{future::Future, path::PathBuf};
use thirtyfour::WebDriver;
use tokio::sync::{mpsc, oneshot};

#[derive(clap::Args)]
pub struct Options {
    #[arg(long, default_value = "http://127.0.0.1:9515")]
    webdriver: String,
    #[arg(long)]
    profile: Option<PathBuf>,
    /// Record authenticated operations using native Chrome video.
    #[arg(long)]
    video: bool,
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Empty {}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct TabArgs {
    /// Store tab key returned by audit, for example basic or description.
    tab: String,
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct FieldArgs {
    /// Store tab key returned by audit.
    tab: String,
    /// Exact stable field reference returned by fields. Do not invent selectors.
    field: String,
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SetArgs {
    /// Store tab key returned by audit.
    tab: String,
    /// Exact stable field reference returned by fields with template_reviewed true.
    field: String,
    /// Concrete authorized value with the control's JSON type.
    value: Value,
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct StatArgs {
    /// Complete desired stat settings. A plan does not allocate a native record.
    definition: technical::Stat,
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AchievementArgs {
    /// Desired settings. Language maps patch supplied languages and preserve others.
    /// New achievements require English name and description; progress is optional.
    definition: technical::Achievement,
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct StoreArgs {
    /// Optional positive store item ID only when known from the active app's editor.
    item_id: Option<u64>,
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct CuratorQueryArgs {
    /// Omit to read native defaults/current results. Supply all filters to search.
    query: Option<crate::curators::Query>,
    /// Include the full language choices and tag catalog only when needed.
    #[serde(default)]
    include_options: bool,
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct CuratorSendArgs {
    /// Specifically authorized recipients, exact names, copy counts and message.
    definition: crate::curators::Definition,
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ProfileArgs {
    profile: Option<String>,
}
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ProfileSaveArgs {
    profile: String,
    definition: crate::curator_profiles::Profile,
}
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ProfileEditArgs {
    profile: Option<String>,
    section: String,
    changes: Value,
}
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct EvaluateArgs {
    profile: Option<String>,
    snapshots: Vec<crate::curator_profiles::Snapshot>,
    #[serde(default)]
    evidence: Vec<crate::curator_profiles::Evidence>,
    limit: Option<usize>,
    #[serde(default)]
    include_excluded: bool,
}
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ScreenArgs {
    profile: Option<String>,
    query: Option<crate::curators::Query>,
    pages: Option<u32>,
    limit: Option<usize>,
    #[serde(default)]
    evidence: Vec<crate::curator_profiles::Evidence>,
    #[serde(default)]
    include_excluded: bool,
    /// Read public review lists for this many top non-excluded candidates (0..30).
    read_reviews: Option<u32>,
}
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ClassifyArgs {
    /// Classifications to add or replace, keyed by exact curator ID.
    #[serde(default)]
    set: Vec<crate::curator_profiles::Classification>,
    /// Curator IDs whose classification is removed.
    #[serde(default)]
    remove: Vec<String>,
}
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ContactsArgs {
    /// Exact native curator IDs (1..50).
    curator_ids: Vec<String>,
}
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReviewsArgs {
    /// Exact native curator ID from curator-search.
    curator_id: String,
    /// Sampling window in days (7..365, default 28).
    window_days: Option<u32>,
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct MediaPlanArgs {
    definition: crate::description_media::Definition,
}
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct MediaUploadArgs {
    definition: crate::description_media::Definition,
    /// Native conversion wait limit, 60..7200 seconds (default 1800).
    timeout_seconds: Option<u64>,
}

struct Spec {
    tool: Tool,
    decode: fn(&str, Value) -> Result<Request>,
}

fn decode<T: DeserializeOwned>(name: &str, arguments: Value) -> Result<Request> {
    // Deserialize the advertised input type before routing through the shared parser.
    // In particular, callers cannot inject a different command or unknown fields.
    let _: T = serde_json::from_value(arguments.clone())?;
    let mut arguments = arguments
        .as_object()
        .context("Arguments must be an object")?
        .clone();
    arguments.insert("command".into(), name.into());
    crate::parse_request(&Value::Object(arguments).to_string(), true)
}

fn spec<T: DeserializeOwned + JsonSchema + 'static>(
    name: &'static str,
    description: &'static str,
    result_description: &'static str,
    read_only: bool,
) -> Spec {
    let output = json!({
        "type":"object", "additionalProperties":false,
        "properties":{
            "ok":{"type":"boolean"},
            "result":{"type":"object","description":result_description},
            "error":{"type":"string"}
        },
        "required":["ok"],
        "oneOf":[
            {"properties":{"ok":{"const":true}},"required":["result"],"not":{"required":["error"]}},
            {"properties":{"ok":{"const":false}},"required":["error"],"not":{"required":["result"]}}
        ]
    });
    let mut annotations = ToolAnnotations::new().read_only(read_only);
    // Saves can overwrite existing drafts. Local plans and fills also change state.
    annotations.destructive_hint = Some(!read_only);
    annotations.open_world_hint = Some(true);
    Spec {
        tool: Tool::new(name, description, serde_json::Map::new())
            .with_input_schema::<T>()
            .with_raw_output_schema(std::sync::Arc::new(output.as_object().unwrap().clone()))
            .with_annotations(annotations),
        decode: decode::<T>,
    }
}

fn tools() -> Vec<Spec> {
    vec![
        spec::<ProfileArgs>(
            "curator-profile",
            "Read private per-app selection profiles and questionnaire values. No Chrome or network. If no active profile exists, returns a neutral disabled template for setup.",
            "exists, profile_id, definition, available profiles and questions.",
            true,
        ),
        spec::<ProfileSaveArgs>(
            "curator-profile-save",
            "Save and activate a complete private curator selection profile with local backups. Thresholds, genre/language preferences, priority and unknown-data policy are user configurable. Does not contact Steam or send offers.",
            "saved, profile_id, definition, private path/backup and remote_changes:false.",
            false,
        ),
        spec::<ProfileEditArgs>(
            "curator-profile-edit",
            "Edit one section of the active/named private profile with a JSON changes object. Sections: recency, audience, cadence, topics, editorial, language, social, priority or general. Priority uses {order:[all seven criterion keys]}. Preserves other settings. No Chrome or remote writes.",
            "Saved private profile and backup, with all settings preserved except requested changes.",
            false,
        ),
        spec::<EvaluateArgs>(
            "curator-evaluate",
            "Evaluate timestamped supplied candidate snapshots against a private profile without Chrome/network. Attribute supplied evidence. Unknown regularity/quality/language/social activity never becomes a verified match. Keeps a private report; never sends offers.",
            "Ordered results with criterion ratings/reasons, decisions, counts, exclusions and private report path.",
            true,
        ),
        spec::<ScreenArgs>(
            "curator-screen",
            "Read only bounded Curator Connect search pages and apply the private active/named selection profile. Default one page, maximum fifty; default twenty results. Optional read_reviews (0..30) also reads the public review lists of that many top non-excluded candidates as attributed evidence for cadence/editorial rules. Returns a compact shortlist with per-criterion reasons, exclusions, unknown evidence and coverage. No full store audit, social crawling or offer sends.",
            "Ranked shortlist, decisions, missing evidence, exclusion reasons, native page coverage and private report. Does not authorize contact.",
            true,
        ),
        spec::<ReviewsArgs>(
            "curator-reviews",
            "Read one curator's public Steam recommendation list (newest first) without Chrome or the partner session. Returns dates, recommendation types, free-copy disclosures, review texts, per-day/per-week volume and lifetime not-recommended share. Keeps raw pages privately. Never contacts or sends offers.",
            "Compact statistics, up to 30 window review texts and the private copy path.",
            true,
        ),
        spec::<ContactsArgs>(
            "curator-contacts",
            "Read the public About page and linked Steam Community group summary of 1..50 curators without Chrome or the partner session. Returns email addresses the curators published there (with where each was found), their external links and group URL. External websites and social profiles are not crawled. Keeps raw pages privately. Never contacts anyone or sends offers.",
            "Per-curator emails and links, curators without published email, failures and the private copy path.",
            true,
        ),
        spec::<ClassifyArgs>(
            "curator-classify",
            "Read or change this app's private curator classifications: unsuitable (hidden from screening as excluded), disputed (shown separately for a human decision) or suitable, each with a reason and source. Empty arguments read the list. Local only; keeps a backup.",
            "Saved flag, counts by verdict and the complete classification list.",
            false,
        ),
        spec::<crate::curators::AddRequest>(
            "curator-add",
            "Click the native Add to List control for one exact curator on the Curator Connect search page (searching first when it is not visible), optionally set its copies, and verify the unsaved list. Rejects curators with existing offers or already listed. Sends nothing; Send stays separate.",
            "Added row, complete unsaved list, remaining offers and sent:false.",
            false,
        ),
        spec::<crate::curators::MessageRequest>(
            "curator-message",
            "Type the message into the empty native message field for a list built with curator-add, and verify the list and message readback. Never presses Send; sending stays a manual action.",
            "Unchanged list, typed message and sent:false.",
            false,
        ),
        spec::<crate::curators::CopiesRequest>(
            "curator-copies",
            "Change the copies (1..5) of one curator already in the unsaved Curator Connect list through its native quantity select, and verify that only that row changed. Stays on the search page so the list is kept. Sends nothing.",
            "Changed row, complete unsaved list, unchanged message and sent:false.",
            false,
        ),
        spec::<crate::curators::ListRowRequest>(
            "curator-remove",
            "Remove one curator from the unsaved Curator Connect list through the row's native delete handler, and verify that only that row disappeared. Stays on the search page so the list is kept. Sends nothing.",
            "Removed row, remaining unsaved list, unchanged message and sent:false.",
            false,
        ),
        spec::<Empty>(
            "curators",
            "Read Curator Connect's native offer history and limits. Returns offered/remaining copies, derived accepted counts, raw dates and native status text. Does not send, expire or change offers.",
            "offers array, offers_sent, offers_available and explicit coverage. Empty native status is null; messages are not exposed by this page.",
            true,
        ),
        spec::<CuratorQueryArgs>(
            "curator-search",
            "Search/read Curator Connect using reviewed native GET filters and pagination. Omit query for native defaults/current results. Returns exact curator IDs/names and profile data. Set include_options:true only when the full language choices and tag catalog are needed. Never selects or sends offers.",
            "curators, filters, pagination and current unsaved selection/message; optional languages/tag_catalog. A failed search is an error, not an empty list.",
            true,
        ),
        spec::<CuratorSendArgs>(
            "curator-send-plan",
            "Preview specifically authorized Curator Connect recipients, copy counts and message without filling or submitting. Rechecks current offers, quota and exact names/IDs against fresh searches. Review before curator-send.",
            "definition, resolved recipients, current offers and sent:false. Offers grant immediately playable access when sent.",
            true,
        ),
        spec::<CuratorSendArgs>(
            "curator-send",
            "Send the game to specifically authorized curators through the native Curator Connect form. Immediately grants offers for playable review copies and sends the supplied message. Uses private backups, a persistent uncertainty guard, native response and fresh history verification. Implementation/testing alone does not authorize sends. Never retry an uncertain send blindly. No publication.",
            "sent, verified, native acknowledgement, reloaded offers and private backup. Saved message text is not independently exposed by management.",
            false,
        ),
        spec::<Empty>(
            "curators-discard",
            "Inspect current offers and clear a local Curator Connect failure guard after reviewing private backups. Does not revoke licenses, cancel offers or undo sends.",
            "guard_cleared, current offers and rollback limitation.",
            false,
        ),
        spec::<Empty>(
            "audit",
            "Optional full audit of all store tabs using reviewed recipes. Run only when a complete store audit is requested. Other tools validate their own target page and do not require this audit. Read-only; excludes technical schemas.",
            "Store audit with app_id, tabs, missing-field information and manual_actions when applicable.",
            true,
        ),
        spec::<TabArgs>(
            "fields",
            "List fields in one store tab. Use the exact returned stable references for get/set. Unsupported or unreviewed controls cannot be written.",
            "Tab fields including stable references, emptiness, options, control metadata and template_reviewed. Use get for current values.",
            true,
        ),
        spec::<FieldArgs>(
            "get",
            "Read one store field using its exact reference from fields.",
            "field and its current JSON value.",
            true,
        ),
        spec::<Empty>(
            "stats",
            "Read the complete legacy stats configuration draft, including unpublished definitions. This does not read player values.",
            "schema array with full native stat records.",
            true,
        ),
        spec::<Empty>(
            "achievements",
            "Read the complete legacy achievements configuration draft and configured languages, including hidden records. This does not read player unlocks or verify advanced sets.",
            "schema.achievements array and schema.languages with all returned native fields.",
            true,
        ),
        spec::<SetArgs>(
            "set",
            "Fill a specifically authorized reviewed field and verify DOM readback. Makes an unsaved change; call save to persist the draft. Cannot mix with a description patch or schema plan.",
            "filled, saved:false and pending_fields count. This is not evidence of persistence.",
            false,
        ),
        spec::<Empty>(
            "save",
            "Save authorized pending store edits as a draft using private backups and native acknowledgement, then reload and verify. Never publishes. Inspect failures before further writes.",
            "Native draft Save result and verification status. Publication is always excluded.",
            false,
        ),
        spec::<Empty>(
            "discard",
            "Reload the store editor to discard unsaved local store inputs. Cannot undo a saved draft. Finish schema plans with schema-discard instead.",
            "discarded status.",
            false,
        ),
        spec::<Empty>(
            "read",
            "Read title and descriptions for the language in the private app config. Does not save or publish.",
            "Source snapshot with app_id, language, name, short_description and description.",
            true,
        ),
        spec::<Empty>(
            "pull",
            "Back up and download current title/descriptions into the private app config and BBCode file. Overwrites local working text; use before local edits. No remote Save.",
            "downloaded status and private config path.",
            false,
        ),
        spec::<Empty>(
            "plan",
            "Compare private local title/descriptions with the current store draft. Review exact values before fill. No remote write.",
            "changed, current and local snapshots, and pending_save status.",
            true,
        ),
        spec::<Empty>(
            "fill",
            "Fill authorized title/descriptions from the private config and BBCode file after reviewing plan. Creates a private backup and verifies inputs. Call save for persistence; cannot mix with generic field edits.",
            "filled and saved:false. This is not evidence of persistence.",
            false,
        ),
        spec::<StatArgs>(
            "stat-plan",
            "Prepare and preview one authorized stat definition without native allocation or Save. Supply complete applicable settings. Review preview before schema-save. Cannot mix with store edits.",
            "Exact before/after schema plan preview from the existing adapter.",
            false,
        ),
        spec::<AchievementArgs>(
            "achievement-plan",
            "Prepare and preview one authorized achievement without allocation or Save. Supplied language maps patch those languages. A linked progress stat must exist. Review before schema-save.",
            "Exact before/after schema plan preview from the existing adapter.",
            false,
        ),
        spec::<Empty>(
            "schema-save",
            "Save the authorized pending stat/achievement plan to the Steamworks draft, with private backups and reload verification. Creation may allocate native records. Never retry uncertain creation blindly. Never publishes or implements game unlock code.",
            "Schema Save acknowledgement, saved definition and persisted verification from the adapter.",
            false,
        ),
        spec::<Empty>(
            "schema-discard",
            "Drop the local schema plan and unsaved inputs. Inspect current schemas and backups after an uncertain Save first. Does not undo allocated or saved records.",
            "plan_discarded and rollback limitation note.",
            false,
        ),
        spec::<StoreArgs>(
            "store-open",
            "Return to the active app's store editor after schema work. Pending edits must be saved or discarded first. Does not alter remote content.",
            "editor:store and verified app_id.",
            true,
        ),
        spec::<Empty>(
            "pending-diff",
            "Read only the technical Publish page's View Diffs. Requires no pending edits. Never invokes Prepare for Publishing, Revert Changes or publication. Does not cover store text, artwork or pricing.",
            "Technical scope, revisions, exact added/removed/context runs and private snapshot paths.",
            true,
        ),
        spec::<Empty>(
            "description-media",
            "Read the store Description tab's custom media list (Upload Custom Images): asset groups, their languages and converted encodings, plus the store page's language codes. No remote write.",
            "assets (name, reference, images by language), languages, queued count, formats and limits.",
            true,
        ),
        spec::<MediaPlanArgs>(
            "description-media-plan",
            "Check an MP4/WebM localized media group upload without sending it: validates files (<=12 s, one size), rejects languages the group already has, stages private copies named <group>_<language>.<ext> in the native uploader to confirm its group/language recognition, then clears the native queue.",
            "preview (group, reference, files with language labels, sizes, durations) and native_check.",
            false,
        ),
        spec::<MediaUploadArgs>(
            "description-media-upload",
            "Upload authorized localized MP4/WebM versions into one description media group through the native uploader, then verify the full list after reload and the converted videos. Stores media immediately; does not edit description text or publish. Never retry after an uncertain failure.",
            "uploaded, verified_after_reload, reference, languages, per-language converted video checks and private backup path.",
            false,
        ),
        spec::<Empty>(
            "description-media-discard",
            "After inspecting description-media and private backups, clear the local guard left by an uncertain media upload. Does not remove or roll back uploaded media.",
            "discarded flag, current list and rollback limitation note.",
            false,
        ),
    ]
}

struct Job {
    request: Request,
    reply: oneshot::Sender<Result<Value>>,
}

/// The worker owns pending edits and the driver. Dropping a tool future must never
/// cancel a native Save halfway through, or release the browser to another call.
trait Backend: Send + 'static {
    fn execute(&mut self, request: Request) -> impl Future<Output = Result<Value>> + Send;
    fn close(self) -> impl Future<Output = Result<()>> + Send;
}

async fn worker<B: Backend>(
    mut backend: B,
    mut jobs: mpsc::Receiver<Job>,
    mut shutdown: oneshot::Receiver<()>,
) -> Result<()> {
    loop {
        let job = tokio::select! {
            biased;
            _ = &mut shutdown => { jobs.close(); break; }
            job = jobs.recv() => match job { Some(job) => job, None => break },
        };
        if job.reply.is_closed() {
            continue;
        }
        let result = backend.execute(job.request).await;
        let _ = job.reply.send(result);
    }
    // In-flight work above finishes, but queued operations do not start at shutdown.
    while let Some(job) = jobs.recv().await {
        let _ = job
            .reply
            .send(Err(anyhow::anyhow!("MCP session is closing")));
    }
    backend.close().await
}

struct BrowserSession {
    options: Options,
    path: PathBuf,
    app: u32,
    driver: Option<WebDriver>,
    pending: Pending,
}

impl Backend for BrowserSession {
    async fn execute(&mut self, request: Request) -> Result<Value> {
        let config = store::load(&self.path)?;
        ensure!(
            config.app_id == self.app,
            "AppID changed; restart MCP for another app"
        );
        if let Some(result) = crate::local_request(self.app, &request) {
            return result;
        }
        if let Some(result) = crate::local_network_request(self.app, &request).await {
            return result;
        }
        if let Request::CuratorScreen { profile, .. } = &request {
            crate::curator_profiles::load(self.app, profile.as_deref())?;
        }
        if self.driver.is_none() {
            let driver =
                crate::open_driver(&self.options.webdriver, self.options.profile.clone(), false)
                    .await?;
            // Retain ownership even if navigation fails, so cleanup still quits it.
            self.driver = Some(driver);
        }
        crate::execute_recorded(
            self.driver.as_ref().unwrap(),
            &self.path,
            self.app,
            request,
            &mut self.pending,
        )
        .await
    }

    async fn close(self) -> Result<()> {
        if self.pending.store.is_some()
            || !self.pending.fields.is_empty()
            || self.pending.schema.is_some()
        {
            eprintln!(
                "MCP closed with pending local edits. No automatic Save or rollback was performed; inspect drafts before continuing."
            );
        }
        if let Some(driver) = self.driver {
            driver.quit().await?;
        }
        Ok(())
    }
}

#[derive(Clone)]
struct Server {
    jobs: mpsc::Sender<Job>,
}

impl Server {
    async fn call(&self, request: CallToolRequestParams) -> Result<CallToolResult, ErrorData> {
        let spec = tools()
            .into_iter()
            .find(|s| s.tool.name == request.name)
            .ok_or_else(|| ErrorData::invalid_params("Unknown tool", None))?;
        let arguments = Value::Object(request.arguments.unwrap_or_default());
        let request = match (spec.decode)(&request.name, arguments) {
            Ok(request) => request,
            Err(error) => return Ok(tool_result(Err(error.context("Invalid tool arguments")))),
        };
        let (reply, response) = oneshot::channel();
        if self.jobs.send(Job { request, reply }).await.is_err() {
            return Ok(tool_result(Err(anyhow::anyhow!(
                "Browser worker is unavailable"
            ))));
        }
        Ok(tool_result(response.await.unwrap_or_else(|_| {
            Err(anyhow::anyhow!(
                "Browser worker stopped; inspect drafts and private evidence before retrying writes"
            ))
        })))
    }
}

fn tool_result(result: Result<Value>) -> CallToolResult {
    match result {
        Ok(value) => CallToolResult::structured(json!({"ok":true,"result":value})),
        Err(error) => {
            CallToolResult::structured_error(json!({"ok":false,"error":format!("{error:#}")}))
        }
    }
}

impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("steamproject_mcp", env!("CARGO_PKG_VERSION")))
            .with_instructions("Call the tool for the requested page directly; each adapter validates its own page and controls. audit is an optional full store-tab audit, never a startup prerequisite. Use fields/get for store fields, stats/achievements for schemas, and curators/curator-search for Curator Connect. One active app and one browser session; all operations are serialized. Sign-in is manual. Use only specifically authorized concrete content. set/fill are unsaved; save/schema-save save drafts with existing backups and reload checks. Curator sends immediately grant review-copy offers and require authorized recipients, quantities and message. Inspect uncertain failures before retrying writes. Publication is prohibited and has no tool. Tool results contain private app data; keep it outside the repository. Disconnect never saves automatically; in-flight operations finish before browser cleanup.")
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        tools()
            .into_iter()
            .find(|s| s.tool.name == name)
            .map(|s| s.tool)
    }

    async fn list_tools(
        &self,
        request: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        if request.and_then(|p| p.cursor).is_some() {
            return Err(ErrorData::invalid_params(
                "This tool list has no continuation cursor",
                None,
            ));
        }
        Ok(ListToolsResult::with_all_items(
            tools().into_iter().map(|s| s.tool).collect(),
        ))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        self.call(request).await.map(Into::into)
    }
}

pub async fn run(options: Options, path: PathBuf, config: store::Store) -> Result<()> {
    let capture_dir = crate::recording::init(options.video)?;
    eprintln!(
        "MCP stdio ready; private recording: {}. Browser tools open only their target page; profile tools stay local. Sign in manually if required.",
        capture_dir.display()
    );
    let (jobs, receiver) = mpsc::channel(32);
    let (shutdown, stop) = oneshot::channel();
    let task = tokio::spawn(worker(
        BrowserSession {
            options,
            path,
            app: config.app_id,
            driver: None,
            pending: Pending::default(),
        },
        receiver,
        stop,
    ));
    let result = async {
        let server = Server { jobs }.serve(rmcp::transport::stdio()).await?;
        let cancellation = server.cancellation_token();
        let waiting = server.waiting();
        tokio::pin!(waiting);
        tokio::select! {
            result = &mut waiting => { result?; }
            _ = tokio::signal::ctrl_c() => { cancellation.cancel(); waiting.await?; }
        }
        Ok::<_, anyhow::Error>(())
    }
    .await;
    let _ = shutdown.send(());
    let cleanup = task.await.context("Browser worker panicked")?;
    result?;
    cleanup
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(name: &str, arguments: Value) -> CallToolRequestParams {
        CallToolRequestParams::new(name.to_string())
            .with_arguments(arguments.as_object().unwrap().clone())
    }

    struct Fake {
        events: mpsc::UnboundedSender<String>,
        save_gate: Option<oneshot::Receiver<()>>,
        fail_audit: bool,
    }

    impl Backend for Fake {
        async fn execute(&mut self, request: Request) -> Result<Value> {
            let name = serde_json::to_value(&request)?["command"]
                .as_str()
                .unwrap()
                .to_string();
            self.events.send(format!("start:{name}"))?;
            if matches!(request, Request::Save)
                && let Some(gate) = self.save_gate.take()
            {
                gate.await?;
            }
            if matches!(request, Request::Stats)
                || (matches!(request, Request::Audit) && self.fail_audit)
            {
                self.fail_audit = false;
                anyhow::bail!("Synthetic adapter rejection");
            }
            self.events.send(format!("end:{name}"))?;
            Ok(json!({"command":name}))
        }

        async fn close(self) -> Result<()> {
            self.events.send("closed".into())?;
            Ok(())
        }
    }

    #[test]
    fn advertised_inputs_are_strict_and_route_to_existing_commands() {
        let tools = tools();
        let names: std::collections::BTreeSet<_> =
            tools.iter().map(|s| s.tool.name.as_ref()).collect();
        assert_eq!(names.len(), tools.len());
        assert!(
            !names
                .iter()
                .any(|name| name.contains("publish") || name.contains("delete"))
        );
        for spec in &tools {
            assert!(
                spec.tool
                    .description
                    .as_ref()
                    .is_some_and(|s| !s.is_empty())
            );
            assert_eq!(spec.tool.input_schema["additionalProperties"], false);
            assert_eq!(spec.tool.output_schema.as_ref().unwrap()["type"], "object");
            let name = spec.tool.name.as_ref();
            let args = match name {
                "curator-profile-save" => {
                    json!({"profile":"example","definition":crate::curator_profiles::Profile::blank()})
                }
                "curator-profile-edit" => {
                    json!({"section":"audience","changes":{"minimum_followers":0}})
                }
                "curator-evaluate" => json!({"snapshots":[]}),
                "curator-reviews" => json!({"curator_id":"101"}),
                "curator-contacts" => json!({"curator_ids":["101"]}),
                "curator-add" => json!({"curator_id":"101","expected_name":"Example Reviewer"}),
                "curator-message" => json!({"message":"Please consider this example game."}),
                "curator-copies" => {
                    json!({"curator_id":"101","expected_name":"Example Reviewer","copies":2})
                }
                "curator-remove" => json!({"curator_id":"101","expected_name":"Example Reviewer"}),
                "fields" => json!({"tab":"basic"}),
                "description-media-plan" | "description-media-upload" => {
                    json!({"definition":{"group":"example_clip","files":[{"language":"german","file":"/private/example_clip_de.mp4"}]}})
                }
                "get" => json!({"tab":"basic","field":"name:app[name]"}),
                "set" => json!({"tab":"basic","field":"name:app[name]","value":"Example Game"}),
                "curator-send-plan" | "curator-send" => {
                    json!({"definition":{"recipients":[{"curator_id":"101","expected_name":"Example Reviewer","copies":1}],"message":"Please consider this example game."}})
                }
                "stat-plan" => {
                    json!({"definition":{"api_name":"EXAMPLE_COUNT","type":"INT","display_name":"Example count","min":0,"max":100}})
                }
                "achievement-plan" => {
                    json!({"definition":{"api_name":"EXAMPLE_MILESTONE","display_name":{"english":"Example milestone"},"description":{"english":"Complete the example milestone."}}})
                }
                _ => json!({}),
            };
            let decoded = (spec.decode)(name, args.clone()).unwrap();
            assert_eq!(serde_json::to_value(decoded).unwrap()["command"], name);
            let mut injected = args;
            injected["command"] = "quit".into();
            assert!((spec.decode)(name, injected).is_err());
        }
        assert!(decode::<FieldArgs>("get", json!({"tab":"basic","field":17})).is_err());
        assert!(decode::<SetArgs>("set", json!({"tab":"basic","field":"name:app[name]"})).is_err());
        assert!(decode::<Empty>("audit", Value::Null).is_err());
        assert!(decode::<StatArgs>("stat-plan", json!({"definition":{"api_name":"EXAMPLE","type":"INT","display_name":"Example","unknown":true}})).is_err());
    }

    #[tokio::test]
    async fn sdk_client_discovers_and_calls_tools_and_recovers_from_errors() -> Result<()> {
        let (events, mut seen) = mpsc::unbounded_channel();
        let (jobs, receiver) = mpsc::channel(32);
        let (shutdown, stop) = oneshot::channel();
        let task = tokio::spawn(worker(
            Fake {
                events,
                save_gate: None,
                fail_audit: false,
            },
            receiver,
            stop,
        ));
        let (client_io, server_io) = tokio::io::duplex(65536);
        let serving = tokio::spawn(async { Server { jobs }.serve(server_io).await });
        let mut client = ().serve(client_io).await?;
        let server = serving.await??;
        assert!(client.peer_info().unwrap().capabilities.tools.is_some());
        let discovered = client.list_all_tools().await?;
        assert_eq!(discovered.len(), tools().len());
        let call = |name, args| client.call_tool(params(name, args));
        let direct = call("curators", json!({})).await?;
        assert_eq!(direct.is_error, Some(false));
        assert_eq!(seen.recv().await.unwrap(), "start:curators");
        assert_eq!(seen.recv().await.unwrap(), "end:curators");
        let audit = call("audit", json!({})).await?;
        assert_eq!(audit.is_error, Some(false));
        assert_eq!(
            audit.structured_content.unwrap()["result"]["command"],
            "audit"
        );
        assert_eq!(seen.recv().await.unwrap(), "start:audit");
        assert_eq!(seen.recv().await.unwrap(), "end:audit");
        let invalid = call("get", json!({"tab":"basic","field":17})).await?;
        assert_eq!(invalid.is_error, Some(true));
        assert!(seen.try_recv().is_err());
        let get = call("get", json!({"tab":"basic","field":"name:app[name]"})).await?;
        assert_eq!(get.structured_content.unwrap()["result"]["command"], "get");
        let failure = call("stats", json!({})).await?;
        assert_eq!(failure.is_error, Some(true));
        assert!(
            failure.structured_content.unwrap()["error"]
                .as_str()
                .unwrap()
                .contains("Synthetic adapter rejection")
        );
        assert_eq!(call("achievements", json!({})).await?.is_error, Some(false));
        assert!(call("publish", json!({})).await.is_err());
        client.close().await?;
        server.waiting().await?;
        let _ = shutdown.send(());
        task.await??;
        Ok(())
    }

    #[tokio::test]
    async fn cancellation_preserves_serial_execution_and_shutdown_finishes_save() -> Result<()> {
        let (events, mut seen) = mpsc::unbounded_channel();
        let (gate, save_gate) = oneshot::channel();
        let (jobs, receiver) = mpsc::channel(32);
        let (shutdown, stop) = oneshot::channel();
        let task = tokio::spawn(worker(
            Fake {
                events,
                save_gate: Some(save_gate),
                fail_audit: true,
            },
            receiver,
            stop,
        ));
        let server = Server { jobs };
        assert_eq!(
            server.call(params("audit", json!({}))).await?.is_error,
            Some(true)
        );
        assert_eq!(
            server
                .call(params("achievements", json!({})))
                .await?
                .is_error,
            Some(false)
        );
        assert_eq!(
            server.call(params("audit", json!({}))).await?.is_error,
            Some(false)
        );
        while seen.try_recv().is_ok() {}
        let s = server.clone();
        let save = tokio::spawn(async move { s.call(params("save", json!({}))).await });
        assert_eq!(seen.recv().await.unwrap(), "start:save");
        save.abort();
        let _ = save.await;
        let (reply, response) = oneshot::channel();
        server
            .jobs
            .send(Job {
                request: Request::Achievements,
                reply,
            })
            .await?;
        assert!(seen.try_recv().is_err());
        // Disconnect while Save is in flight. The queued read must never start.
        shutdown.send(()).unwrap();
        assert!(!task.is_finished());
        gate.send(()).unwrap();
        task.await??;
        assert!(response.await?.unwrap_err().to_string().contains("closing"));
        assert_eq!(seen.recv().await.unwrap(), "end:save");
        assert_eq!(seen.recv().await.unwrap(), "closed");
        assert!(seen.try_recv().is_err());
        Ok(())
    }

    #[tokio::test]
    async fn cancelled_save_finishes_before_the_next_browser_operation() -> Result<()> {
        let (events, mut seen) = mpsc::unbounded_channel();
        let (gate, save_gate) = oneshot::channel();
        let (jobs, receiver) = mpsc::channel(32);
        let (shutdown, stop) = oneshot::channel();
        let task = tokio::spawn(worker(
            Fake {
                events,
                save_gate: Some(save_gate),
                fail_audit: false,
            },
            receiver,
            stop,
        ));
        let server = Server { jobs };
        server.call(params("audit", json!({}))).await?;
        while seen.try_recv().is_ok() {}
        let s = server.clone();
        let save = tokio::spawn(async move { s.call(params("save", json!({}))).await });
        assert_eq!(seen.recv().await.unwrap(), "start:save");
        save.abort();
        let _ = save.await;
        let (reply, response) = oneshot::channel();
        server
            .jobs
            .send(Job {
                request: Request::Achievements,
                reply,
            })
            .await?;
        assert!(seen.try_recv().is_err());
        gate.send(()).unwrap();
        assert_eq!(response.await??["command"], "achievements");
        assert_eq!(seen.recv().await.unwrap(), "end:save");
        assert_eq!(seen.recv().await.unwrap(), "start:achievements");
        assert_eq!(seen.recv().await.unwrap(), "end:achievements");
        let _ = shutdown.send(());
        task.await??;
        assert_eq!(seen.recv().await.unwrap(), "closed");
        Ok(())
    }
}
