# Trailers

Trailer list, uploads, settings, waiting and deletion. See also the [demonstrated procedure](trailer-workflow.md).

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
reordering have no adapter yet. See [the demonstrated procedure](trailer-workflow.md).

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
