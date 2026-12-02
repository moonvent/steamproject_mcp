# Local MCP server

`steamproject_mcp mcp` serves MCP over stdio using the official
[Rust SDK](https://github.com/modelcontextprotocol/rust-sdk) (`rmcp` 3.12).
It follows the [MCP server workflow](https://modelcontextprotocol.io/docs/develop/build-server).
JSON Lines and interactive commands remain available through `open` and `run.sh`.

## Startup and ownership

Build with `cargo build` before connecting a client so its startup timeout does not
include the initial compilation. Install a ChromeDriver matching your Chrome.
The repository wrapper starts a private localhost ChromeDriver and cleans up that
process on exit:

```bash
./run.sh mcp --app YOUR_APP_ID --video
```

Configure this as a stdio child process in your MCP client; entering ordinary JSON
Lines in this mode does not invoke tools. Replace the placeholder with the actual
numeric AppID only in private configuration. Global `--config` and `--app` options
have the same behavior as the existing CLI, including an AppID mismatch rejection.
With neither option, the private `active-app` selects the config.

The compiled binary can also connect to an independently managed ChromeDriver:

```bash
./target/debug/steamproject_mcp --app YOUR_APP_ID mcp \
  --webdriver http://127.0.0.1:9515 --video
```

`mcp` accepts `--webdriver`, `--profile` and `--video`. It intentionally has no
headless fixture flag; `./run.sh --headless` runs the offline browser fixtures.
Keep WebDriver local. The binary does not stop an independently managed driver.
The wrapper manages only its own driver process.

Initialization and `tools/list` do not open Chrome or contact Steam. They do load
the private app configuration and initialize the private journal. The wrapper
starts ChromeDriver before the server. The first browser tool opens Chrome using the
existing persistent private profile and goes directly to its target page. Store
field operations open the store editor; adapters such as stats and Curator Connect
navigate to their own pages. Private profile/questionnaire/evaluation tools do not open Chrome or contact Steam.
There is no automatic tour of store tabs and no audit
gate. Sign in manually if needed and retry the requested operation. Login/Steam
Guard pages are excluded from screenshots/video. The optional `audit` command
visits all store tabs only when a complete audit is explicitly requested.

There is one fixed AppID, browser and pending-edit state for the server lifetime.
Changing the config AppID is rejected before operations; start another server to
switch apps. Close any older utility normally after finishing its pending edits
before connecting a client to the same profile. Never remove live profile locks
or run two utilities against the profile. Discovery does not establish ownership
of an already-running utility, and MCP cannot attach to that utility.

## Tools and arguments

`tools/list` advertises descriptions, JSON input/output schemas and annotations.
Arguments are objects; no-argument tools accept `{}`. Unknown argument keys and
wrong JSON types are rejected before browser work. There is no arbitrary command,
JavaScript, selector, shell, deletion or publication tool.

All successful tool results contain the following `structuredContent`, also
mirrored as a JSON text content block for clients that consume text:

```json
{"ok": true, "result": {"adapter_specific": "data"}}
```

The `result` object is the existing adapter response, without truncation or
renaming. Each advertised output schema describes that tool's response. Native
schema arrays and missing/null fields are preserved as returned by the adapter.
Responses can contain private store text, technical records and artifact paths;
keep these outside the repository.

| Tool | Arguments | Result inside `result` |
| --- | --- | --- |
| `curator-profile` | Optional `profile` | Private profile and structured questionnaire; no browser. |
| `curator-profile-save` | `profile`, complete `definition` | Validate, back up, save and select a private profile; no remote writes. |
| `curator-profile-edit` | Optional `profile`, `section`, `changes` | Patch one criterion or priority/general settings only. |
| `curator-evaluate` | `snapshots`, optional `profile`, `evidence`, `limit`, `include_excluded` | Offline attributed evaluation and private report. |
| `curator-screen` | Optional `profile`, `query`, `pages`, `limit`, `evidence`, `include_excluded`, `read_reviews` | Bounded native search and ranked shortlist with reasons/coverage; `read_reviews` (0..30) adds public review lists of the top candidates. |
| `curator-classify` | Optional `set` (classifications), `remove` (IDs) | Private per-app unsuitable/disputed/suitable list applied by screening; empty arguments read it. |
| `curator-add` | `curator_id`, `expected_name`, optional `copies`, `search` | Native Add to List for one curator with list readback; sends nothing. |
| `curator-copies` | `curator_id`, `expected_name`, `copies` | Changes one listed row's copies (1..5) in the unsaved list; verifies only that row changed; sends nothing. |
| `curator-remove` | `curator_id`, `expected_name` | Removes one row from the unsaved list through its native delete handler; verifies the rest; sends nothing. |
| `curator-message` | `message` | Types the message into the empty native field of a list built with `curator-add`; verifies readback; never sends. |
| `curator-reviews` | `curator_id`, optional `window_days` | One curator's public recommendation list: dates, types, disclosures, texts, volume and lifetime negative share; no browser. |
| `curator-contacts` | `curator_ids` (1..50) | Emails curators published on their About page or community group summary, with where each was found, plus their external links; no browser, never contacts anyone. |
| `curators` | `{}` | Native offer history, counters, exact quantities and raw status/date text. |
| `curator-search` | Optional complete `query`, `include_options: bool` | Native paged curator search, effective filters and filter choices. |
| `curator-send-plan` | `definition: CuratorDefinition` | Exact recipients/message preview without filling or submission. |
| `curator-send` | `definition: CuratorDefinition` | Immediate authorized review-copy offers, private backups and fresh history verification. |
| `curators-discard` | `{}` | Inspect history and clear local uncertainty; cannot undo a send. |
| `audit` | `{}` | Store tab audit, gaps and applicable manual actions; does not include technical schemas. |
| `fields` | `tab: string` | Stable references, emptiness, options, control metadata and recipe review status; use `get` for values. |
| `get` | `tab: string`, `field: string` | `field` and current JSON `value`. |
| `stats` | `{}` | Complete native draft records in `schema` (array). |
| `achievements` | `{}` | Complete native records in `schema.achievements`, configured languages in `schema.languages`. |
| `set` | `tab: string`, `field: string`, `value: JSON` | `filled`, `saved: false`, `pending_fields`. |
| `save` | `{}` | Existing native store draft Save and reload verification result; never publication. |
| `discard` | `{}` | `discarded`; reloads unsaved store inputs, cannot undo a saved draft. |
| `read` | `{}` | `app_id`, `language`, `name`, `short_description`, `description`. |
| `pull` | `{}` | `downloaded`, private `config` path; backs up and overwrites local working text. |
| `plan` | `{}` | `changed`, `current`, `local`, `pending_save`. |
| `fill` | `{}` | `filled`, `saved: false`; uses private local config/BBCode. |
| `stat-plan` | `definition: Stat` | Existing full-schema plan preview; no native allocation. |
| `achievement-plan` | `definition: Achievement` | Existing full-schema plan preview; no native allocation. |
| `schema-save` | `{}` | Native schema draft Save and persisted-value verification. |
| `schema-discard` | `{}` | `plan_discarded` and rollback limitation note. |
| `store-open` | Optional `item_id: positive integer` | `editor: "store"`, verified `app_id`; normally omit `item_id`. |
| `pending-diff` | `{}` | Technical-scope revisions, exact change/context runs and private artifact paths. |
| `description-media` | `{}` | Description media groups with languages and converted encodings; store page language codes. |
| `description-media-plan` | `definition: {group, files:[{language, file}]}` | Validated preview; files staged in the native uploader and cleared; nothing sent. |
| `description-media-upload` | `definition`, optional `timeout_seconds` | Native upload of new language versions, list and converted-video verification after reload, private backup path. |
| `description-media-discard` | `{}` | Clears the local uncertainty guard only; uploaded media stays. |

Use the stable `field` reference returned by `fields`, with `template_reviewed`
true for writes. `value` must match the native control type. Unsupported widgets
remain unsupported. Use the documented tab key, for example `basic` or
`description`; a full audit is not needed to select the relevant tab.
Text reads and edits use the language in the private config; the existing adapters
validate language and page identity.

`Stat` and `Achievement` use the same definitions as the JSON interface; see the
[stats and achievements](stats-achievements.md) for full settings and synthetic
examples. Their nested JSON schemas are included in `tools/list`. A stat requires
`api_name`, `type`, `display_name`, and the complete desired applicable settings.
Achievement definitions include `api_name`, localized `display_name`/`description`
maps, `permission`, `hidden` and optional `progress` (`stat`, `min`, `max`). Language
maps patch supplied languages and preserve others. A new achievement needs English
name and description. A linked progress stat must already exist.

Private configurable profiles, questionnaire and evidence-aware ranking are
documented in [selection profiles](curator-profiles.md).

Curator definitions and complete filters are documented in the
[Curator Connect workflow](curator-workflow.md). Sending immediately grants playable
review-copy offers and requires specifically authorized recipients, quantities
and message. It is not a store draft Save; no extra `save` is needed. A request
to implement/test the adapter does not authorize live sends. The persistent
uncertainty guard blocks retries after errors or lost responses. Native offer
quantities/history are verified after reload; management does not expose saved
message text. Live send acceptance remains pending authorized content.

## Draft workflow and safety

Start with `fields`/`get` for the relevant store tab, or call the requested
adapter directly, such as `stats`, `achievements` or `curators`. Each operation
validates its own page. Use `audit` only for an explicitly requested full store audit.
Only enter specifically authorized, concrete values; never infer gameplay,
contact details, hardware requirements or language support from empty inputs.

For generic fields, use `set`, inspect readback and call `save`. For description
patches, `pull` backs up/downloads current source text; edit separate private local
working files, review `plan`, then `fill` and `save`. Do not mix generic field
edits with description patches. DOM input readback is not draft persistence.

For technical definitions, review `stat-plan` or `achievement-plan`, then use
`schema-save`. One plan at a time; do not mix it with pending store edits. Use
`schema-discard` for a schema plan and `store-open` to return to the store editor.
Discard does not undo server records already allocated or saved. The utility does
not implement game code or verify player unlocks.

The existing dispatcher is shared by MCP and JSON Lines, including private
backups, reviewed recipes, AppID, destination and control validation, mutation
guards, acknowledgement and reload checks. Screenshots/journals stay enabled;
video is optional. A schema drift error stops that operation. A failed request is
never an empty list, a successful Save or permission to retry uncertain creation.
Inspect current state and private backups before any further write after failure.
Other adapter workflows remain available through JSON Lines; this initial MCP
surface deliberately exposes only the tools listed above. Use the relevant
existing recovery commands through a fresh JSON session if a persistent guard
belongs to an adapter outside this MCP surface.

`pending-diff` only invokes the reviewed read-only technical View Diffs handler.
It does not inspect store text, artwork, trailers or pricing and does not invoke
publication controls. Publication is prohibited for the assistant and utility.

## Concurrency, cancellation and errors

MCP clients may issue concurrent requests. A bounded queue feeds one browser
worker, which owns both the driver and pending edits. Accepted operations execute
sequentially. Parallel requests have no guaranteed business ordering; await each
response before sending dependent steps such as `set` then `save`.

Cancelling a queued request can skip it. Once an operation starts, cancellation
does not interrupt its native calls, backups or verification. It finishes before
another operation runs, even if the client no longer receives its result. On
disconnect or handled Ctrl-C, an active operation finishes, queued work is rejected
and the owned browser closes. No automatic Save or rollback runs at shutdown.
Unsaved input may be lost; save/discard explicitly before disconnecting. Forceful
process termination can still interrupt work, so inspect drafts/evidence afterward.
Never infer a failed or absent client response means a remote mutation did not occur.

Adapter failures and invalid arguments produce
`isError: true` with structured/text content:

```json
{"ok": false, "error": "Invalid tool arguments: missing field `tab`"}
```

Unknown tools, invalid pagination cursors and malformed MCP requests produce
protocol errors. Operation errors do not terminate the protocol connection.
Service logs, startup diagnostics, Cargo output and driver logs never go to
protocol stdout. ChromeDriver logs and operation evidence stay private.

## Validation

```bash
cargo test
cargo clippy -- -D warnings
cargo build
python3 tools/test_mcp_stdio.py
python3 tools/test_curator_profiles_cli.py
./run.sh --headless
cargo package --list --allow-dirty
```

The SDK client tests cover negotiation, discovery, successful adapter dispatch,
strict input routing, errors, direct dispatch without a full audit, serialization, cancellation and
shutdown. A fake backend checks concurrency without touching Steam. The subprocess
test checks the actual binary's stdio, legacy client negotiation, schemas, input
errors, lazy browser creation, a refused WebDriver connection and EOF cleanup.
It uses isolated synthetic private state and never launches Chrome or contacts
Steam. The existing headless suite exercises the reviewed browser adapters with
offline fixtures. These checks do not establish live MCP Save acceptance; do not
perform live writes merely to test the transport.

A separately authorized live test passed the reviewed short-description workflow
through MCP: read and privately back up the original source, set a temporary
marker, save the draft, verify after reload, then restore the exact original with
another set/save and verify after reload. Both native Saves acknowledged success;
the complete final source snapshot matched the original exactly. No publication
occurred. Evidence remains private. This acceptance covers this store text
workflow; schema mutations and uploads require their own authorized acceptance.
