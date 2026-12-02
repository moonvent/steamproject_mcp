# Event drafts and localization

## Overview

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
the sections below for commands, identity requirements, backup/retry rules
and acceptance limitations.

Regular Update events use the Steam Community editor, separately from the store
page editor. `event-open` opens a new tab and selects A Game Update, then Regular
Update through reviewed native choices. It reuses one existing unsaved editor or
chooser for the active app and rejects ambiguity. Choosing the type initializes
a local editor; only Save allocates a remote draft. `event-attach` selects an
existing editor without navigating away from manual work.

Call the relevant event command directly; each operation validates its target
page. Do not run a full store audit unless requested. Send JSON requests:

```json
{"command":"event-attach"}
{"command":"event-read"}
{"command":"event-export-localization"}
{"command":"event-url"}
```

If multiple editors are open, provide `event_id` to `event-attach`. An empty ID
selects an unsaved new editor. App, event ID, type, language controls and reviewed
native method sources must match. Unsupported editor types or changed sources
are errors, never guessed alternatives. Reads include all known localized text,
editable language codes, artwork references, tags, build link and visibility.
Native model data is not a claim that the event is publicly accessible.

For a new editor, use `{"command":"event-open"}` instead of `event-attach`.
For a saved editor, use `{"command":"event-open","event_id":"EVENT_ID"}`
with its actual ID. This opens the reviewed edit route in a new tab if needed,
reuses one matching editor without refreshing unsaved input, and does not change
the event. Only decimal IDs are accepted. Opening a saved editor remains available
for read-only recovery after an uncertain Save; opening a new one is blocked.
Use `event-fill` with the same definition format as `event-plan` to leave all
requested fields ready for manual continuation. It creates private before/request/
filled/after backups, checks model readback and remounts the visual editor so it
shows the requested body. It does not Save, reload or allocate a remote draft.
Mode transitions wait for the old visual editor to unmount and the new one to
mount, rather than relying on a fixed rendering delay.
The user must save this input manually before further automated patches. Leave
the utility and tab open during this handoff; closing loses unsaved text.
The native chooser can mark an empty new editor dirty. This state is accepted
only when every language's four text fields is explicitly empty; existing dirty
text remains protected.

`event-plan` previews and `event-save` applies a definition:

```json
{"command":"event-plan","definition":{"languages":{"english":{"event_title":"New control options","event_subtitle":"Choose your controls","event_summary":"New control options are available.","event_body":"[p]Choose the control mode that works best for you.[/p]"}},"visibility":{"store":true,"library_overview":true,"library_detail":true,"spotlight":false}}}
```

Send the same definition with `event-save` after reviewing the preview. Supplying
a language replaces its four text fields; omitted languages remain unchanged.
Visibility is optional; when supplied, all four booleans are required. Workshop,
scheduling, event type, build association, broadcasting and artwork are preserved,
without write adapters. Moderation restrictions are never cleared. Spotlight is
special featuring and should be selected explicitly, not enabled by default.
Enabling placement locations does not guarantee an impression for every player.

Title, subtitle and summary limits are 80, 120 and 180 UTF-16 units. Body uses
native event BBCode. ASCII hyphen-minus punctuation applies to new text. A new
event requires English title and body. Native text setters update the React model;
the unique native Save button creates or saves the draft. Only hidden, unpublished
Regular Update or Game Release (type 10, saved only) drafts may be written. Editing a published event is unsupported.

Private before/request/filled/acknowledgement/after files precede and document
writes. A persistent `event-operation.json` guard blocks retries after uncertain
outcomes, including restarts. Save acknowledgement, a fresh editor load and complete
text/settings/artwork/tag/build comparisons establish success. Automatically
computed schedule timestamps are reported but are not treated as editable settings.
Inspect `event-read` and backups before `event-discard`. Discard clears the local
guard only; it does not undo remote records or erase unsaved manual input.

Successful Save navigates to the Publish tab and reads only the readonly field
labelled `Event URL when publicly visible:`. Its app/event IDs and origin must
match. The result includes `event_url`, suitable for returning to the user in
chat, and `publicly_visible: false`. This is the future public URL, not a claim
that publication occurred. `event-url` retrieves it independently. Publication
controls are never invoked or provided as commands. Publication remains manual.

## Translation

`event-export-localization` writes a fresh private normalized JSON document from
the native editor model, containing only languages currently exposed by its
language controls. This is not Steam's native CSV download. The full model
snapshot accompanies it for backups and stale-source checks.

The editor's Description -> Export dialog also offers native CSV and XML. The
supported native input is **CSV, Language per row**, with exact columns
`language,body,subtitle,summary,title`. Quoted commas, quotes and newlines are
preserved as field values. The reserved empty-language row is retained unchanged.
Other layouts and XML are rejected; originals are backed up without modification.
Native CSV contains no app/event identity, so the caller must provide the correct
app and saved event ID explicitly.

```sh
./run.sh translate-event-localization --app APP_ID --event-id EVENT_ID --file /private/export.csv --list
./run.sh translate-event-localization --app APP_ID --event-id EVENT_ID --file /private/event.json --provider codex --languages french,german
```

Use actual private IDs and paths. Both native CSV and normalized event JSON are
accepted. Provider/model selection, sequential fresh CLI processes, private logs,
resume and preservation of existing translations reuse `translate-localization`.
Event length and BBCode checks apply to every translated language. A native CSV
job additionally writes `translated.csv` for manual native import. No paid
translation or browser write occurs with `--list`.

Codex jobs explicitly default to `gpt-6.1-terra` and `medium` reasoning effort.
Choose `--reasoning-effort low` or `medium`; global CLI model/effort settings do
not select these defaults. Both settings are stored and checked on resume.

For the normalized JSON workflow, use the returned private job directory:

```json
{"command":"event-import-plan","job":"/private/job"}
{"command":"event-import","job":"/private/job"}
```

Import compares the complete source language map with the current saved event,
requires completed targets, preserves other languages/metadata and uses the same
native text setters and draft Save/readback adapter. This is not automation of the
native Import file dialog. Native CSV can contain language rows unavailable in the
current editor; applying such a translated language is rejected explicitly. Prefer
the normalized export for the automatic workflow. Native CSV export/import buttons,
XML and image uploads still require manual handling.

## Acceptance

Live read extraction, saved artwork references, visibility and public URL retrieval
were checked on an authenticated unpublished event. Native CSV download and its
format were inspected read-only. Text entry had previously been read back, followed
by the user's manual draft Save and artwork upload. The continuous demonstration
recording covered the original partner tab only and missed the separate Community
editor. The exact manual upload/Save click sequence was not recorded.

The offline fixture exercises reviewed text setters, language and artwork
preservation, visibility, simulated native draft Save acknowledgement and public URL
extraction. It rejects changed methods, wrong app/URL, unsupported states and
publication. CLI integration tests use fake providers without model or Steam calls.
Draft Save/reload and translation application have passed authorized live
acceptance. The first remote Save of a new event was performed manually; automated
creation has offline fixture coverage. Do not create duplicate records or upload
images merely to test the adapter.

The reviewed chooser and text-only manual handoff were exercised with requested
content. All four English fields and the visible rich-text body were checked,
without Save or publication. Offline coverage also checks chooser identity,
ambiguity, handler drift, wrong origin/AppID and stale visual-editor remounting.
