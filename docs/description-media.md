# Description media (Upload Custom Images)

The store editor's Description tab has a native "Upload Custom Images" widget for
media shown in About This Game and Special Announcements. Steam groups files by
name: `<group>_<steam language>.<ext>` files join one asset group, and the
description references the group (`{STEAM_APP_IMAGE}/extras/<group>`) so the store
page picks the viewer's language automatically.

This adapter adds localized MP4/WebM versions to one group. It does not edit the
description text, replace or delete an existing language version, change alt
text or publish the store page.

## Commands

```json
{"command":"description-media"}
{"command":"description-media-plan","definition":{"group":"example_clip","files":[{"language":"german","file":"/private/example_clip_de.mp4"}]}}
{"command":"description-media-upload","definition":{"group":"example_clip","files":[{"language":"german","file":"/private/example_clip_de.mp4"}]},"timeout_seconds":1800}
{"command":"description-media-discard"}
```

The same four tools are exposed over MCP.

- `description-media` reads every asset group with its languages and converted
  encodings (`poster.avif`, `mp4`, `webm` for videos), plus the language codes the
  store page offers.
- `definition.group` is the group base name: 1..64 lowercase letters, digits,
  `_` or `-`, not ending in a language suffix. It may be an existing group or a
  new one.
- `definition.files` lists one file per Steam language API code (`german`,
  `schinese`, `tchinese`, `koreana`, `latam`, `brazilian`, ...). Local file names
  do not matter: the adapter uploads private copies named
  `<group>_<language>.<ext>`.
- `timeout_seconds` (60..7200, default 1800) bounds the wait for native conversion.

## Validation

Offline: MP4 or WebM, at most 200,000,000 bytes (adapter limit), a decodable video
stream checked with `ffprobe`, at most 12 seconds (the native limit for animated
assets) and the same dimensions for every file. For an existing group the
dimensions must match the group's current size.

On the page: the reviewed recipe (`[description_media]` in `templates/store.toml`)
checks the widget feature target, AppID, editor item, the five native uploader
endpoints and the native uploader methods. The hidden native file input is
accepted only when it calls this widget's own drop handler. Every requested
language must be offered by the store page and absent from the group; replacing
an existing language is rejected. The native queue must be empty before staging.

The native uploader identifies the language from the file name. After selecting
the copies, the adapter compares each queued row with the request: file name,
size, dimensions, `pending` status, no native error or warning, the native group
name, and the native numeric language ID against the reviewed
`[description_media.language_ids]` table. The table is also checked against every
existing group, whose native IDs must map exactly to its listed languages. On any
mismatch the native Clear button empties the queue and nothing is sent.

`description-media-plan` performs all of these checks, then clears the queue. It
sends nothing to Steam.

## Upload and verification

`description-media-upload` repeats the plan checks, writes a private backup
(`apps/<app-id>/description-media-backups/<timestamp>/`: `before.json`, the
uploaded copies, the native queue), records the guard
`description-media-operation.json` and presses the native Upload button. The
native uploader converts the files on Steam (four in parallel) and stores each
language version immediately; there is no separate store Save.

After every row reports success, the page is reloaded and the full asset list is
compared with the backup: every other group and every existing language version
must be unchanged, the group must contain exactly the old plus the requested
languages, and each new version must have a video encoding. Each converted video
is downloaded from the Steam CDN into the backup and checked with `ffprobe`
against the source dimensions and duration (within 0.25 s).

Uploaded media appears on the store page only where the description references
the group and after the user publishes the store page manually.

## Referencing a group in the description

The native "copy name to clipboard" control copies the group reference
(`{STEAM_APP_IMAGE}/extras/<group>`, no extension), and the plain editor's image
button inserts `[img]` and `[/img]`. The full form is therefore:

```text
[img]{STEAM_APP_IMAGE}/extras/<group>[/img]
```

Every language has its own description text, so the reference must be inserted
into each translated description for Steam to show that language's version.
After a draft Save the widget's `data-props` `assets_list` lists, per language,
the asset references the saved description uses; this is native evidence that
the reference was recognized.

Per-language text edits use the existing description workflow: set `language`
in the private store config, `pull`, edit the pulled BBCode file, review `plan`,
then `fill` and `save`. The localization import adapter rejects a job when a
translated language leaves a field blank that the source language fills (for
example an English-only legal notice), so it does not fit edits of existing
translations in that situation.

## Failures

A failure before the Upload click clears the native queue and leaves no guard.
After the click, an error or timeout keeps the guard, which blocks further
uploads. Read `description-media` and the private backup first; native rows that
failed do not appear in the list. `description-media-discard` only clears the
guard. It does not remove uploaded media and cannot undo an upload. Never retry
an uncertain upload blindly.

## Limits

Static images (PNG, JPEG, GIF, WebP), replacing or deleting language versions,
alt text, the visual editor's insert button and description text are not covered.
The offline headless fixture covers identity, endpoint and AppID rejection,
staging, native language recognition, a stale React fiber tree, nested dropdown
components, upload completion and list verification.
