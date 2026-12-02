# Localization translation client

Translating a fresh All Languages export with installed AI CLIs and importing the result.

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
