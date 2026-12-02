# Working on steamproject_mcp

Use English exclusively in repository files, code, comments, documentation, commit
messages, and GitHub content. Keep account-specific localized store text in private
storage outside the repository.

For session handoff, read `PROJECT_MEMORY.md` first. It points to the private
continuation note outside this repository; keep account-specific context there.

Keep this repository shareable and independent of any Steamworks partner account.
Never put real app IDs, store text, account names, cookies, passwords, profiles,
reports or session identifiers into examples, source code or fixtures.
Private state belongs under `paths::root()` (`STEAMPROJECT_HOME` overrides it).

The supported agent interfaces are `./run.sh --app APP_ID --json` (one JSON
request per line) and `./run.sh mcp --app APP_ID` (MCP stdio via rmcp).
MCP exposes the tools documented in `docs/mcp-workflow.md`; other adapters remain
available through JSON Lines. MCP serializes calls in one browser. Each tool
validates only its target page and controls; no full audit is required at startup.
Run `audit` only when a full store-tab audit is explicitly requested. Logs must
stay on stderr.
For store fields, start with `fields`/`get`; use stable field references returned
by `fields`. `set` fills a field, `save` saves a draft.
Complex React widgets and asset uploads may need dedicated adapters; report
unsupported controls instead of claiming they were updated. Never infer gameplay
facts or contact details from empty fields. Do not add automatic publication.

Before changing store content, make the requested values concrete, preserve a
private backup, verify AppID and language, then fill and verify readback.
Distinguish writing a store draft from publishing it. A field value in the DOM
is not proof that a draft or file upload was saved on Steam.

Validation: `cargo test`, `cargo clippy -- -D warnings`,
`./run.sh --headless` (Chrome/ChromeDriver required), and
`cargo package --list --allow-dirty` when changing distribution contents.
For MCP/profile changes, build and run `python3 tools/test_mcp_stdio.py` and
`python3 tools/test_curator_profiles_cli.py`. These subprocess checks use synthetic
private storage and require no Steam account. Profile CLI checks need no browser;
the headless suite uses a separate private root/profile. Do not replace or open
the authenticated profile just to run offline checks. Use a ChromeDriver matching
the installed Chrome; select an existing compatible driver with `CHROMEDRIVER`
when appropriate instead of changing unrelated machine state.
Do not run live saves/uploads just to test code without authorization for those
specific content changes. Read-only audits are fine.

All browser operations must use reviewed templates in `templates/store.toml`.
Validate page identity, element uniqueness and expected semantics before reading or
writing. Wait for Steamworks tab transitions. On real schema drift, stop the
operation and propose a recipe correction; never silently guess another selector.
Keep screenshots/journal enabled for authenticated operations. Video is optional
native Chrome capture (`--video`). Never capture login or Steam Guard pages.

## Handoff procedure

1. Read `PROJECT_MEMORY.md` for architecture, supported operations, validation, and
   known limitations. It contains no account-specific store data.
2. Run `./run.sh paths` to locate private storage. The Linux default is
   `${XDG_DATA_HOME:-$HOME/.local/share}/steamproject-update`; `STEAMPROJECT_HOME`
   overrides it. Read `CONTINUATION_PRIVATE.md` there for the active app, approved
   text, current saved values, outstanding questions, reminders, and artifact paths.
3. Use `active-app` and `apps/<app-id>/store.toml` from private storage. Do not copy
   their values into repository files, fixtures, commit messages, or GitHub content.
4. Start `./run.sh --app APP_ID --json --video` with persistent stdin (TTY when
   needed). Sign-in is manual. Call the command for the requested page directly.
   For store text use `fields`/`get`/`read`; for technical schemas use their list
   commands. Do not run a full `audit` unless explicitly requested. Previous
   reports are snapshots; verify the target page before changing it.
5. Use `pull` to back up and download current source text before local edits.
   Review `plan`, then `fill`, then `save` only for approved changes. Generic field
   edits use `set` followed by `save`; do not mix them with a pending text patch.
6. `export-localization` downloads JSON for All Languages into a fresh private
   `apps/<app-id>/localization/<timestamp>/` directory. Preserve the original and
   edit a separate working copy. Earlier exports can become stale after edits.
7. Before ending a session, update the private continuation note and save current
   approved content locally. Keep repository handoff instructions in English.
   Close the utility with `quit` once no changes are pending. Do not reuse old
   driver ports/session identifiers, delete live profile locks, or kill unrelated
   browser processes.

## Current workflow and reminders

- The user supplies game details in Russian; prepare English store text and make
  the requested values concrete before entry. Communication can follow the user's
  language; repository files and GitHub content must stay English.
- Remind the user to add translations and GIF animations to the full description
  after the source fields are complete. These are workflow reminders, not scheduled
  notifications. Preserve the private note so another agent can continue them.
- Separate planned features from implemented ones. Controller support must be
  classified from actual menu/setup/gameplay behavior, not a future intention.
- Minimum RAM describes total machine memory, not just game usage. Hardware
  requirements approved for a draft remain provisional until tested on builds.
- A missing Tags marker does not prove that no tags were selected. Inspect the
  Tag Wizard before drawing conclusions. Tag publication is a separate action;
  never publish automatically or assume store Save applies tag changes.

## Implementation notes

- Repository: `https://github.com/moonvent/steamproject_mcp`, branch `main`.
  Preserve existing remote history; no force-push is needed for routine updates.
- `src/store.rs` compares descriptions with LF/CRLF equivalence because Steam
  normalizes line endings on Save. Raw snapshot/backup content is preserved, and
  all other content and identity checks remain strict. Do not ignore general
  whitespace or formatting differences to make a save pass.
- Store draft saves and reload verification have been exercised with authorized
  text, contact, and requirement updates. No store page publication was performed.
- Complex Controller Support widgets, platform controls without reviewed recipes,
  Tag Wizard operations and asset-specific upload confirmation
  still need dedicated adapters. Do not silently bypass recipes to handle them.
- Screenshots/journals and exports may contain confidential information. Keep them
  private, including handoff artifacts; scan staged files before pushing code.

## Stats and achievements

Use `stats` / `achievements` to read the separate legacy editor schemas. Prepare
one definition with `stat-plan` / `achievement-plan`, review the returned preview,
then use `schema-save` only for approved definitions. Plans are local; native New
controls can allocate server draft records, so creation occurs only during Save.
`schema-discard` does not roll back saved or allocated records. Inspect current
state after failures; never retry creation blindly. `store-open` returns to the
store editor after the schema plan is finished. Do not mix pending store edits and
schema plans. `achievement-delete` with `api_name` immediately deletes one explicitly
authorized achievement through its native control and exact confirmation dialog,
with private backups and verification that all other records and stats are unchanged.
Discard cannot undo deletion. `achievement-icon-upload` uploads/replaces a saved
achievement's icon using api_name, file and gray (false for achieved, true for
unachieved). It validates the image and native form, backs up schemas and existing
images, waits for Upload acknowledgement, and verifies persistence after reload.
Upload immediately saves an image draft; discard cannot undo it. Do not mix it
with pending schema/store edits. Inspect after failures before further writes.
`stat-delete` with api_name immediately deletes an explicitly authorized stat after
checking that no achievement links to it. It backs up both schemas and verifies
that only the named stat disappeared. The native stat deletion has no confirmation
dialog; discard cannot undo it. Remove authorized linked achievements first.
Individual icon clearing, sets, bulk import and publication are not
supported. See docs/stats-achievements.md for request fields and complete replacement/patch semantics.

### Reading the full schema for another agent

A new agent with access to this checkout, the private storage and the app's
authenticated browser session can list the current draft stats and achievements.
No Steamworks API key or additional write authorization is needed for these reads.
Manual sign-in may be required if the browser session has expired. Repository
access alone does not grant access to the Steamworks account.

1. Read `PROJECT_MEMORY.md`, run `./run.sh paths`, and read the private
   `CONTINUATION_PRIVATE.md` and `active-app` from that root. Use the actual app
   selected there; never infer an AppID from repository examples.
2. Start `./run.sh --app APP_ID --json --video` with persistent stdin and wait for
   the `ready` event. Replace APP_ID with the private active app value.
3. Send these JSON lines in order, waiting for and checking each response:

   ```json
   {"command":"stats"}
   {"command":"achievements"}
   {"command":"quit"}
   ```

4. Successful responses have `ok: true`. Stats are in `result.schema` (an array).
   Achievements are in `result.schema.achievements`; configured achievement
   languages are in `result.schema.languages`. Read the entire returned arrays,
   including hidden achievements and all returned localized text. These are app
   configuration records, not a player's unlocked achievements or stat values.
5. Report exact API names, display names, descriptions, IDs, types, permissions,
   bounds/defaults, increment-only/aggregation settings, visibility, progress-stat
   associations and icon availability when present. Keep fields missing in the
   raw response distinguishable from explicit values. Do not invent data.

`audit` covers store tabs only; it does not replace `stats` or `achievements`.
The latter commands read the legacy Steamworks configuration draft, including
unpublished changes saved with Save. They are not proof of what is published live.
They do not modify definitions, unlock achievements for players or publish.
Advanced achievement sets have no dedicated adapter; do not claim verified set
coverage beyond what the legacy endpoint actually returns. A schema mismatch or
failed response is an error, not an empty list.

The browser requires a single owner. Do not launch concurrent utilities against
the same profile. Reuse a still-running utility only when it belongs to this
ongoing conversation; otherwise close it normally before starting another.
Never copy old driver ports or session identifiers from a handoff note.

For an offline handoff, read the newest applicable private
`apps/<app-id>/schema-snapshots/<timestamp>/schema.json` referenced by the
continuation note. It contains `app_id` and `schemas.stats` /
`schemas.achievements.achievements`. Label snapshots as historical; use a fresh
browser read when the user asks what is currently configured. List commands return
JSON but do not automatically export a snapshot: preserve full responses privately
when asked to record them. Save operations additionally keep private before/after
backups under `apps/<app-id>/schema-backups/`.

### Editing and acceptance status

- Native creation and draft Save of both a stat and linked achievement have been
  exercised with explicitly requested content, including readback after reload.
  Existing manual records were preserved. Exact account-specific definitions,
  backup paths, remaining icons and game-integration work are in the private note.
- For stats, supply the complete desired applicable settings. For achievement
  names/descriptions, supplied language maps patch those languages and preserve
  the others. A new achievement requires English name and description.
- A progress stat is optional. An achievement may be unlocked directly by the
  game; linking a stat is useful for count/progress-based milestones. A linked
  stat must exist first and have compatible permission and numeric bounds.
- The utility configures Steamworks definitions; it does not implement game code.
  Do not modify the separate game project unless requested. Do not claim player
  unlocks work merely because the definition was saved.
- Native text inputs may omit the type attribute: validate the effective DOM
  `type` property. Native stat rows may become `dirty` without a `selected` class;
  identify the one added row by ID and validate its reviewed field semantics.
- If the user edits records manually, wait until they report Save is finished,
  read both schemas, reopen each editor and compare the full responses. Preserve
  their actual values and tokens; do not substitute earlier suggested values.

## Learning demonstrated actions

When the user says "record the action" or demonstrates a workflow, they mean
learn and preserve how to perform it so the assistant can do it later. A video
or a snapshot of the final result alone does not fulfill that request.
Start continuous private tab recording before the demonstration and confirm it
is active. Operation-scoped --video does not capture manual steps between commands.
Explain capture gaps such as system file dialogs and other tabs. Do not navigate
or run conflicting utility recordings while the user demonstrates the workflow.
After completion, inspect the sequence and native controls, preserve private
evidence, and document the reusable procedure in English without account data.
For automation, implement reviewed template recipes and an adapter with identity,
control semantics, acknowledgement and persistence checks. Distinguish observed
steps from verified automation; report gaps instead of inventing them. Learning
a procedure does not authorize unrelated live writes, deletion or publication.

## Autonomy and confirmations

The user prefers completing requested work without questions about routine steps.
Within the explicitly requested scope, proceed with reads, private backups,
straightforward English translations, technical API names, local edits, required
checks, draft Saves and reload verification without asking again at each step.
Make concrete intended content visible in a brief update before entry. Review
plan previews yourself against the request; showing a preview is not an additional
user approval gate when the requested change is already authorized.

Use the session's existing authorization. An explicit request to create or edit
specific store/stat/achievement content authorizes the necessary draft Save;
do not ask separately whether to save, continue, verify or update handoff notes.
A read-only request authorizes no remote content changes. Infer routine technical
details from established context, but never invent gameplay, contacts, assets or
materially different content to avoid a necessary clarification.

Ask only when a missing decision materially affects the result, instructions
conflict, a new destructive/publication action lacks authorization, or the runtime
requires permission. The assistant and utility must never publish changes, even
if a future user request asks for publication. Offer read-only pre-publication
diff inspection instead; publication is exclusively a manual user action. Do not
implement publication controls or invoke them while learning the diff workflow.
Do not treat an earlier creation request as consent
to delete records, publish drafts or make unrelated changes.

These preferences do not change sandbox, GUI, network or filesystem permissions.
Use required escalation tools when those boundaries block an authorized action;
explain that source briefly. Prefer applicable reusable command approvals over
repeated one-off prompts, without asking for unrestricted interpreter rules.

## Game build review submission

build-review reads the active app's landing-page Game Build status and the native
submission checklist, including promised features and languages. build-review-plan
previews a definition without opening/submitting the form. build-review-submit
uses the demonstrated Mark as ready for review modal and Update button to add the
app build to Valve's review queue. This is separate from prohibited publication.
It does not upload a binary, choose a build ID/branch or release the game.

Definitions require notes (empty is allowed), exact features/languages arrays from
the fresh read, and explicit attestations tested_on_another_pc,
reviewers_can_access_all_content, all_listed_features_implemented and
all_promised_languages_present. All four must be true for a submission. These are
claims requiring actual user confirmation for the build being submitted; never
infer them from completed store text, checked UI left from another request or
planned features. Store-text translations do not establish in-game languages.
The utility does not independently test the build or prove those claims.

Use already authorized concrete instructions without adding routine approval
gates. A request to implement this workflow does not authorize live submissions
as tests. No pending store/schema changes may exist. Private before/request/filled/
response/after backups precede submission. A persistent build-review-operation.json
guard blocks retries after uncertain outcomes. Inspect build-review and backups
before build-review-discard, which only clears the guard and cannot undo/cancel a
review. An app already in the queue cannot be submitted again by this adapter.

Native acknowledgement and queue state after reload establish submission; saved
notes are not exposed on the landing page for independent readback. Do not claim
notes persistence beyond native submission. Credentials in notes/artifacts must
stay private. No resubmission, cancellation, store-page review submission or
publication adapter is provided. See docs/review-and-diff.md for request fields and acceptance.

## Read-only pre-publication diff

Use pending-diff to navigate to the active app's technical Publish page and click
only View Diffs. This invokes the reviewed read-only native DiffApp handler, whose
transport uses POST /apps/diff/{app}. The HTTP method does not make this a draft
Save. Do not invoke Prepare for Publishing, Revert Changes or publication controls.
Neither the assistant nor the utility may publish, including on a future request.

The command returns technical-scope sections and revisions, exact added/removed
text and context runs. Omitted unchanged context is marked explicitly. Loading,
malformed results and failed requests are errors, not an empty change list; only
the exact native no-changes marker establishes an empty diff. A result with opened
sections but no textual changes is reported separately. All content and raw native
markup snapshots stay under private apps/<app-id>/pending-diffs/<timestamp>/.
Account names in revision notices must not enter repository examples or fixtures.
No pending local store/schema edits may exist before this navigation.

This adapter covers the demonstrated technical settings diff only. Do not claim
coverage of store-page text, assets, trailers, pricing or other publishing scopes.
See docs/review-and-diff.md for the command and result fields. Keep screenshots/journal enabled.

## Reading tags

Use `tags` only with the active app's Tag Wizard already open as the current
WebDriver window. It is read-only and does not navigate, change survey choices,
save or publish. It returns ordered developer tags, community tags, the embedded
catalog and current-step choices separately. Survey choices may differ from the
final prioritized tags. Do not infer public visibility from this read.
Per-tag descriptions are not extracted; null is unavailable data, not a definition.
Separate-tab switching, step navigation and general tag writes remain unsupported.
Keep app-specific tag snapshots and explanations in private storage. The headless
fixture verifies extraction, token filtering, identity and schema rejection.

## Trailer uploads and settings

Use trailers to read the complete ordered draft list. trailer-plan validates a
new upload locally and checks native controls without allocating a record.
trailer-upload takes definition (file, optional thumbnail and complete settings)
and optional timeout_seconds. It creates a native record, uploads through Steam's
cloud handler, waits for conversion, uploads the optional thumbnail, saves the
card settings and verifies the full list after reload. trailer-configure takes
trailer_id, settings and optional thumbnail for an existing converted trailer.
Settings require name, category, language, visible, highlighted and all_ages;
do not invent age suitability or visibility choices. Categories are returned by
the reviewed recipe (Gameplay is "1"). Use the exact ID from trailers.

Video inputs require ffprobe and MP4/MOV/WMV; thumbnails require 1920x1080 PNG/JPEG.
Private source/image and full-list backups precede mutations. A persistent
trailer-operation.json guard survives utility restarts after uncertain failures.
Use trailers and trailer-wait to inspect/wait, then trailers-discard only after
reviewing private backups. Discard does not delete records or undo uploads/Saves.
Do not retry creation blindly. No pending store/schema edits may exist.

The offline browser fixture exercises native creation, cloud upload/conversion,
thumbnail and settings Save with simulated responses. Live extraction is checked;
automated live writes still require acceptance using specifically authorized
content. trailer-delete requires trailer_id and expected_name from a fresh read.
It uses the reviewed native X and exact confirmation, backs up the full list and
thumbnail images, then reloads and verifies that only the requested trailer was
removed. It is immediate deletion with no extra Save; discard cannot undo it.
Trailers referenced by another trailer's base and unconverted trailers are
rejected. Never delete another record just to test the adapter. The local fixture
checks native confirmation, cancellation and rejection of an unexpected dialog.
Replacement, reordering, base/country editing and publication are unsupported.
Native conversion state "published" means video readiness and
does not establish store-page publication. See docs/trailers.md and docs/trailer-workflow.md.

## Installation client icons

Use `client-images` to inspect the active app's separate Installation → Client
Images page. `client-icon-upload` takes `slot` (`shortcut` or `app`) and `file`.
Requires no pending store/schema edits. Shortcut accepts 256/512 square PNG;
App Icon requires 184x184 JPEG; both are limited to 3,000,000 bytes. Native ICO,
Mac ICNS and Linux ZIP uploads are unsupported. These assets are not localized.
Shortcut upload disables automatic App Icon conversion. Upload immediately saves
an image draft, with private image/source backups, native acknowledgement and
all preview URLs checked after reload. No extra store Save or publication.
After an uncertain failure, inspect `client-images` and the private backups before
`client-images-discard`; discard only clears the local failure guard and does not
undo uploads. Never retry an uncertain upload blindly. Other assets without native
previews (Mac/Linux) are not read back by this adapter; do not claim coverage.


## Description media (Upload Custom Images)

Use `description-media` to read the Description tab's custom media groups,
`description-media-plan` with `definition` (`group`, `files` of `language` and
`file`) to validate and stage the files natively without sending, then
`description-media-upload` for requested MP4/WebM language versions. Steam
groups files named `<group>_<steam language>.<ext>`; the adapter uploads private
copies with those names, so source file names do not matter. Map a user's file
codes to Steam language API codes explicitly (for example zh_CN to schinese,
es_MX to latam, pt_BR to brazilian, ko to koreana, nb to norwegian).
Existing language versions are never replaced; replacement, deletion, static
images, alt text and description text editing are not covered. Upload stores
converted media immediately, with no store Save; the description shows it only
where the text references `{STEAM_APP_IMAGE}/extras/<group>` and after manual
publication. Native language recognition is checked by numeric ID against the
reviewed table in `templates/store.toml`; display labels differ between native
lists. After an uncertain failure inspect `description-media` and the private
backup before `description-media-discard`, which only clears the guard.
See docs/description-media.md.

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

## Translation jobs

Use `translate-localization --help` and docs/localization.md for provider/model selection.
Translate only languages present in the fresh export. Each fresh CLI agent gets
one target language, with sequential execution and private artifacts. Do not
supply the browser profile or Steam credentials to translators. Preserve original
exports. Models are user-selectable. Codex translations default explicitly to
gpt-6.1-terra with medium effort, overriding global CLI model/effort settings.
Use --reasoning-effort low or medium; do not inherit high effort for translations.
Claude retains its installed CLI model and effort defaults unless --model and
--reasoning-effort (passed to it as --effort) are given. List codes and readable labels
with --list before running a job.
Use localization-import-check against a fresh export before native import and
--verify against another export afterward. Use localization-import-plan then import-localization in the browser JSON
interface for reviewed native import; manual import remains an alternative. A translated
local file is not proof of a Steam draft Save. Do not publish automatically.


## Native localization imports

For completed translation jobs, use localization-import-plan with job, review the
preview, then import-localization with the same job. The operation validates native
controls, backs up a fresh source export, submits a private copy and verifies the
complete result after reload via another All Languages export. It saves a draft,
not a publication. No pending store/schema edits may exist. If it fails after file
selection, inspect export-localization and private import response/backups before
localization-import-discard. Discard clears the guard only; it does not undo the
upload. Never retry an uncertain import blindly. The offline import-check command
still supports human/manual imports with full before/after export comparison.

## Leaderboards

Use leaderboards for a fresh configuration list, leaderboard-plan for a complete
explicit definition, then leaderboard-create for specifically requested content.
Create submits immediately with private backups, native acknowledgement and
full-list verification after reload; no extra Save. Do not infer score ordering,
display format or restrictions. No pending store/schema edits may exist. After
uncertain creation inspect the current list and leaderboard-backups before
leaderboards-discard, which only clears the local guard and cannot undo creation.
Never retry blindly. Update, rename, delete, reset, player score operations and
publication are unsupported. See docs/leaderboard-workflow.md.

## Event drafts and event localization

Regular Update Community editors use event-open/attach/read/plan/fill/save/url and
event-export-localization. Attach selects one existing
app editor tab; use event_id if ambiguous. event-open selects the reviewed
A Game Update / Regular Update chooser in a new tab, reusing one unsaved editor
when present. event-fill leaves verified text for manual continuation without
Save. An explicit event_id opens a saved editor without changing its content.
Visual editor transitions wait for mounting readiness. Keep the tab open after
event-fill and save manually before another automated patch.
Blank new editors may be dirty from native initialization;
nonempty unsaved text remains protected. Other event types require manual setup.
Only unpublished drafts are writable. Saved Game Release events (type 10) are
edited like Regular Updates (type 13); creation stays Regular Update only. Save uses reviewed native text setters and
the native Save control, private backups, a persistent uncertainty guard and reload
verification. It returns event_url read from Publish's readonly public URL field.
Return that link in chat, explaining that public access follows manual publication.
Never invoke the publication button. Read location visibility separately from actual
public access or guaranteed impressions. Artwork uploads remain manual.

translate-event-localization supports normalized event JSON or native CSV Language
per row; list languages first, preserve raw exports and supply the correct event ID
because native CSV lacks identity. event-import-plan/import apply completed jobs
through native text setters, not the native file-import dialog. Inspect current
state/backups before event-discard after uncertain operations; discard cannot undo
creation or Save. Exact capture gaps and live-write acceptance limits are documented
in docs/event-workflow.md. Private event content and evidence belong outside Git.


## Base store and library artwork uploads

Use graphical-assets for fresh English base artwork reads, graphical-asset-plan
with explicit assets (slot, file, rules_confirmed), then graphical-asset-upload
for requested replacements. Review the exact returned native rules against the
source images before setting rules_confirmed true. Nine base slots and exact PNG
dimensions are documented in docs/artwork.md. Existing slots must be present; screenshots,
localized artwork, overrides and deletion have no adapters here.

The adapter selects base assets, prepares native previews, explicitly selects each
type and English, then handles Graphical Asset Rules one checkbox per browser turn
before Confirm and Upload. Native upload saves immediately. Do not add a store Save
or publish. Every browser step verifies AppID, editor identity and Save destination.
Private old images, source copies, response and full before/after state
are preserved. Compare all slots, languages and screenshot settings after reload;
verify downloaded image dimensions and RGB pixels. Steam converts capsules, hero
and background to JPEG and removes source alpha; Library Logo remains PNG and
requires separate transparency verification. Never loosen checks for unrelated
content to pass a Save.

A persistent graphical-assets-operation.json guards uncertain attempts. Read the
current assets and backups first. graphical-assets-verify resumes read-only checks
of an acknowledged upload from private source copies, without resubmitting.
graphical-assets-discard clears only the guard and cannot undo uploaded images.
No pending store/schema edits may exist. New artwork requires a fresh human
Placement Tool review and completion report.


## Curator Connect

Use `curators` to read native offer history, counters, quantities and raw statuses;
`curator-search` reads/searches the native name/tag/language/OS/VR filters and pages.
Use `include_options: true` only when the complete tag catalog/language choices
are needed; repeated searches omit that large metadata by default.
`curator-send-plan` previews explicit recipient IDs/names, 1..5 copies each and
message before `curator-send`. Sending immediately grants playable review-copy
offers and sends the message; it is not a store draft Save and needs no extra Save.
A request to implement or test the feature does not authorize live sends. Do not
choose recipients, copy counts or outreach text without the user's authorization.
Never enable the service, edit packages, expire offers or modify existing offers
through this adapter. No publication is implemented.

A persistent `curator-operation.json` guard blocks uncertain retries. Inspect
`curators` and private `curator-backups` before `curators-discard`; discard clears
local uncertainty only and cannot undo sends or revoke accepted licenses. Preserve
unrelated manual selection/message input. Management does not expose saved message
text; distinguish pre-submit readback from persisted offer/quantity verification.
An empty native status is unavailable, not a guessed pending/accepted state.
Accepted-copy counts are explicitly derived from offered minus remaining.
See docs/curator-workflow.md for complete schemas and live acceptance limits.


## Private curator selection profiles

Use `curator-profile` to read the active app's private profile and questionnaire,
`curator-profile-save` to save a complete definition, and `curator-profile-edit`
to patch only one criterion/priority/general section. The CLI
`./run.sh curator-profile wizard` conducts the questionnaire; `--section` edits
one section without restarting setup. These local operations need no Chrome.
The wizard edits the active profile by default, or starts `primary` when none
exists. `--profile` selects a different profile. Saving/editing validates the
complete definition, keeps a raw previous-file backup and makes that profile
active. Invalid input or an unfinished questionnaire must not overwrite it.
For a single change use `curator-profile-edit` with `section` and a `changes`
object; preserve all unrelated values. Priority edits use `section: priority`
and `changes: {order: [...]}` with all seven criterion keys exactly once.
Game-specific thresholds, genres and confirmed in-game languages belong only
under private `apps/<app-id>/curator-profiles/`, with backups. Do not hardcode
them into source/examples or infer game languages from store translations.
Read `active-curator-profile` and the selected profile from the active app's
private directory instead of reconstructing settings from chat or examples.
CLI examples for continuing an existing setup:

```bash
./run.sh curator-profile show
./run.sh curator-profile wizard --section audience
```

MCP profile read/save/edit and offline evaluation do not create a browser.
JSON Lines exposes the same requests inside its browser session. Keep profiles,
`curator-profile-backups` and `curator-screenings` under the private app directory;
other apps/users must not inherit these settings through repository defaults.

`curator-screen` applies the profile to bounded requested search pages and returns
compact rankings, exclusions, missing facts and coverage. `curator-evaluate`
evaluates timestamped supplied snapshots offline. No full audit or automatic
contact/send is authorized. Default screening is one native page and twenty
results; bounds are fifty pages and one hundred returned results per request.
Start at the requested/current native query page, deduplicate exact curator IDs
and report coverage explicitly. Never claim the whole catalog was searched from
a bounded sample. Native search supports up to three tags; a profile can evaluate
more preferred tags locally. Preserve the requested native query rather than
silently replacing it with profile tags or languages. Return compact shortlist
and exclusion details; complete assessments and raw inputs belong in the private
report, not repeated tool output.

Priority is lexicographic and user editable; required unknown facts require
review or explicit configured exclusion. Native last-updated
text is an activity proxy, not independent verification of the last review date.
Weekly regularity requires a complete recent review sample and each full week
must meet the minimum. Lifetime totals do not establish regularity. Editorial
quality, giveaway focus, small-indie specialization and social activity require
actual attributed observations. A channel link alone is not active-channel proof.
Never invent evidence to make a profile pass. Preserve raw review samples and
full reports privately; see docs/curator-profiles.md for schemas and limitations.
`curator-screen` with `read_reviews` (0..30) reads the public recommendation
lists (`sort=recent`) of the top non-excluded candidates as attributed evidence;
`curator-reviews` reads one curator. `curator-contacts` extracts email addresses
that curators themselves published on their store About page (description,
links) or linked Steam Community group summary; websites and social profiles are
not crawled, nothing is guessed, and it never contacts anyone. Keep collected
addresses in private storage only. These give review samples, per-day volume
and lifetime not-recommended share, not originality or giveaway judgments.
Native dates have no time zone. Unknown markup fails that curator's read; never
patch around it by guessing. Social channels are not crawled. The user decides
`daily_volume`/`negative_share` modes (off/penalize/exclude) and thresholds;
do not reinterpret them. `curator-classify` stores attributed per-app judgments:
unsuitable (excluded) for curators that are not reviewers or cover an unrelated
niche, disputed (shown separately) when fit is unclear. Give a concrete reason
and source; the user decides disputed cases. `curator-add` only clicks the native
Add to List control and verifies the unsaved list; it never sends, and it does
not authorize a later Send. `curator-copies` and `curator-remove` change or
remove one row of that unsaved list without navigating. `curator-message` only types a message into the
empty native field of such a list and verifies readback; the user presses Send.
Supplied review samples and subjective observations
must have an actual source and observation time; the tool attributes them but
does not independently verify them. Do not fill evidence flags from a curator's
marketing description, a lifetime review total or an assumption. User-confirmed
in-game languages are configuration claims, not independently tested builds.

Authenticated history/search and two-page profile screening have passed read-only
MCP checks. Automated live sending still needs acceptance with specifically
authorized recipients, quantities and message. Do not turn implementation,
successful screening or the existing private profile into consent to send offers.

### Curator outreach: lessons from the first live run

Accepted live (2026-12-02): screening with public review lists, user verdicts via
`curator-classify`, a 19-row list built with `curator-add` (per-row copies),
`curator-message`, a manual Send by the user and a fresh `curators` read that
matched every recipient and quantity. Automated `curator-send` is still not
accepted live; the user prefers to press Send personally.

- Recommended flow: `curator-screen` (with `read_reviews`), present recommended,
  consider and disputed candidates as tables with name, description and link,
  list exclusions grouped by reason, store the user's verdicts with
  `curator-classify`, then `curator-add` each approved curator, `curator-contacts`
  for their published emails, and `curator-message` with the approved text.
  Afterwards read `curators` and compare against the intended list.
- The unsaved list exists only in the open browser page. Quitting or restarting
  the utility loses it, and the page scripts are compiled into the binary, so an
  adapter fix needs a restart. Finish and test code changes before building a
  list, keep the utility running until the user has sent, and keep the ordered
  recipients (ID, copies, exact name, optional search term) in a private file so
  the list can be rebuilt with one script.
- To change copies or drop a recipient, use `curator-copies` or `curator-remove`
  on the open list instead of restarting and rebuilding it. Send English and
  other-language messages as separate lists, because one Send carries one message.
- Steam omits curators that already have the game from search results behind an
  exact note; `pagination.hidden_existing_offers` reports them. After a send,
  those curators no longer appear in search at all.
- Exact-name searches can miss names with punctuation such as "&"; pass a
  `search` with one distinctive word and language `all`.
- JSON Lines requests must each end with a newline. A request file without one
  leaves the utility waiting without a response.
- Copies: use the multiplayer state the user confirmed for the current build,
  not the store text or an old note. Offer extra copies mainly to curators with
  active video channels, where play with a friend is likely to be shown.
- Messages and emails: build them from the approved store description only; do
  not claim release dates, prices or features that are not confirmed. Write
  them in English with ASCII hyphens and sign with the developer name kept in
  private storage. Avoid wording that tells recipients how many copies others
  received.
- Email outreach is a manual user action. Return the addresses space-separated
  for the Bcc field (the user's own address in To) so recipients cannot see each
  other. Never send email or messages for the user.
