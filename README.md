# steamproject_mcp

Rust CLI for auditing and editing Steamworks store drafts, gameplay stats and
achievements through your own browser session. Includes a local MCP server over
stdio, an interactive terminal and a JSON-lines interface for coding agents.
No Steam password or partner API key is needed by the program.

The project and binary are named `steamproject_mcp`. The `mcp` subcommand uses
the official Rust SDK `rmcp` and reuses the reviewed browser adapters.
The private storage directory remains `steamproject-update` for compatibility
with existing configurations, browser profiles and backups.

## MCP connection

Build once with `cargo build`, install a matching ChromeDriver, then configure
your MCP client's stdio server with an absolute path to `run.sh`:

```json
{
  "mcpServers": {
    "steamproject": {
      "command": "/ABSOLUTE/PATH/TO/steamproject_mcp/run.sh",
      "args": ["mcp", "--app", "YOUR_APP_ID", "--video"]
    }
  }
}
```

Replace `YOUR_APP_ID` with your numeric AppID in your private client configuration.
Omit `--app` to use the private active app. Do not open another utility against the
same browser profile. Discovery and local profile tools need no Chrome session; the first browser
tool opens its target page.
Each adapter checks that page and its required controls. Sign in manually if
needed and retry the requested tool. The full `audit` is optional and runs only
when explicitly requested; it is not a startup prerequisite.

The MCP interface provides 31 named tools for audits, fields, source text,
stats/achievements, local plans, draft edits/Saves, read-only technical diffs and
Curator Connect history/search/offer sends.
Calls run sequentially in one browser session. Logs go to stderr; stdout contains
only MCP messages. Backups, AppID/language and template checks, native Save
acknowledgement, reload verification and the publication prohibition remain in
the existing adapters. No publication tool is exposed.

See [MCP workflow](docs/mcp-workflow.md) for all arguments, result formats,
cancellation behavior, direct binary startup and offline integration checks.

## Curator Connect

Use `curators` for current offer history and statuses, `curator-search` for native
name/tag/language/OS/VR filters and pagination, and `curator-send-plan` to preview
exact recipients, copy counts and message. `curator-send` submits specifically
authorized review-copy offers immediately through Steam. It uses private backups,
a persistent uncertainty guard and fresh history verification. It does not enable
the service, expire offers, change existing quantities or publish anything.
`curators-discard` clears local uncertainty only and cannot undo a send.

All five commands are also MCP tools. The real search extractor is checked;
automated live send acceptance requires authorized recipients and message.
See [Curator Connect workflow](docs/curator-workflow.md) for JSON examples,
result fields, recovery and acceptance limits.

Curator selection profiles are configurable per app/user. Start a local
questionnaire with `./run.sh curator-profile wizard`, or edit one criterion with
`./run.sh curator-profile wizard --section audience`. Profiles store priorities,
activity/follower thresholds, cadence, genres, quality, languages and optional
social preferences privately. `curator-screen` applies them to bounded search
pages and explains exclusions and missing evidence. With `read_reviews` it also
reads the public recommendation lists of the top candidates; `curator-reviews`
reads one curator's list. `curator-classify` marks curators unsuitable or
disputed for this game; `curator-add` clicks the native Add to List control
and `curator-message` types the message, both without sending. `curator-contacts` collects email addresses that curators
published on their About page or Steam Community group, for the user's own
follow-up mail. Profile/evaluation/review-list/classification/contact tools work
without opening Chrome. See [selection profiles](docs/curator-profiles.md).

## Open and run the project (Linux x86_64)

Install Git, Rust/Cargo (stable), Chrome or Chromium, Bash, curl, unzip and
Python 3. You need a Steamworks account with access to the app you want to edit.

Clone the repository and enter its directory:

```bash
git clone git@github.com:moonvent/steamproject_mcp.git
cd steamproject_mcp
```

SSH cloning requires an SSH key registered with GitHub. Alternatively, use HTTPS:
`git clone https://github.com/moonvent/steamproject_mcp.git`.

Open this directory in your editor or continue in the terminal. Install a matching
ChromeDriver and start the utility, replacing `YOUR_APP_ID` with your numeric AppID:

```bash
./tools/install_driver.sh
./run.sh --app YOUR_APP_ID
```

On the first run, Cargo builds the program and the utility creates a private app
configuration. Find your AppID in your Steamworks app list. Keep real AppIDs out
of source files and examples.

### Sign in to Steamworks and open the app page

1. Sign in to Steamworks in the Chrome window and complete Steam Guard. Enter your
   password and verification code directly in the browser.
2. The utility opens the app dashboard at
   `https://partner.steamgames.com/apps/landing/YOUR_APP_ID`.
3. If the editor does not open automatically after sign-in, click **Edit Store Page**
   on the app dashboard. The direct editor address is
   `https://partner.steamgames.com/admin/game/edit/YOUR_APP_ID`.
4. Call the operation for the page you need, for example `fields basic` to list
   Basic Info fields. Run `audit` only for an explicitly requested complete
   store-tab audit.

The Steamworks store editor requires permission to access the selected app. The
utility uses a dedicated Chrome profile and keeps the session in private storage,
so you may remain signed in on later runs. Use `quit` to close the utility session.

### Resume work and download localization

```bash
cd steamproject_mcp
./run.sh --app YOUR_APP_ID
```

In the running utility terminal:

```text
export-localization
```

The export downloads JSON from **Localization → JSON → All Languages** and reports
the file path. Keep translations and working copies in private storage outside the
repository. Empty fields may be absent from the export; export again after preparing
the source text. Completed translation jobs can be imported with the reviewed native localization adapter (see Localization translation client).

The `save` command saves a store draft. Publishing is a separate manual step in
Steamworks; the utility does not publish automatically.

Other platforms can build the Rust binary and use a manually installed matching
ChromeDriver; the supplied shell installer and launcher target Linux.

## Verified page templates and recordings

Page/tab/field recipes live in `templates/store.toml`. Before each read or edit,
checks verify Steamworks origin, AppID, editor/Save endpoint identity, unique form,
tab structure, and the target field's tag/type/name/ID. Tab transitions are awaited.
Unrecognized or changed fields are blocked, rather than located by fuzzy matching.
`fields` reports `template_reviewed` for editable references. Complex widgets need
explicit adapters; their absence is reported instead of guessed.

Checkout templates are reloaded for every operation. Installed binaries include a
fallback copy. `STEAMPROJECT_TEMPLATES=/path/to/store.toml` selects a reviewed custom
recipe file; unsupported schema versions and foreign origins are rejected.

Screenshots and the step journal are enabled by default **only after authenticated
entry to the configured app editor**. Login and Steam Guard screens are skipped.
Each command captures before/after/error screenshots; audits capture every visited
tab. Recordings remain private:

```text
runtime/runs/<run-id>/index.html     # visual timeline
runtime/runs/<run-id>/events.jsonl   # validation checks and operation results
runtime/runs/<run-id>/*.png          # native browser screenshots
runtime/runs/<run-id>/*.mp4          # optional native Chrome video
```

Enable video with `./run.sh --app YOUR_APP_ID --json --video`. It uses experimental
Chrome CDP `Page.startScreenRecording`/`stopScreenRecording`, without an external
recorder. Unsupported Chrome versions are explicitly reported; screenshots remain
available. Video records the page viewport, not other desktop windows, and audio
is disabled. The HTML timeline links screenshots, videos and the step journal.
Never share that private timeline as part of the source package.

## Private storage

Source files contain no real app/account configuration. Private data defaults to:

- Linux: `$XDG_DATA_HOME/steamproject-update` or `~/.local/share/steamproject-update`.
- Other platforms: the OS local application data directory (`dirs::data_local_dir`).

Override the whole private root with `STEAMPROJECT_HOME`. It contains:

```text
apps/<app-id>/store.toml     # local metadata and description files
browser-profile/            # authenticated browser session
runtime/                    # audits, backups, driver logs
tools/                      # downloaded ChromeDriver
active-app                  # last selected app
```

`./run.sh paths` prints the location. Private directories are owner-only on Unix;
the shell launcher uses umask 077. ChromeDriver is restricted to localhost.
An explicit `--config PATH` or `--profile PATH` overrides storage for that item;
keep those paths outside the source tree when sharing it.

## Interactive workflow

- `audit`: visit store-editor tabs and report Steamworks required-section markers,
  asset counters and empty visible fields. Empty optional fields are not blockers.
- `fields basic`: inspect editable controls on a tab. Reports IDs/names, labels,
  field types and select options without dumping values.
- `tab description`: switch tabs.
- `read`: read the base title and descriptions for the configured language.
- `pull`: copy current texts into your private local config, backing up the previous
  config. The description path is in `description_file` (Steam BBCode).
- `export-localization`: download the store editor's JSON export with All Languages
  into a new private `apps/<app-id>/localization/<timestamp>/` directory. Validates
  the export controls and downloaded JSON; does not save or publish the store page.
- `plan`: compare local texts against the browser.
- `fill`: fill the base title and descriptions, check readback, do not save.
- `save`: save the pending draft and reload to verify persistence. Never publishes.
- `discard`: reload the editor and drop pending form changes.
- `self-test`: temporary Unicode/BBCode input check, restores fields without Save.
- `quit`: close the session.

Before filling descriptions, use `pull`, edit the private files, then `plan`,
`fill`, `save`. Change `language` for another locale. Localized game titles need
a separate adapter; `name` is the base title. Steam can restrict renaming reviewed
games. JSON requests can also be pasted in the interactive terminal.

## Agent interface

```bash
./run.sh --app YOUR_APP_ID --json
```

Each stdin line is a JSON request. Stdout contains one JSON response per line
plus an initial `ready` event. The JSON browser starts blank; the first command
opens its target page. A full audit is optional. Progress and diagnostics go to stderr. This makes
it possible for an assistant to audit the game, explain gaps, and fill requested
values using the same browser session, without putting account data in prompts
or repository files.

```json
{"command":"fields","tab":"basic"}
{"command":"get","tab":"basic","field":"name:app[name]"}
{"command":"set","tab":"basic","field":"name:app[name]","value":"Your Game"}
{"command":"save"}
```

Use references returned by `fields` (e.g. `id:some-control` or `name:app[... ]`).
Supported generic controls: text, textarea, select, checkbox and radio. Pass boolean
values for checkboxes/radios, strings for text/select. Ambiguous names, hidden
fields, password fields, autocomplete widgets and submission buttons are rejected.
For full descriptions, use `pull`/`fill` so PHP and React language state stays in sync.

Additional requests:

```json
{"command":"tab","tab":"description"}
{"command":"pull"}
{"command":"plan"}
{"command":"fill"}
{"command":"discard"}
{"command":"upload","tab":"graphicalassets","field":"id:CONTROL_FROM_FIELDS","file":"/absolute/path/to/image.png"}
{"command":"quit"}
```

File upload is explicit: some widgets send files immediately. Selection is reported
as selection, not as proof of completed upload. Unnamed upload controls and complex
widgets require dedicated adapters. `Publish` is read-only, and publication stays
manual. Standard Save submits the editor form, so avoid simultaneous manual edits
on other tabs. Configuration text patches and generic field patches are separate;
save or discard one before starting the other.

## Stats and achievements

Use the existing browser session. These commands open the separate **legacy**
Steamworks settings pages, not the store editor:

```json
{"command":"stats"}
{"command":"achievements"}
{"command":"technical-inspect","section":"stats"}
```

`stats` and `achievements` read the current draft schema through the editor's
reviewed same-origin JSON read routes. `technical-inspect` reports controls in the
reviewed editor container. These commands do not save or publish anything.

Prepare one record at a time. These are synthetic examples, not suggested game
content:

```json
{"command":"stat-plan","definition":{"api_name":"stat_rounds","type":"INT","display_name":"Rounds completed","permission":0,"increment_only":true,"aggregated":false,"default":0,"min":0}}
{"command":"schema-save"}
{"command":"achievement-plan","definition":{"api_name":"ACH_TEN_ROUNDS","display_name":{"english":"Round Trip"},"description":{"english":"Complete ten rounds."},"permission":0,"hidden":false,"progress":{"stat":"stat_rounds","min":0,"max":10}}}
{"command":"schema-save"}
```

The plan reports create/update, current values, desired values and whether anything
changes. It is local and makes no remote edits. A matching API name updates the
existing record; a new name creates a record. Renaming and deleting are unsupported.
`schema-save` applies the pending plan, saves a **Steamworks configuration draft**,
reloads, and reads back persisted values. Publication remains manual and separate
from store-page publication. An unchanged plan does not submit a Save.

Stat definitions replace all applicable settings. Optional `min`, `max`,
`max_change` and `window` are cleared when applicable and omitted/null; `default`, `permission`,
`increment_only` and `aggregated` default to 0, 0, false and false respectively.
Use `INT` for signed 32-bit counters, `FLOAT` for fractional values, or `AVGRATE`
with a positive `window`. Inactive settings for the other stat types are preserved.
AVGRATE does not support increment-only, aggregation or
max-change settings. Existing stat types cannot be changed through this adapter.
Permissions are 0 = Client, 1 = Game Server, 2 = Official Game Server.

Achievement definitions specify permission, visibility and optional progress;
omitting `progress` removes its association. Localized name/description maps update
only supplied languages and preserve existing translations. New achievements need
English names and descriptions. Blank localized text is rejected. A progress stat
must already exist, use the same permission, and admit the requested numeric range.
Stats cannot be changed in ways that invalidate existing linked achievements.
Native localization tokens are preserved or generated from the API name.

Before mutation, the utility compares both schemas with the plan snapshot and
backs up their raw contents plus the target definition under private storage:
`apps/<app-id>/schema-backups/<timestamp>/before.json`. The persisted response is
written to `after.json`. Screenshots and the journal cover these editors too.
Do not edit the same configuration manually while applying a plan.

Steam's native New controls may allocate a draft record immediately. Consequently,
creation happens only inside `schema-save`, and a failed attempt cannot be retried
blindly. Read the draft and private backup first. `schema-discard` drops the local
plan and reloads unsaved inputs after an attempt; it does **not** delete allocated
records or undo saved changes. A new plan starts from the current remote state.
The pending local plan is held only for this utility session.

Store edits and schema plans cannot be pending together. Finish the current plan,
then use `store-open` to return to the store editor. `save` remains the store draft
command; `schema-save` is explicitly for stats/achievements.

Validate a local achievement icon without a browser or account configuration:

```sh
./run.sh validate-achievement-icon /path/to/achievement.png
```

The validator decodes the actual file contents, accepts PNG/JPEG, and rejects
damaged images, non-square images and dimensions below 64x64. It returns JSON on
success and exits unsuccessfully on invalid input. Steam recommends 256x256 PNG;
larger square images are accepted and scaled down by Steam. Other valid sizes
and JPEG produce recommendations rather than errors. Colorful achieved and
grayscale unachieved icons are recommendations, not enforced pixel rules.
See [Steam's achievement icon documentation](https://partner.steamgames.com/doc/features/achievements/ach_guide#icons).
This command only validates a local file; it does not upload, save or publish it.
The achievement upload adapter calls this validator before sending files.

Upload or replace an icon on an existing achievement:

```json
{"command":"achievement-icon-upload","api_name":"ACH_EXAMPLE","file":"~/Pictures/achieved.png","gray":false}
{"command":"achievement-icon-upload","api_name":"ACH_EXAMPLE","file":"~/Pictures/unachieved.png","gray":true}
```

Create the optional stat first, then create/save the achievement with the commands
above, and upload its icons. `gray` selects the unachieved slot; it does not convert
the image to grayscale. Paths support a leading `~/`. Files must pass local
validation and the native 3,000,000-byte limit. No resizing, padding or cropping
happens automatically. Prepare a separate copy if the source needs adjustment.

Each Upload immediately writes that icon to the Steamworks configuration draft;
no additional achievement text Save is needed. The adapter validates the form's
AppID, record IDs, slot, destination and native callback; backs up both schemas
and current icon files privately; uploads a validated private copy; waits for the
native acknowledgement and updated preview; then reloads and verifies the
persisted URL while requiring all other fields, icons, records and stats unchanged.
It also downloads and validates the resulting CDN image. No publication occurs.
After an uncertain upload, inspect the private backup, use `schema-discard` to
reload the editor, and read current schemas before another mutation. Discard does
not undo an upload. Completed earlier uploads remain saved if a later one fails.

Delete a specifically authorized achievement with
`{"command":"achievement-delete","api_name":"ACH_EXAMPLE"}`. This immediately
deletes that definition from the configuration draft through its native Delete
button and exact confirmation dialog. It is not a local plan and is not undone
by `schema-discard`. The utility backs up both schemas, reloads, and requires
the target to be absent while every other achievement and all stats stay unchanged.
If the result is uncertain, read the current schemas and backup before any retry.
Delete a specifically authorized stat with
`{"command":"stat-delete","api_name":"stat_example"}`. The command refuses
stats still linked to achievements. Remove the authorized achievement or its link
first. The native stat Delete control acts immediately without a confirmation
dialog; the utility validates the target row, backs up both schemas and verifies
after reload that only that stat disappeared. Discard cannot undo deletion.
Clearing an individual achievement icon remains unsupported;
the legacy editor allows uploading/replacing icons rather than clearing them.

Achievement **sets, bulk import and publication
are unsupported** by these adapters. Existing icons are preserved and checked.
Supply icons manually in Steamworks for now. A schema record alone does not add
game integration: the game must update stats/unlock achievements via Steamworks.

The legacy page structure and read routes were checked on authenticated pages.
Creation/editing were exercised on a synthetic offline Chrome fixture. Subsequent
authorized creation of a stat and linked achievement passed native draft Save and
readback after reload. Live writes require authorization for specific definitions;
do not perform them merely to test this feature. See Valve's [stats documentation](https://partner.steamgames.com/doc/features/achievements)
and [achievement guide](https://partner.steamgames.com/doc/features/achievements/ach_guide).

## Template maintenance

A mismatch stops that operation and produces an error snapshot when still on the
authenticated app editor. Inspect the changed page, review the recipe update, then
retry. Do not regenerate templates automatically from a failed page. The template
contains structural metadata only, with no partner account data or real AppIDs.

## Audit coverage

The audit reads all accessible **store-editor** tabs, including publication status
without clicking publish controls. It trusts Steamworks `.required_status` markers
and asset counters instead of guessing that every blank is mandatory. Reports are
private at `runtime/audit.json`. A tab that cannot be read is reported as an error.
Stats and achievements have separate commands and are not included in this audit.
Complex wizard state, pricing, other technical app settings, build management and Valve
review requirements are not comprehensively validated by this audit. Web UI changes
may require adapter updates. This is an independent tool, not an official Valve SDK.

## Development and distribution

```bash
./run.sh --headless
cargo test
cargo clippy -- -D warnings
cargo package --list --allow-dirty
cargo package --no-verify --allow-dirty
```

The Cargo package uses an explicit allowlist for source, examples, docs and scripts.
It excludes profiles, metadata, reports, driver binaries and build output. The
resulting `.crate` archive is suitable for sharing as source; publishing to crates.io
or GitHub is a separate action. The repository is MIT licensed.

Environment: `STEAMPROJECT_HOME`, `CHROMEDRIVER`, `CHROME_BINARY` (installer).

### Reading Tag Wizard data

Open the active app's Tag Wizard manually in the utility-owned browser, then send
`{"command":"tags"}` (or `tags` interactively). The command reads the current
window without navigating, changing selections, saving or publishing. Finish
pending utility edits first. A separate wizard tab must be the WebDriver's current
window; tab switching and tag mutation do not yet have utility commands.

The response separates ordered `developer_tags`, `community_tags`, the embedded
tag `catalog`, and the current step's `choices`. Survey answers are not proof that
those tags made the final prioritized list. This read does not prove public store
visibility. No per-tag Steam descriptions are currently extracted:
`steam_description: null` means unavailable, not a generated definition.
The reader validates the app, native page identity and bootstrap schema, and
returns only tag data rather than scripts, account details or session tokens.
Screenshots and journals remain private. Publication stays manual.

### Installation client icons

Use the separate Installation → Client Images editor with no pending store or
schema edits. These assets are not language-specific:

```json
{"command":"client-images"}
{"command":"client-icon-upload","slot":"shortcut","file":"~/Pictures/shortcut.png"}
{"command":"client-icon-upload","slot":"app","file":"~/Pictures/app.jpg"}
```

The shortcut adapter accepts 256×256 or 512×512 PNG; Steam generates the ICO.
The app adapter requires 184×184 JPEG. Each file must be at most 3,000,000 bytes.
Native ICO input, Mac ICNS and Linux ZIP uploads are not implemented.
Shortcut upload explicitly disables automatic app icon conversion, preserving a
separately supplied App Icon. Each Upload immediately saves the image draft;
there is no additional store Save and nothing is published.

The adapter validates the page identity, native form, target, file input and
callback, backs up current preview images and the source file privately under
`apps/<app-id>/client-image-backups/`, observes native acknowledgement, reloads
and compares all four image previews, and downloads the saved target image.
Screenshots, journal and optional video cover this editor. Mac/Linux assets have
no native preview here; the adapter submits only the requested PNG/JPEG form.
After an uncertain failure, read `client-images` and inspect the private backup
before `client-images-discard`; this only clears the local failure guard and
cannot undo uploads. Do not retry an uncertain upload blindly.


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

## Localization translation client

Export a fresh JSON file with `export-localization` after finishing source edits.
Keep that original unchanged. List the languages actually included in the file:

```sh
./run.sh translate-localization --app APP_ID --file /private/export.json --list
```

Run either installed CLI with an explicit model chosen by the user:

```sh
./run.sh translate-localization --app APP_ID --file /private/export.json --provider codex --model MODEL_ID
./run.sh translate-localization --app APP_ID --file /private/export.json --provider claude --model MODEL_ID
```

Codex translations default explicitly to `gpt-6.1-terra` with reasoning effort
`medium`, independent of global CLI model/effort settings. Use
`--reasoning-effort low` for the faster option; this translation interface accepts
`low` or `medium`. `--model` overrides the model. Claude retains its CLI model
and effort defaults unless `--model` / `--reasoning-effort` (passed as `--effort`) are given. Model and effort are recorded
in each private job and must match when resuming. Existing CLI sign-in
is required; no provider credentials are stored by this utility. Each fresh agent
process receives source text and exactly one target language. Processes run
sequentially; a private app lock prevents simultaneous jobs. The client never
provides the browser profile or Steam credentials to a translator. Codex runs in
read-only sandbox mode; Claude runs with no tools or MCP servers. Source prose is
provided as data, not as agent instructions.

All non-source languages present in the export are targeted. Use
`--languages french,german` to narrow that list. Codes and readable labels are
printed during progress. Nonempty existing translations are preserved unless
`--overwrite` is supplied. Original exports, prompts, raw responses, logs,
per-language results, `job.json` and `translated.json` remain in private app
localization storage. An interrupted job can be continued with the same options
and `--resume /private/job-directory`. Changed source/options are rejected.
Inspect any leftover `translation.lock` after a crash before removing it.

Structural validation checks field keys, blank fields, BBCode/URL tags, hardware
numbers, the 300 UTF-16-unit short-description limit and ASCII-only dash
punctuation. These checks do not establish linguistic quality or factual accuracy;
review the translations. A failed language stops the job and preserves completed
results for resume. `--timeout-seconds` limits each individual CLI invocation.
Translation creates a local file and does not Save, submit for review or publish.

Prepare integration using a fresh export of the active store. This rejects stale
source text, a different store item, incomplete jobs and unrelated file edits,
and preserves a private pre-import copy:

```sh
./run.sh localization-import-check --app APP_ID --job /private/job-directory --file /private/current-export.json
```

The browser JSON interface supports reviewed native import of a completed job:

```json
{"command":"localization-import-plan","job":"/private/job-directory"}
{"command":"import-localization","job":"/private/job-directory"}
```

The plan exports current text, rejects stale sources or incomplete translations,
preserves a backup, and validates the exact file input, native button, handler and
form destination. Upload uses a private copy and the native Upload Localization
button. It reloads and exports again to compare all translated and unchanged
fields. No publication is performed. An uncertain upload blocks further writes:
inspect `export-localization`, the private response and backups before
`localization-import-discard`. Discard only clears the local guard, never rolls
back an upload. Do not retry blindly. `localization-inspect` is read-only.

Manual native import remains an alternative. After manual import and its required
confirmation, download another All Languages JSON and verify the complete result:

```sh
./run.sh localization-import-check --app APP_ID --job /private/job-directory --file /private/after-export.json --verify
```

Only LF/CRLF normalization is accepted during comparison. Publication and review
submission are separate and are not automated. If navigation through AppID is
unavailable, `{"command":"store-open","item_id":STORE_ITEM_ID}` can open the
reviewed editor route using the store item ID from a private localization export.
The adapter still validates the active AppID; a store item ID is not an AppID.

New text written through descriptions, generic fields, schema definitions and the
translation client rejects Unicode dashes. Use ASCII hyphen-minus (-). Read-only
exports and private backups retain original text unchanged.

Offline integration checks for both provider protocols, sequential language jobs,
resume and complete import-file verification are available without model calls:

```sh
cargo build
python3 tools/test_localization_cli.py
```

## Trailers

Call `trailers` directly. The latter returns the ordered draft list in
`result.schema.trailers`, including exact IDs, settings, base association, country
restrictions, thumbnail and preview URLs, readiness, processing and error state.
Credentials and native hidden tokens are excluded. A stale upload status label
can remain after conversion; use `ready`, not that label alone.

`trailer-plan` validates local inputs and reviewed native controls without
creating a record. `trailer-upload` repeats that preflight, creates one native
trailer, uploads through Steam's registered drag-and-drop/cloud implementation,
waits for conversion, optionally uploads a thumbnail and saves the card settings.
It checks native acknowledgements, reloads, compares the complete ordered list
and downloads the persisted thumbnail. It preserves other trailers. Each command
uses a complete settings object; age suitability and visibility must be explicit.

```json
{"command":"trailers"}
{"command":"trailer-plan","definition":{"file":"/private/media/trailer.mp4","thumbnail":"/private/media/thumbnail.png","settings":{"name":"Example Trailer","category":"1","language":"english","visible":true,"highlighted":true,"all_ages":true}}}
{"command":"trailer-upload","definition":{"file":"/private/media/trailer.mp4","thumbnail":"/private/media/thumbnail.png","settings":{"name":"Example Trailer","category":"1","language":"english","visible":true,"highlighted":true,"all_ages":true}},"timeout_seconds":1800}
```

Choose the actual settings for the supplied content. Category values: `1` Gameplay,
`2` Teaser, `3` General / Cinematic, `6` Interview / Dev Diary. Language codes must
match the reviewed native options. `visible: false` requires `highlighted: false`.
Name accepts 1-200 characters without control characters or surrounding spaces.
A duplicate display name blocks creation; inspect the existing record instead.

Video validation requires `ffprobe` on PATH and a nonempty MP4, MOV or WMV with a
video stream and positive duration. The adapter's local size limit is 20 GiB.
Thumbnail is optional; omit it to keep the generated/existing thumbnail. A supplied
thumbnail must be a 1920x1080 PNG/JPEG, at most 20 MB. These size limits belong to
this adapter, not a claim about Steam's server limits. `~/` paths are supported.

To edit an existing converted trailer, send `trailer-configure` with `trailer_id`
from `trailers`, the complete `settings` object above and optional `thumbnail`.
Base association and country restrictions are preserved. Video replacement and
reordering have no adapter yet. See [the demonstrated procedure](docs/trailer-workflow.md).

`trailer-delete` requires `trailer_id` from a fresh `trailers` response and
`expected_name` matching that exact record. It immediately deletes one explicitly
authorized, converted trailer through its native X button and exact browser
confirmation. No extra Save is needed. It preserves private full-list and image
backups, verifies the native response and reloads to check that only that record
disappeared and all other values and list order stayed unchanged. A trailer used
as another trailer's base cannot be deleted by this adapter. On uncertainty, the
persistent guard applies; inspect before clearing it. Discard cannot undo deletion.

```json
{"command":"trailer-delete","trailer_id":"ID_FROM_TRAILERS","expected_name":"Exact trailer display name"}
```

`trailer-wait` takes `trailer_id` and optional `timeout_seconds` (default 1800,
range 1-3600). It waits for the existing native conversion process without
creating or reuploading anything. A timeout or uncertain mutation leaves a private
persistent guard at `apps/<app-id>/trailer-operation.json`, with the affected ID
when known and a backup path. Inspect `trailers`, use `trailer-wait` if needed and
review `apps/<app-id>/trailer-backups/` before `trailers-discard`. Discard clears
only the guard; records, files and saved settings remain on Steam. Never retry
creation blindly. Pending store/schema changes cannot mix with trailer commands.

Backups preserve source files, existing thumbnail images, before/after lists and
filtered acknowledgements. Screenshots/journal stay enabled. Successful writes
report `saved`, `verified_after_reload` and `published: false`. The native video's
conversion state named `published` is distinct from publishing the store page.
No publication is performed. Authenticated read extraction and the offline native
handler fixture (including deletion, cancellation and unexpected-dialog rejection)
have been checked. Manual deletion was observed and verified after reload; live
automated uploads/Saves/deletions still need acceptance using specifically
authorized content.

## Read-only pending technical diff

Publication belongs exclusively to the human user. The assistant and utility must
never publish, including in response to a future request. The supported inspection
workflow is the technical Publish page followed by its **View Diffs** link:

```json
{"command":"pending-diff"}
```

This command navigates to the active app's `/apps/publishing/<app-id>` page,
validates identity, unique control semantics and reviewed native handlers, then
clicks only View Diffs. Native `DiffApp` uses POST `/apps/diff/<app-id>` with
`section: technical`; this is read-only inspection. No prepare, revert, Save or
publication control is invoked. No pending local store/schema edits may exist.

The result includes `scope`, `status`, `sections`, complete rendered `text` and
ordered `runs`. Each section includes its name, `from_revision`, `to_revision`,
`added` and `removed` text arrays and context runs. Text preserves tabs, newlines
and all original punctuation. `context_elided` marks native omission of unchanged
context; the adapter does not invent omitted values. An explicit native no-changes
marker yields `status: no_changes`; an unloaded/failed/malformed result is an
error. Opened sections without textual changes have a separate status.

Private snapshots are saved under `apps/<app-id>/pending-diffs/<timestamp>/`:
`diff.json` contains the report and `native-diff.txt` preserves the exact native
result markup. Native tokens and unrelated form/account controls are excluded;
revision notices may include account names, so keep these artifacts private.
Screenshots/journal support the authenticated technical publishing page.

Coverage is the demonstrated technical metadata diff. This is not a combined
review of store-page drafts, descriptions, localization, graphical assets,
trailers or pricing. Those scopes require their own reviewed adapters. No
publication command exists. The offline fixture verifies native read dispatch,
change direction, whitespace preservation, explicit empty results and rejection
of changed controls/handlers, ambiguous controls, unexpected markup and failed
results. Fresh authenticated read extraction has also been checked.

## Game build review queue

Game build review submission is separate from publishing metadata, publishing a
store page and releasing the game. Publication by the assistant and utility stays
prohibited. This adapter only submits the active app build for Valve review
through the landing page's **Mark as ready for review...** dialog and **Update**.
It does not upload a binary or select a build ID/branch. The native form sends an
app-level request; any testing branch instructions belong in the explicit notes.

Start with:

```json
{"command":"build-review"}
```

This read-only command returns `status` (`ready_to_submit`, `in_review` or
`unsupported`), exact native state text and submission date when present, the
four assertion labels/details, and promised `features` and `languages` arrays.
Unsupported state is not evidence of a missing submission. Unknown controls or
changed native handlers fail rather than being guessed. The currently reviewed
recipe requires the four demonstrated native checklist rows.

A definition contains `notes`, `attestations`, `features` and `languages`.
Copy the exact two arrays from the fresh read. Confirm the assertions from actual
checks on the intended build; the tool does not test the game. In particular,
translated store text does not establish that in-game languages are implemented.
Example values below are synthetic and must be replaced with the real checklist:

```json
{"command":"build-review-plan","definition":{"notes":"Example testing instructions.","features":["Example feature"],"languages":["English"],"attestations":{"tested_on_another_pc":true,"reviewers_can_access_all_content":true,"all_listed_features_implemented":true,"all_promised_languages_present":true}}}
```

The plan validates current native controls and previews the request without opening
or submitting the modal. To submit already authorized content, use
`build-review-submit` with the same definition. All assertion fields are required
and must be explicitly true; omitted or false assertions block submission. An
already queued build is rejected. Notes may be empty. Notes must use ASCII dashes
and have no surrounding whitespace, because the native handler trims them.
The native checklist must still match the supplied feature/language arrays.

Before submission the adapter preserves the request, current state and filled
checklist privately under `apps/<app-id>/build-review-backups/`. It uses only the
reviewed modal controls and native POST `/apps/markbuildforreview/<app-id>`, checks
filtered acknowledgement and verifies the review queue and submission-date text
after reload. Successful results include `submitted`, `verified_after_reload` and
`publication_performed: false`. The landing page does not expose saved notes for
independent readback; no stronger claim about notes persistence is made.

On an uncertain outcome, `apps/<app-id>/build-review-operation.json` persists
across restarts and blocks writes. Read `build-review` and inspect private backups
before `build-review-discard`. Discard only clears the local guard; it does not
cancel or undo a submitted review. No pending store/schema changes may exist.
Notes can contain private testing instructions or credentials; never put them in
repository examples, public logs or GitHub. Screenshots/journal remain enabled.

The user demonstrated submission, and the resulting native queue status was read
without writes. Offline browser acceptance exercises the native opener, checklist,
notes and submit handler with a simulated transport/queue. It covers missing
assertions, stale promises, repeated/rejected requests and changed controls or
handlers. Live automatic submission/reload acceptance still requires a separately
requested review submission; it was not repeated as a code test. Resubmission,
cancellation, store-page review submission and publication are unsupported.

## Leaderboards

`leaderboards` reads configuration from the separate native Leaderboards page,
without player scores. `leaderboard-plan` previews a complete definition;
`leaderboard-create` creates it immediately, with private backups, native
acknowledgement and full-list verification after reload. There is no extra Save.

```json
{"command":"leaderboards"}
{"command":"leaderboard-plan","definition":{"newName":"example_score","display_name":"Example Score","sortmethod":"2","displaytype":"1","onlytrustedwrites":"0","onlyfriendsreads":"0","onlyusersinsameparty":"0","limitglobaltopentries":0,"limitrangearounduser":0}}
```

Use the same definition with `leaderboard-create` only for requested content.
All settings are explicit; plan does not submit. An uncertain operation blocks
writes until current state and private backups are inspected, followed by
`leaderboards-discard`. Discard does not undo creation. No update, deletion,
reset, score editing or publication support. See
[the procedure and acceptance limits](docs/leaderboard-workflow.md).

## Event drafts and translations

Regular Update events have a separate Community editor. Use `event-open` to open
the reviewed new-event chooser, supply `event_id` to open a saved editor, or use
`event-attach` to select an existing tab, then
`event-read`, `event-plan` and `event-save`. `event-fill` takes the same definition
and leaves the fields ready for manual continuation without Save or reload;
keep the tab open and save manually before another automated patch. Saves create or
update unpublished drafts, preserve other languages and artwork, verify after a
fresh load and return the public URL from the Publish tab without publishing.
`event-url` retrieves that URL independently. Visibility settings cover the store,
library overview/detail and explicitly chosen Spotlight featuring.

`event-export-localization` writes normalized private event JSON.
`translate-event-localization --event-id EVENT_ID --file FILE --list` lists target
languages; omit `--list` and select the provider/model to translate. Native event
CSV in Language per row format is also supported, preserving its original and
writing a translated CSV for manual import. `event-import-plan` / `event-import`
apply completed jobs through native text setters and verified draft Save.
Publication and artwork uploads remain manual. See
[the event workflow](docs/event-workflow.md) for commands, identity requirements,
backup/retry rules and acceptance limitations.


## Base store and library artwork replacement

`graphical-assets` reads the English base store and library draft image URLs,
localized preview links and screenshot configuration. It selects the existing
base asset set, never a temporary override. This adapter currently requires all
nine existing base images; it replaces artwork rather than creating missing slots.

```json
{"command":"graphical-assets"}
{"command":"graphical-asset-plan","assets":[{"slot":"header_capsule","file":"/private/header.png","rules_confirmed":false}]}
{"command":"graphical-asset-upload","assets":[{"slot":"header_capsule","file":"/private/header.png","rules_confirmed":true}]}
```

Use slots `header_capsule` (920x430), `small_capsule` (462x174), `main_capsule`
(1232x706), `vertical_capsule` (748x896), `page_background` (1438x810),
`library_header` (920x430), `library_capsule` (600x900), `library_hero` (3840x1240)
and `library_logo` (1280x720, transparency required). Sources must be PNG, at most
30 MB, with distinct filenames. Supply only the specific requested slots.

Plan validates local files and returns the exact native graphical rules. Inspect
the images against those rules before setting `rules_confirmed` to true. Upload
uses the reviewed native preview, explicit category/English selection, Graphical
Asset Rules checkboxes and Confirm and Upload. A private before-image backup and
source copies precede submission. Native HTTP acknowledgement, success redirect,
reload, full asset/screenshot comparison and downloaded-image comparison verify
the result. AppID, editor identity and the native Save destination are validated
on every browser step, including immediately before submission and confirmation.
Steam reencodes capsule, hero and background artwork to JPEG, which removes
source alpha. The result reports RGB pixel error rather than claiming byte
equality. Library Logo PNG transparency is checked separately.

Upload immediately saves the image draft. No extra store Save or publication is
performed. No pending store/schema edits may exist. After an uncertain operation,
inspect `graphical-assets` and private `graphical-asset-backups/`. If native
acknowledgement succeeded, `graphical-assets-verify` resumes read-only comparison
from the backed-up source copies without another upload. Otherwise review state
before `graphical-assets-discard`. Discard only clears the persistent failure
guard and cannot undo uploads. Never retry an uncertain upload blindly. Screenshots, video,
localized artwork writes, overrides, deletion and publication are not implemented
by these commands. New artwork still requires human Placement Tool review.
