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
starts ChromeDriver before the server. The first `audit` call opens Chrome using
the existing persistent private profile. Sign in manually, complete Steam Guard
and open Edit Store Page. An audit during sign-in can fail; retry it after the
editor is ready. Login/Steam Guard pages are excluded from screenshots/video.
Every other tool is blocked until an audit succeeds. A failed subsequent audit
requires another successful audit before other tools can run.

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

Use the stable `field` reference returned by `fields`, with `template_reviewed`
true for writes. `value` must match the native control type. Unsupported widgets
remain unsupported. Tab keys come from audit, for example `basic`/`description`.
Text reads and edits use the language in the private config; the existing adapters
validate language and page identity.

`Stat` and `Achievement` use the same definitions as the JSON interface; see the
[README](../README.md#stats-and-achievements) for full settings and synthetic
examples. Their nested JSON schemas are included in `tools/list`. A stat requires
`api_name`, `type`, `display_name`, and the complete desired applicable settings.
Achievement definitions include `api_name`, localized `display_name`/`description`
maps, `permission`, `hidden` and optional `progress` (`stat`, `min`, `max`). Language
maps patch supplied languages and preserve others. A new achievement needs English
name and description. A linked progress stat must already exist.

## Draft workflow and safety

Start with `audit`, then `fields`/`get` or the complete `stats`/`achievements` reads.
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

Adapter failures, invalid arguments and missing initial audit produce
`isError: true` with structured/text content:

```json
{"ok": false, "error": "Call audit successfully before other tools"}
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
./run.sh --headless
cargo package --list --allow-dirty
```

The SDK client tests cover negotiation, discovery, successful adapter dispatch,
strict input routing, errors, audit gating, serialization, cancellation and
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
