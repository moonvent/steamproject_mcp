# Project memory: steamproject_mcp

Latest maintenance (2026-12-02, description media): new `description-media`,
`description-media-plan`, `description-media-upload` and
`description-media-discard` (JSON Lines and MCP; MCP now exposes 39 tools) add
localized MP4/WebM versions to a Description tab media group through the native
"Upload Custom Images" uploader. Code: src/description_media.rs/.js, fixture
src/description_media_fixture.js, recipe `[description_media]`. The uploader is
React state: the hidden file input is portaled to <body>, a DOM node may hold the
stale alternate fiber, and each language dropdown nests a component repeating its
props; the adapter handles all three. Native language labels differ from the
description language select ("Chinese - Simplified" vs "Simplified Chinese"), so
recognition is checked by native ELanguage ID from a reviewed table. First live
acceptance: an authorized 28-language upload into an existing group, verified
after reload and by converted-video probes. See docs/description-media.md.

Latest maintenance (2026-12-02, public review lists): `curator-screen` accepts
`read_reviews` (0..30) to read public Steam recommendation lists of the top
candidates as attributed evidence; new `curator-reviews` reads one curator (MCP
now exposes 29 tools). Editorial gained `daily_volume` and `negative_share`
rules with mode off/penalize/exclude. Older profiles load with both rules off.
See docs/curator-profiles.md. No curator messages or offers were sent.
Later the same day: `curator-contacts` (1..50 IDs) reads public About pages and
community group summaries for published curator emails, no browser. Search
accepts Steam's omission of curators that already have the game
(`hidden_existing_offers`) and can leave an unreadable results page;
`curator-message` types a message for an Add to List list without sending;
`curator-copies` / `curator-remove` edit one row of that list. MCP
exposes 33 tools.
First live outreach: list built with curator-add, message typed with
curator-message, Send pressed manually by the user, history verified afterwards.
See the AGENTS.md section "Curator outreach: lessons from the first live run".
README was restructured as a short MCP-first overview (tool table, install,
client setup, safety model); detailed sections moved verbatim to
docs/store-editing.md, stats-achievements.md, localization.md, trailers.md,
artwork.md and review-and-diff.md, with leaderboard/event summaries prepended to
their workflow docs. Older notes saying "see README" now refer to those files.
Same day: `curator-classify` (private unsuitable/disputed/suitable list applied
by screening) and `curator-add` (native Add to List with readback, no send); MCP
exposes 31 tools. Searches keep a nonempty list when it reads back unchanged.
Paging regex accepts Steam's space-padded numbers. Social with no observations
is unknown, not weak. Live: one row added and kept across a search; no Send.

Latest maintenance (2026-11-30, selection profiles): Added a private per-app/user
curator questionnaire, single-section edits and evidence-aware ranking. MCP now
exposes 28 tools. `./run.sh curator-profile wizard` works without Chrome; use
`--section` to edit one criterion. Local MCP profile/evaluation calls also avoid
browser creation. `curator-screen` checks only bounded requested search pages.
See docs/curator-profiles.md. User-specific thresholds, genres and confirmed
game languages remain private. Unknown quality/regularity/language/social facts
are explicit; no curator messages or game offers were sent.


Latest maintenance (2026-11-30): Curator Connect adds five JSON/MCP commands for
native offer history, filtered search, send previews, authorized review-copy sends
and uncertainty recovery. MCP now exposes 23 tools. See docs/curator-workflow.md.
Per the user's explicit preference, full store audits are no longer startup
prerequisites. Call the requested adapter directly; it validates its own target
page and controls. `audit` is optional and runs only when a complete store-tab
audit is requested. JSON agent sessions also start blank and navigate on their
first command. Older notes describing mandatory MCP audit gating are superseded.


Latest maintenance (2026-11-27): MCP stdio is implemented with official `rmcp`.
See `docs/mcp-workflow.md` for the 18 core tools, connection configuration, result
formats and acceptance limits. JSON Lines remains available for all adapters.
An explicitly authorized live short-description edit, draft Save, readback and
exact restoration have passed through MCP. No publication occurred. Private
evidence and current session status remain in the private continuation note.

Latest maintenance (2026-11-18): `event-open` accepts an optional saved event ID;
`event-fill` waits for visual-editor readiness instead of a fixed rendering delay.
Every graphical-asset step verifies AppID, page identity and Save destination.
Codex translations explicitly default to `gpt-6.1-terra` with `medium` effort;
`low` is also supported. Account-specific state and current browser ownership
are recorded only in the private continuation note. Older entries below describe
the acceptance state at their respective checkpoints.

Event source recipes were refreshed on 2026-11-11 after reviewing native method
changes. All six differences were minified identifier renames only; exact source
checks remain enabled. The offline event fixture uses the updated visibility enum
identifier. Authenticated event reads and the isolated headless fixture passed.
Authorized live event localization import subsequently passed native draft Save,
complete reload verification and comparison with a fresh export. No publication
was performed. Private continuation notes contain the source and backup paths.

Updated: 2026-11-30. Read `AGENTS.md` and this file when resuming the project.
Use English exclusively in repository files, source code, comments, documentation,
commit messages, and GitHub content. Account-specific translations belong in
private storage outside the repository.

## Objective and agreed constraints

The user explicitly prohibits publication by either the assistant or the utility,
including in response to a future publication request. Only read-only inspection
of the pre-publication diff may be automated; publication belongs to the user.
The demonstrated technical diff workflow is now implemented as pending-diff;
store-page and other diff scopes remain outside its coverage.

The user's instruction to "record an action" means learn and preserve its
procedure for later execution by the assistant, including a reviewed automation
adapter where needed. It does not mean merely save a video or inspect the final
state. See AGENTS.md, "Learning demonstrated actions", for capture and acceptance
requirements. Manual demonstrations require continuous recording; --video alone
records only utility operations.

Build a distributable Rust utility for auditing and editing Steamworks store pages
through a browser. An assistant should inspect tabs, report missing information,
and fill specific user-approved game details. Keep the project independent of any
partner account, game, or workstation.

- Use explicit TOML recipes for pages, tabs, selectors, types, names/IDs, uniqueness,
  language selection, and save verification.
- Validate recipes before reading or editing. On genuine schema drift, stop and
  propose a correction instead of guessing another selector.
- Use visible Chrome, a journal, and before/after/error screenshots.
- Optional native Chrome video starts after sign-in; never capture login or Steam
  Guard pages. Audio is disabled.
- Keep account data, game text, profiles, reports, recordings, and backups outside
  the source tree. Never publish a store page automatically.

## Current state

Rust CLI version 0.3.0, with MCP stdio, interactive and JSON Lines interfaces; no GUI.
MIT licensed, with an explicit Cargo package allowlist.

GitHub: `https://github.com/moonvent/steamproject_mcp`, branch `main`.
Remote `origin`: `git@github.com:moonvent/steamproject_mcp.git`.
The initial GitHub MIT-license commit was merged into local history without
rewriting it. Historical files were checked for private data before pushing.
The project has not been published to crates.io.

Implemented:

- ChromeDriver/Chrome launch with a dedicated persistent browser profile.
- Audits of all nine store editor tabs using Steamworks required-status markers,
  asset counters, and empty-field reports. Optional empty fields are not blockers.
- Read, pull, compare, and fill the base title and descriptions for a selected
  language. Full descriptions use Steam BBCode and the native React plain editor.
- Generic reviewed text, textarea, select, checkbox, and radio controls.
- Draft Save through the native button, followed by reload and readback.
  Authorized text, support-contact, and system-requirement drafts have been saved
  and verified. No store publication was performed.
- Private backups, screenshots, JSONL journals, and an HTML operation timeline.
- `export-localization`: native Localization → JSON → All Languages download into
  `apps/<app-id>/localization/<timestamp>/`, with control and JSON validation.
  Verified by a live download without Save. Localization import now has a reviewed adapter for completed translation jobs.
- Native MP4 via CDP `Page.startScreenRecording`/`stopScreenRecording` and IO stream.
  Unsupported Chrome versions are reported; screenshots remain enabled.
- `templates/store.toml`: page identity, nine tabs, main text fields, 120 additional
  structural recipes, and localization download controls.

Steamworks ignores tab clicks while XFade runs. `browser.rs` waits for effects to
finish before clicking and for the visible active tab afterward. This is a UI
transition delay rather than schema drift.

## Code map

- `src/main.rs`: CLI, JSON protocol, pending changes.
- `src/mcp.rs`: official rmcp stdio server, typed tool schemas and serialized
  browser worker. Reuses main.rs recording/dispatcher and existing adapters.
- `src/templates.rs`, `templates/store.toml`: recipe loading and validation.
- `src/browser.rs`: tabs, audits, fields, Save, explicit file selection, exports.
- `src/audit.js`: tab state extraction excluding passwords and hidden fields.
- `src/store.rs`: app config, descriptions, languages, snapshots, backups, fill/save.
- `src/technical.rs`: stat/achievement definitions, validation, local plans, private
  backups, native legacy editor adapters, save/readback and offline fixture checks.
- `src/achievement_icons.rs`: offline PNG/JPEG decoding and achievement icon
  checks through `./run.sh validate-achievement-icon FILE`; square, minimum 64x64,
  with advisory 256x256 PNG recommendation.
- `src/technical_icons.rs`: native achievement icon upload/replacement, validated
  form identity, private schema/image backups, upload acknowledgement and persisted
  readback after reload. JSON `achievement-icon-upload` uses api_name, file, gray.
- `src/technical_fixture.js`: synthetic offline technical-editor fixture.
- `src/recording.rs`: screenshots, events, HTML timeline, native video.
- `src/paths.rs`: private directories.
- `run.sh`: driver on an available localhost port and CLI startup.
- `tools/install_driver.sh`: matching official ChromeDriver installer, Linux x86_64.
- `README.md`: setup, sign-in, app editor access, workflow, and limitations.

Templates reload before operations. Checkout files take precedence during
development; installed binaries carry an embedded fallback. Set
`STEAMPROJECT_TEMPLATES` for an explicit alternative reviewed TOML file.

## Private state and session handoff

Run `./run.sh paths` to locate private storage. The Linux default is
`${XDG_DATA_HOME:-$HOME/.local/share}/steamproject-update`.
`STEAMPROJECT_HOME` overrides the entire root.

Read `CONTINUATION_PRIVATE.md` under that root for the active game, latest audit,
localization exports, and recording locations. Never copy its contents into the
repository. Private storage contains:

- `active-app`: last selected AppID.
- `apps/<app-id>/store.toml`: game configuration and description file paths.
- `apps/<app-id>/localization/`: exports and translation working copies.
- `browser-profile/`: authenticated browser session; never read or print cookies.
- `runtime/`: reports, backups, screenshots, journals, and videos.
- `tools/`: downloaded ChromeDriver.

Legacy private paths inside the checkout are protected by `.gitignore`. The Cargo
package includes only explicitly listed source, templates, examples, and docs.

## Resuming work

1. Read the private continuation note and identify the active app.
2. Start `./run.sh --app APP_ID --json --video` using the private configuration.
   The user signs in manually if required.
3. Send one JSON request per stdin line. Stdout contains JSON and an initial
   `ready` event; diagnostics go to stderr. Use a persistent stdin/TTY session.
4. Call the requested page command directly. Each adapter validates its target.
   Run the full store `audit` only when explicitly requested; prior reports are snapshots.
5. Agree on concrete real text/assets before making the requested changes. Never
   invent contacts, requirements, languages, features, or gameplay facts.
6. Distinguish draft Save from publication. Live saves/uploads require approval for
   those specific content changes; do not perform them merely to test code.

A previous browser may still hold the profile. Do not delete live Chrome lock
files or terminate unrelated Chrome processes. Old session IDs and ports are not
stable; start a new utility session rather than guessing them.

Example requests with placeholder data:

```json
{"command":"fields","tab":"basic"}
{"command":"read"}
{"command":"pull"}
{"command":"export-localization"}
{"command":"plan"}
{"command":"fill"}
{"command":"get","tab":"basic","field":"name:app[name]"}
{"command":"set","tab":"basic","field":"name:app[name]","value":"Your Game"}
{"command":"save"}
{"command":"discard"}
{"command":"quit"}
```

`pull` backs up and updates the private config and BBCode file. After editing local
text: plan → fill → save. `fill` does not save. Description patches and generic
field patches cannot be mixed before save/discard. Export also requires no pending
changes. Save never publishes the store page.

## Limitations and next improvements

- A manual trailer upload, thumbnail change, category selection and card Save
  were recorded and inspected. src/trailers.rs now implements reviewed creation,
  native cloud upload/conversion, thumbnail upload and settings Save/reload.
  See docs/trailer-workflow.md and README for commands and acceptance limits;
  the private continuation note references demonstration evidence. Automated
  live upload acceptance remains outstanding. A demonstrated converted-trailer
  deletion path is now implemented and fixture-checked; live automated deletion
  acceptance remains outstanding.

- Complex React wizards, Controller Support, localized game titles, and complex
  upload widgets need dedicated adapters. Do not claim all controls are supported.
- Audits may discover fields without reviewed recipes; generic writes are blocked.
  `fields` reports `template_reviewed`.
- Selecting a file is not proof of successful upload. Some widgets send it
  immediately; asset-specific confirmation is required.
- Audits cover the store editor, not all technical settings, prices, builds, or
  release eligibility requirements.
- Screenshots/video show the page viewport, without other desktop windows or
  sound. Native video is experimental and depends on Chrome support.
- Other operating systems require manual driver installation and binary setup.
- Full live Save acceptance needs a specifically authorized content change.
  Reading, temporary input with restoration, auditing, and authorized draft saves
  have been checked. Do not repeat live writes merely to test code.

Description snapshot equality accepts LF/CRLF differences only, since Steam
normalizes BBCode line endings on Save. Raw strings remain intact in backups.
Identity, actual text changes, blank lines, and trailing newlines remain strict.
`AGENTS.md` contains the operational handoff procedure and current workflow
reminders; account-specific progress remains in the private continuation note.

## Validation history

- `cargo test`: seven tests covering request validation, Unicode, description
  length, AppID mismatch, template version, origin validation, and saved CRLF
  equivalence without hiding real content changes.
- `cargo clippy -- -D warnings`.
- `./run.sh --headless --video --profile /tmp/steamproject-browser-smoke`: secret
  filtering, rejection of changed types and ambiguous controls, native MP4.
- Live nine-tab audit and template-based description/contact reading.
- Live all-language localization JSON export without Save or publication.
- `cargo package --list --allow-dirty` and
  `cargo package --no-verify --allow-dirty`: checked for private directories and
  account-specific identifiers. Archive:
  `target/package/steamproject_update-0.3.0.crate`.

Documentation-only handoff updates do not require another browser test. Follow
`AGENTS.md` validation requirements when changing code.

## Stats and achievements adapters (2026-10-28)

Separate JSON commands: `stats`, `achievements`, `technical-inspect` (section),
`stat-plan` / `achievement-plan` (definition), `schema-save`, `schema-discard`,
and `store-open`. See README for concrete synthetic JSON examples and semantics.
Plans are local, one record at a time, and cannot mix with pending store edits.
Save checks both raw schemas against the plan, backs them up privately, calls the
reviewed native legacy editor, submits that record's Save, reloads and verifies.
New native controls may allocate server draft records immediately; never call them
for read-only tests. Failed mutation attempts block retries until explicit discard
and review of the current draft. Discard does not undo allocated/saved records.

Supported: INT/FLOAT/AVGRATE settings, client/server permissions, localized
achievement names/descriptions, hidden status and existing-stat progress links.
Existing stat type changes are rejected. Missing stat numeric constraints are
cleared; achievement translation maps patch supplied languages and preserve others.
Sets, bulk import and publication have no write adapters.
`stat-delete` with api_name deletes one explicitly authorized stat through its
native Delete control (no confirmation dialog). It rejects achievement-linked
stats, backs up both schemas and verifies that only the target stat disappeared.
Delete the explicitly authorized linked achievement first when removing both.
`achievement-icon-upload` uploads/replaces a single icon on a saved achievement.
It validates square PNG/JPEG files >=64x64 and <=3,000,000 bytes; supports ~/ paths;
backs up schemas and icon files; preserves the native Upload callback; accepts
boolean true or numeric 1 acknowledgement; verifies the persisted CDN URL, image
and all unaffected schema data after reload. Upload saves the image draft directly.
Clearing an individual icon is unsupported. Failed attempts block further writes
until schema-discard and inspection; discard cannot undo uploaded images.
`achievement-delete` now supports explicitly authorized achievement deletion using
the reviewed native Delete control and exact confirmation text. It preserves a
private full-schema backup and verifies after reload that only the target vanished.
It is immediate draft mutation, not a plan; schema-discard cannot undo it.
No game integration is added. The all-store-tabs audit still covers store tabs only.
Templates remain in templates/store.toml, including exact technical paths and
read-only fetch routes. Technical editor screenshots and journal are enabled;
login/Steam Guard screens remain excluded.

Authenticated legacy page structure and read routes were inspected without writes.
Synthetic headless Chrome exercises creation, update, localized values, progress
and rejection of changed field types. Live schema Save/upload is not authorized as
a test and must be validated only with specifically approved content changes.

Validation for these adapters: 15 unit tests, Clippy with warnings denied, headless
Chrome fixture plus native video, and Cargo package list passed. Authenticated
`stats`, `achievements` and `technical-inspect` reads passed on the legacy editors.
The achievements heading lives in #appFrame outside #appInfo; the reviewed recipe
checks that container. No live schema record creation, Save or upload was used for
validation. No publication occurred.

Authorized technical-editor acceptance uncovered two native DOM details: EditStat
sets selected on a jQuery wrapper, while the DOM row becomes dirty through the
type-change handler; new records are now identified by the one added numeric row
ID plus their reviewed API-name control. Native text inputs omit the type
attribute, so adapters validate the effective DOM type property. The offline
fixture now reproduces both details; strict field-type rejection remains enabled.

Authorized native creation of a gameplay stat and a linked achievement has now
completed through schema-save with private before/after backups and successful
persisted-value readback after reload. No publication or icon upload was performed.
The earlier read-only/synthetic-only validation statements describe the initial
implementation checkpoint; this authorized acceptance supersedes that limitation.

AGENTS.md now contains a standalone agent protocol for listing full draft stats
and achievements, JSON result paths, fresh reads versus historical snapshots,
browser ownership, manual-edit verification, and native-editor acceptance details.
It also records the user's preference to avoid routine confirmations: requested
content changes include necessary draft Saves, backups and verification. Runtime
permissions remain separate; no global Codex permission settings were changed.

## Tag Wizard read adapter

The `tags` JSON/interactive command reads the active app's already-open Tag
Wizard in the current WebDriver window. It does not navigate, select, save or
publish. The reviewed recipe is in `templates/store.toml`; `src/tags.rs` and
`src/tags_read.js` validate identity and extract only whitelisted tag data.
Developer order, community weights, catalog and current-step selections are
separate. Steam descriptions are unavailable in this adapter, represented as
null. This is not proof of public visibility. Separate-tab switching, general
step navigation and tag writes remain future work. An isolated headless fixture
checks extraction, private-token exclusion, app mismatch and schema rejection.

## Installation client icons (2026-10-30)

`src/client_images.rs` adds reviewed native Client Images inspection and uploads:
`client-images`, `client-icon-upload` (slot shortcut/app, file), and
`client-images-discard` (failure guard only; no rollback). Recipes live in
`templates/store.toml`. Requires no pending store/schema edits. PNG shortcut
256/512 square, JPEG App Icon 184 square, <=3,000,000 bytes. Native ICO, ICNS and
Linux ZIP uploads remain unsupported. Shortcut conversion to App Icon is disabled
so an independently supplied App Icon is preserved. Native Upload saves directly;
no store Save or publication. Private image/source backups, native acknowledgement,
all four previews compared after reload and target image download verify writes.
Recording recognizes this authenticated page. Offline browser fixture checks file
selection and rejects wrong AppID, destination and file input type; unit checks
cover recipe drift and unrelated icon preservation. Account-specific acceptance
and asset paths belong only in the private continuation note.


## Placement Tool manual handoff

Placement Tool requires human visual placement decisions. After graphical artwork
uploads, remind the user to open Placement Tool, review the composition and
complete its required confirmation steps. Wait for their completion report before
calling this manual step done; do not select placement automatically. Do not ask
again for the current artwork when completion is already confirmed in the session
or private continuation note. New artwork may require another review.

Graphical asset `fields` and `audit` reports include a `manual_actions` reminder
with `action: placement_tool`, `owner: human`, and `status: not_verified`. This is
a workflow reminder, not detected missing placement or proof of failed saving.
Asset counters do not establish placement completion. Keep completion reports
and account-specific evidence in private storage.


## Text punctuation

Use only ASCII hyphen-minus (-) for dashes in newly authored prose, store text,
translations, code comments, documentation and agent replies. Do not introduce
Unicode dashes. Preserve raw backups and exported source files unchanged.

## Localization client and punctuation policy

`src/localization.rs` implements `translate-localization`: installed Codex/Claude
CLIs, optional explicit model, source language, language listing and filtering,
sequential fresh processes (one target per agent), private app lock, per-language
logs/results, timeouts and resume. Targets come only from the supplied export.
Existing translations are preserved unless overwrite is explicit. Structural
checks protect JSON keys, BBCode, short-description size and hardware numbers.
`localization-import-check` compares a fresh export with the job's original,
backs it up, requests a human native import, and verifies another full export
with --verify. A reviewed native import adapter is now implemented (see below); local
translation alone does not imply store Save. No publication/review submission support.
`src/typography.rs` enforces ASCII dash punctuation on new store/schema text and
translations; raw exports/backups remain unchanged. See README for CLI usage.
Store navigation can take an explicit store item ID from a private export and
still verifies the active AppID. The AppID entry route may redirect to the home
page; manual sign-in/navigation can be necessary.


## Native localization import adapter

`src/localization_import.rs` provides localization-import-plan and
import-localization (JSON job path), plus localization-import-discard for the local
failure guard. The adapter compares a fresh export against the job source,
validates the native file/button/form and exact SetFormAction implementation,
backs up current text, submits a private JSON copy through Upload Localization,
reloads and compares the complete new export. It rejects incomplete jobs, stale
source, unrelated file edits and changes to route/handler/controls. No publication.
Uncertain upload attempts block further writes until inspection and explicit guard
clearance; discard does not roll back a server draft. localization-inspect reads
structural controls in the reviewed Localization tab. The isolated browser fixture
covers file selection and rejection of changed destination, handler and input type.
Translation validation compares JSON key sets, not their insertion order.

The native localization adapter has now completed an authorized full-language
import. Reload and a fresh All Languages export matched the expected document,
including unchanged source text; no publication occurred. Native response query
messages were empty, so complete persisted re-export verification is the acceptance
evidence. Account-specific job/export/backup paths remain private. Validation:
27 tests, strict Clippy, isolated headless import fixture, offline CLI provider
integration test, package list and formatting/whitespace checks passed.

## Trailer adapter acceptance (2026-11-01)

JSON commands: trailers, trailer-plan, trailer-upload, trailer-configure,
trailer-wait and trailers-discard. Implementation: src/trailers.rs,
src/trailers.js and src/trailer_actions.js; native controls, categories,
languages and 27 reviewed handler sources are in templates/store.toml.
The offline fixture simulates AJAX and cloud storage while exercising the
reviewed native creation/drop/conversion/thumbnail/settings Save handlers.
It rejects changed destinations, field types, card identities, ambiguous fields
and changed upload handlers. Acknowledgements expose no native credentials.

Private backups precede mutations. The persistent trailer-operation.json guard
blocks further writes after uncertain failures, including utility restarts.
Successful writes require complete ordered-list comparison after reload and a
valid downloaded thumbnail. Existing base/country values remain unchanged.
Live read extraction passed on existing converted cards. No automated live
upload, thumbnail write or Save was used for acceptance. Deletion, replacement,
reordering and publication remain unsupported. The user intends to demonstrate
trailer deletion next; record and inspect its controls and exact confirmation
before implementing it. Check the private note for browser/recording ownership.

Validation: 32 unit tests, cargo clippy with warnings denied, headless browser
fixtures with native video, cargo package list, formatting and diff whitespace
checks passed. Documentation is now included in the Cargo package allowlist.

## Trailer deletion adapter (2026-11-01)

User demonstrated deleting one converted trailer through its native X and exact
browser confirmation. Direct CDP captured click and dialog events without handling
the user's dialog. Fresh read and reload confirmed only that trailer disappeared.
See private continuation for exact record names/IDs and evidence paths.

trailer-delete now requires trailer_id and expected_name, backs up the full list
and thumbnail images, uses reviewed ConfirmDeleteTrailer/SetMovieData controls,
accepts only the exact observed confirmation and verifies after reload that only
the named record vanished. Deletion submits immediately; no extra Save or
publication. Base-linked and unconverted targets are rejected. The persistent
trailer failure guard applies; discard does not undo deletion.

Recipes now pin 28 native handlers. The offline browser fixture checks accepted
and canceled deletion, rejects unexpected confirmation and changed Delete control,
and preserves unrelated records. Validation: 33 unit tests, strict Clippy,
headless browser/native video, package list and formatting/whitespace checks.
No automated live deletion was used for testing. Earlier notes about deletion
being unsupported describe the previous checkpoint and are superseded here.

## Read-only technical diff adapter (2026-11-01)

pending-diff opens /apps/publishing/{app} and uses only native View Diffs.
Reviewed DiffApp and its transport/helpers are pinned in templates/store.toml;
the transport sends a read-only POST to /apps/diff/{app}, scope technical.
No prepare, revert or publication handlers are implemented. Publication by the
assistant or utility is prohibited even if requested in a future message.

src/pending_diff.rs and src/pending_diff.js extract section/revision identities
and exact added/removed/context runs. Elided unchanged context stays explicit.
Loading/errors are distinct from the native no-changes marker. Private JSON and
raw rendered-markup snapshots go under apps/<app-id>/pending-diffs/. Do not copy
account data from those artifacts into this checkout. Store-page/other publishing
scopes are not covered. Recording recognizes the authenticated technical page.

The manual recording stopped at navigation into the technical publishing page;
it did not capture the View Diffs click. The opened result and native control/path
were inspected, and a fresh read was exercised through the validated native link.
Private evidence and the full live report are referenced by the continuation note.
Offline browser acceptance covers native dispatch, whitespace and change direction,
empty/loading/error distinction, wrong app/control/source/origin, ambiguous links
and unexpected markup. No remote configuration writes or publication performed.

Final diff validation: 35 unit tests, cargo clippy with warnings denied,
headless browser fixtures with native video, cargo package list, formatting,
whitespace and private-identifier scans passed. The final extractor was also
checked on a fresh authenticated native View Diffs result without remote writes.

## Game build review adapter (2026-11-01)

The user demonstrated landing-page Mark as ready for review, four attestations,
notes and Update. Video and click events captured the full interval through native
reload. Fresh read confirms the Game Build review queue. This was the user's
manual review submission, not publication/release by the assistant or utility.
Exact app status, demonstration artifacts and native response limitations are in
the private continuation note. No automatic live submission was used as a test.

New commands: build-review, build-review-plan, build-review-submit and
build-review-discard. src/build_review.rs/js uses reviewed landing/modal controls
and six native handler sources in templates/store.toml. Embedded native session
and AppID literals are represented only by placeholders and checked at runtime;
real values must never enter the repository. The adapter requires all four
explicit current-build attestations and exact fresh features/languages arrays.
It cannot establish those claims by testing the game. Store localization is not
proof of in-game language support. Publication remains prohibited.

The adapter does not upload/select a binary/build ID/branch. Native submission is
app-level POST /apps/markbuildforreview/{app}. Private request/state backups precede
submission. Filtered acknowledgement and queue/submission-date state after reload
verify submission; saved notes are not exposed for independent readback. Already
queued apps are rejected. Persistent build-review-operation.json protects against
uncertain retries. Discard does not undo/cancel a review. No resubmission,
cancellation, store-page review or publication adapter exists.

The offline browser fixture exercises native modal/checklist/notes/submission
through simulated transport and queue state. Its transport retains the fixture
instead of executing the live success callback's page reload. Read-only native
extraction was checked on the authenticated queued app. Recording recognizes the
landing page and keeps screenshots/journal support for these operations.

Final build-review validation: 38 unit tests, strict Clippy, complete headless
fixtures with native video, Cargo package list, formatting/whitespace, ASCII-dash
and private AppID/session-token scans passed. The live queued-state extractor was
checked read-only. Automated live submission/reload acceptance is still pending
an explicitly requested future submission; the user's current request was not
submitted again by the assistant.

## Leaderboard creation adapter (2026-11-03)

A continuous private video and click log captured the full manual route from the
store editor through app landing, Edit Steamworks Settings, Leaderboards, form
entry and Create. Native acknowledgement and a fresh page load confirmed the
manually created record. Exact app data and evidence paths stay in the private note.

src/leaderboards.rs/js implements leaderboards, leaderboard-plan,
leaderboard-create and leaderboards-discard. Reviewed form controls, option sets
and SubmitCreateLeaderboard source are in templates/store.toml. Creation submits
immediately through the native form; there is no separate Save. Complete explicit
settings, private before/request/filled/response/after backups, acknowledgement,
reload comparison and a persistent uncertainty guard protect creation. Existing
records must be unchanged. Discard clears only the local guard, never a record.
No score edits, update, rename, delete, reset or publication adapter is provided.
See docs/leaderboard-workflow.md for fields and acceptance limits. Manual creation
and live extraction are verified; automated live writes require authorized content.

Validation: 40 unit tests, strict Clippy, full headless browser fixtures/native
video, Cargo package list, formatting, whitespace and changed-file privacy scans
passed. The final native read also passed on the authenticated page.

## Event draft and localization adapters (2026-11-08)

src/events.rs/js adds event-attach, event-read, event-plan/save, event-url,
event-export-localization, event-import-plan/import and event-discard. Reviewed
Community Regular Update editor methods and controls are in templates/store.toml.
Native text setters, explicit visibility locations, native draft Save, private
backups/uncertainty guard and fresh-load verification are implemented. Successful
Save returns the public URL from the Publish tab; publication remains prohibited.
Artwork uploads, Workshop, scheduling and build-link changes remain manual.
Published events cannot be written by this adapter. See the newer chooser and
manual handoff update below for Regular Update creation.

src/event_localization.rs adds translate-event-localization for native Language per
row CSV and normalized event JSON, reusing sequential provider CLI jobs. Event
80/120/180 UTF-16 limits and BBCode validation apply. Normalized event export comes
from a fresh native model; job application checks source freshness and preserves
unrequested languages, settings and artwork. CSV export/import UI and XML are not
automated. See docs/event-workflow.md for commands and acceptance limitations.

Live read extraction, saved artwork references, visibility and public URL were
verified read-only. Native CSV was downloaded and inspected. The user manually
saved the event and uploaded artwork. The initial recording missed the separate
Community tab; do not claim that the complete upload/Save sequence was captured.
Automatic live creation/Save/reload/import acceptance remains outstanding; no
remote writes were performed just to test the new adapter. Private notes hold
actual IDs, URLs, source text and evidence paths.

Event validation passed: 44 tests, strict Clippy, full headless/browser/native
video fixtures, fake-provider CLI integration including CSV/resume, Cargo package
list, formatting/whitespace and privacy/dash scans. Fresh native event read and
public URL retrieval also passed after a read-only reload.


## Base graphical artwork adapter (2026-11-17)

`src/graphical_assets.rs/js` implements graphical-assets, graphical-asset-plan,
graphical-asset-upload, graphical-assets-verify and graphical-assets-discard.
Reviewed native sources, dimensions, category paths, selectors and confirmation
rules are in templates/store.toml. Read selects the existing base asset set and
requires all nine English store/library images. Upload replaces explicit slots
through native previews, type/language selection, Graphical Asset Rules and
Confirm and Upload. No temporary overrides, screenshot/localized writes or
publication are implemented. Human Placement Tool review remains required.

Private old-image/source backups and a persistent uncertainty guard precede
submission. HTTP acknowledgement and native success redirect precede reload,
full asset/screenshot comparison and downloaded-image verification. Steam's JPEG
capsule/hero/background conversion drops source alpha; compare RGB with bounded
reencoding error. Library Logo PNG alpha remains strictly checked. React rule
checkboxes must be clicked in separate browser calls so parent state synchronizes.
An initial blocked confirmation changed no artwork and was inspected before retry.
An acknowledged upload whose local verification failed can be checked without
resubmission using graphical-assets-verify and its private source copies.

Authorized live replacement of eight store/library images passed native Save and
fresh readback/download verification. The ninth header had been confirmed manually
by the user and was verified separately and preserved. Account-specific files and
backups stay in the private continuation note. No publication occurred. Earlier
notes describing all graphical uploads as unsupported are superseded for these
nine base slots; screenshots, localized artwork, overrides and deletion remain
unsupported. See README for slot dimensions and recovery commands.


## New event editor and manual text handoff (2026-11-18)

`event-open` opens the reviewed A Game Update / Regular Update chooser and reuses
one existing unsaved editor or chooser for the active app. No server record is
allocated until Save. Exact page/AppID, label uniqueness and React handler source
checks are in templates/store.toml and src/events_creation.js. Other categories
remain unsupported. `event-fill` takes an event definition, preserves private
before/request/filled/after snapshots, verifies model readback and leaves inputs
unsaved for the user. It remounts the rich editor through the reviewed visual
editor checkbox to avoid an old local document hiding or replacing the new body.
An initialized blank new model can be dirty; validation permits this only when
all four text fields in every language are explicitly empty. Nonempty unsaved
text remains protected. Save manual handoff input manually before another patch.

Six native source differences were reviewed as minified identifier renames only;
exact checks remain enabled, and the offline visibility enum was updated.
The requested live chooser/input flow passed four English field readbacks and
visible rich-text body verification without Save or publication. The existing
browser remains open for the user to continue. Private text and artifacts are
referenced only in the private continuation note.


Validation for the event chooser/input update: 49 unit tests, Clippy with warnings
denied, the full isolated headless fixture suite, Cargo package list, formatting,
whitespace and added-content privacy/ASCII-dash scans passed. No live Save was
performed to test these changes. The older live utility remains open for manual
continuation; save pending input manually before closing and restarting it with
the new binary, because its old template schema cannot read the new recipe keys.


## Translation model and effort defaults (2026-11-18)

At the user's explicit request, Codex store and event translations now default to
`gpt-6.1-terra` with `medium` reasoning effort. Both values are passed explicitly
to the fresh CLI processes, overriding global CLI defaults. `--reasoning-effort`
accepts `low` or `medium`; `--model` remains user-selectable. Claude retains its
CLI model default and rejects this Codex-only effort option. Private job metadata
records effort with a backward-compatible optional field and checks it on resume.
Changing model/effort requires a fresh job rather than mixing language outputs.
The offline provider integration checks the actual CLI arguments for Terra/medium
and low, rejects high and mismatched resume settings, and preserves Claude support.
The earlier statements that an omitted Codex translation model/effort inherits
CLI defaults are superseded by this update. Global Codex configuration is unchanged.


Validation for explicit translation defaults passed: 49 unit tests, strict
Clippy, offline CLI integration for both providers and model/effort arguments,
full isolated headless fixtures, package list, formatting, whitespace and private
data/ASCII-dash scans. An authorized Terra/medium event translation job completed;
native draft import and a fresh complete export comparison verified persistence.
Exact content, corrections and evidence paths remain in the private continuation.


## Maintenance completion (2026-11-18)

`event-open` now accepts a saved event_id and opens or reuses its reviewed editor
without refreshing unsaved input. Decimal-only identity checks reject route,
query and fragment injection. Saved-editor navigation remains available for
read-only recovery after an uncertain event Save; new-editor creation is blocked.
`event-fill` now checks that the previous visual editor has unmounted and the
new editor has mounted, replacing fixed 50 ms sleeps. The fixture holds rendering
between mode changes to verify readiness detection and preservation of the body.

Graphical-asset scripts now validate AppID, origin, editor item identity and the
native form Save destination on every step. The fixture rejects changing AppID
before submission and a foreign destination, with no upload request sent.
Graphical recipe selectors, slot metadata and source keys are constrained against
the embedded reviewed recipe. Native runtime function-source checks remain exact.

Final checks passed: 51 unit tests, cargo clippy with warnings denied, complete
isolated headless fixtures with native video, offline two-provider CLI integration,
Cargo package list, formatting, whitespace and changed-file privacy/ASCII-dash
scans. This maintenance used offline browser fixtures only; no authenticated
Steam writes or model translation calls were made.


## Project rename (2026-11-27)

The project and Cargo binary are now named `steamproject_mcp`. The GitHub
repository was renamed to `moonvent/steamproject_mcp` and origin was updated.
The checkout directory is unchanged.
Private storage remains `steamproject-update`; `STEAMPROJECT_HOME` and
`STEAMPROJECT_TEMPLATES` retain their names. Existing profiles, configuration,
backups and exports require no migration. Historical package paths in earlier
maintenance entries refer to the former binary name.

The agent interface still uses JSON Lines. MCP support is not implemented by
this rename. A future local MCP server can expose typed tools through stdio,
serialize access to one browser session and reuse the existing reviewed adapters
without weakening draft Save, privacy or publication restrictions.

Rename validation passed: 51 unit tests, strict Clippy, isolated headless browser
fixtures, offline localization CLI integration, Cargo package list, formatting
and diff checks. The default ChromeDriver was older than Chrome; the successful
fixture run used a matching driver in a separate private validation root.
Preexisting working changes were preserved. Source changes remain uncommitted
and unpushed; the GitHub repository rename itself is complete.

## MCP stdio implementation (2026-11-27)

The `mcp` subcommand now uses official `rmcp` 3.12 with the stdio transport.
`./run.sh mcp --app APP_ID --video` manages a local ChromeDriver; the compiled
binary can use an independently managed driver with `--webdriver`. Global app
and config selection retains its existing semantics. Stdout is protocol-only;
diagnostics stay on stderr. Connection examples and complete tool/result contracts
are in `docs/mcp-workflow.md` and README.

The initial 18 tools are audit, fields, get, stats, achievements, set, save,
discard, read, pull, plan, fill, stat-plan, achievement-plan, schema-save,
schema-discard, store-open and pending-diff. Definitions reuse the existing Rust
types with generated JSON schemas; every tool has a description, strict arguments,
output schema and annotations. Results preserve the adapter's full JSON inside
`{ok:true,result:...}`, mirrored as structured content and a text block. Tool
failures use isError with `{ok:false,error:...}`; unknown tools are protocol errors.
Other adapters remain available through JSON Lines. No arbitrary command, selector,
script, deletion or publication tool is exposed.

Discovery initializes private configuration/journaling but does not open Chrome.
The first audit lazily opens the browser. A successful audit gates other tools;
manual sign-in and store-editor opening may be needed before retrying it. One
bounded queue/worker owns the driver and pending edits. Cancelled queued calls
can be skipped, while in-flight operations complete before another operation or
browser cleanup. Disconnect rejects queued work, finishes active work and closes
the owned browser. It never automatically saves or rolls back pending changes.
Await dependent calls in the client; parallel submission order is not a workflow
ordering guarantee. Inspect drafts/backups after a lost mutation response.

MCP and JSON now share `execute_recorded` and `open_driver` in main.rs, while
`handle` remains the common adapter dispatcher. Existing private backups, AppID,
language, recipe and destination checks, failure guards, native acknowledgement,
reload verification and publication prohibition remain in those adapters. The
JSON Lines ready event and interactive interface retain their existing behavior.

Validation passed: 55 unit tests (including official SDK client negotiation,
discovery, dispatch, strict inputs, errors, audit gating, cancellation, ordering
and shutdown), strict Clippy, actual-binary stdio subprocess integration, existing
offline localization CLI integration, complete isolated headless browser fixtures
with native video, formatting and Cargo package list. The stdio subprocess uses
synthetic private state and a refused WebDriver endpoint; it never opens Chrome
or contacts Steam. Browser fixtures use a separate private validation root with
a matching driver, preserving the authenticated profile. Live MCP Save acceptance
remains for a specifically authorized future content change. No authenticated
browser operations, live writes or publication were used to test MCP. Preexisting
working changes remain preserved; no commit or push was performed.

## Repository delivery (2026-11-27)

The user requested a commit and push for testing. This delivery includes the MCP
stdio implementation, the project/package rename, and the previously validated
Game Release draft editing and Claude translation effort/output compatibility
changes. The complete working tree passed the checks recorded above. Private
continuation notes, browser state and test artifacts remain outside Git. See Git
history for the delivery commit; preserve remote history and use a normal push.

## Live MCP draft Save acceptance (2026-11-27)

An explicitly requested live test exercised MCP stdio initialization, discovery
of all 18 tools, a fresh audit, fields, get, read, set and save. A temporary marker
was appended to the English short description, saved through the native draft
Save and independently read back after reload. The exact original value was then
restored through another set/save and independently verified after reload.
Both Saves returned native acknowledgement and verified one persisted field.
The complete final source snapshot exactly matched the original AppID, language,
title, short description and full description, including existing line endings.

A reviewed field reported as read-only was correctly rejected and not changed.
Private before/after snapshots, both native field backups, the full MCP protocol,
screenshots, journal and native videos remain outside the repository. The local
config and BBCode working files stayed unchanged. The utility closed normally
after restoration, with no pending edits or owned browser/driver left running.
No publication occurred. This verifies the reviewed short-description draft
workflow through MCP; it does not establish MCP write acceptance for schemas,
uploads or other adapters. The earlier pending live MCP Save acceptance statement
describes the implementation checkpoint and is superseded for this workflow.


## Curator Connect and target-page validation (2026-11-30)

Added src/curators.rs, reviewed native scripts/recipes, an offline browser fixture
and docs/curator-workflow.md. Five commands are exposed through JSON and MCP:
curators, curator-search, curator-send-plan, curator-send and curators-discard.
Management reads preserve exact offer identities, quantities, raw date/status
text and explicit derived accepted counts. Saved messages are unavailable there.
Search uses native GET filters for name, up to three tags, language, OS, VR and
page; full language/tag options are returned only with include_options:true.
Native response parameters are checked from the GET URL, matching jQuery's real
transport behavior. Loading, failed GETs and schema drift are errors.

Send definitions require exact recipient IDs/names, copy counts and message.
Plan resolves fresh searches and checks offers/quota without filling. Send
rechecks, preserves private before/request/plan/filled/response/after evidence,
uses native recipient creation and Send controls, protects the submit destination
and requires native HTTP acknowledgement plus fresh history verification.
A persistent curator-operation.json guard blocks uncertain retries and local
input recovery preserves the adapter's matching backed-up form only. Discard
cannot undo sends. Service activation, package editing, quantity updates, expiry,
resends and publication are not implemented. Live send acceptance still requires
specifically authorized recipients, quantities and message; implementation is
not authorization for a test send.

The user explicitly rejected mandatory whole-store audits at startup. MCP no
longer gates tools on audit success. MCP and JSON agent sessions go directly to
the requested adapter; initial store field operations open the store editor only
when needed. Each adapter retains its reviewed target-page/control checks.
The complete audit remains an optional explicitly requested command. AGENTS.md,
README and workflow docs have been updated; earlier mandatory-audit instructions
in historical notes are superseded. Browser ownership, serialization, backups,
recording, mutation guards and the publication prohibition remain in force.

Validation passed: 59 unit tests, strict Clippy, actual-binary MCP stdio checks,
complete isolated headless browser fixtures/native video, formatting and Cargo
package listing. SDK tests cover direct calls without any audit and operation
after a failed optional audit. A regression covers Chrome's native new-tab URLs
when opening the first requested store page. A real MCP subprocess discovered all 23 tools,
read native history, searched with explicit filters, verified the native empty
result, restored filters and confirmed unchanged complete offer history, without
running audit. Manual navigation through management/search/expanded filters was
recorded privately. No live Add to List, Send, quantity change, expiry, Save or
publication was performed for this implementation. Exact account data, evidence
paths and browser status remain in the private continuation note.


## Configurable curator questionnaire and screening (2026-11-30)

src/curator_profiles.rs adds versioned per-app profiles with private atomic writes,
raw previous-file backups, active selection, a structured questionnaire and a CLI
wizard. Editing one section preserves all others; invalid definitions and EOF
leave stored settings unchanged. Wizard defaults to the current active profile,
with a neutral disabled template for first setup. No game-specific defaults are
bundled. Supported sections cover activity, audience, regularity, topics, quality,
language, social preferences, priority order and missing-data policy.

MCP/JSON commands: curator-profile, curator-profile-save, curator-profile-edit,
curator-evaluate and curator-screen. The local commands bypass browser creation
in MCP; the standalone CLI bypasses ChromeDriver entirely. Shared JSON sessions
can also dispatch the requests. Screening reads only bounded native curator
search pages, deduplicates IDs and ranks lexicographically by configurable
priority. Results and exclusion details are bounded; complete assessments, raw
candidate fields, settings and supplied evidence remain in private reports.

Native last-updated text is an activity proxy and is reported as such. Relative
rounding uses intervals; ambiguous cutoff boundaries are not guessed. Lifetime
review totals do not prove posting regularity. A complete recent review sample
must meet the minimum in every full week, not only on average. Originality,
giveaway focus, specialization, recognized languages and active social channels
need actual attributed observations or a checked native language filter. Raw
numeric language labels are not decoded speculatively. Required missing/stale
facts require review or explicit configured exclusion; social presence is a bonus.
The tool neither crawls review/social sites automatically nor independently
verifies supplied observations. It never treats a shortlist as send authorization.

The requested active-game profile was concretely saved outside the repository,
including the user's confirmed language choices. Exact settings and evidence paths
are in the private note. A real MCP test loaded it without audit, screened two
native search pages, deduplicated results, returned only the requested shortlist
and saved the full analysis privately. The profile stayed unchanged and no remote
writes, contact messages or game offers were performed. No full audit was run.

Validation passed: 69 unit tests, strict Clippy, actual-binary profile CLI and MCP
stdio checks, complete isolated headless fixtures with native video, formatting,
whitespace and Cargo package list. CLI tests cover one-section questionnaire,
backups, invalid-input/EOF preservation, private permissions, app isolation and
offline evaluation. MCP checks cover local profile/evaluation operations without
opening Chrome, strict definitions, local patching and compact report responses.
All prior uncommitted work was preserved; no commit/push was requested.


## Operational handoff documentation (2026-12-01)

AGENTS.md now includes the curator/profile continuation procedure, active-profile
selection, one-section questionnaire and patch semantics, private backup/report
locations, bounded screening and compact output, evidence limitations and send
acceptance status. It also names the isolated MCP/profile CLI validation commands
and compatible-driver requirement. Generic startup/export examples no longer
suggest an unnecessary full audit. Personal profiles and account-specific evidence
remain outside the repository. Local validation still passes all 69 unit tests,
strict Clippy, formatting and both subprocess checks; no live writes were used
for this handoff. Delivery status is recorded in Git history/private continuation.
