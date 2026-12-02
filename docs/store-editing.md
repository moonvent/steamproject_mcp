# Store editing, recordings and audits

Sign-in, the interactive terminal, the JSON Lines interface, template checks, recordings and audit coverage for the Steamworks store editor.

## Sign in to Steamworks and open the app page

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

## Resume work and download localization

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
the source text. Completed translation jobs can be imported with the reviewed native localization adapter (see [localization](localization.md)).

The `save` command saves a store draft. Publishing is a separate manual step in
Steamworks; the utility does not publish automatically.

Other platforms can build the Rust binary and use a manually installed matching
ChromeDriver; the supplied shell installer and launcher target Linux.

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

## Reading Tag Wizard data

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

## Private storage details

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
