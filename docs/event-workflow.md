# Event drafts and localization

Regular Update events use the Steam Community editor, separately from the store
page editor. The user opens or creates a Regular Update editor manually. The
utility can attach to that existing tab without navigating away from manual work.
It does not automate the dashboard's event-type chooser.

Start with the normal app audit, then send JSON requests:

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
Regular Update drafts may be written. Editing a published event is unsupported.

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
Automatic live creation, Save/reload and translation application remain untested
until specifically authorized future content changes. Do not create duplicate
records or upload images merely to test the adapter.
