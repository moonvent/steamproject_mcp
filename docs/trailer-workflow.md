# Demonstrated trailer workflow

The manual workflow was observed on 2026-11-01. Private footage and exact
app-specific settings are referenced by the private continuation note.

1. Open Trailers, enter a public-facing display name and select Create.
2. Supply the video through the new upload area.
3. Wait for upload and conversion to finish. The completed trailer card exposes
   its thumbnail, category, visibility, language and other settings.
4. Set the thumbnail through its image drop area, labeled 1920x1080.
5. Choose the requested trailer category and review the card's other settings.
6. Use Save on that trailer card and wait for its loading state to finish.
7. For automated acceptance, reload and verify the saved settings and assets.

The demonstration includes creation, upload/conversion, a thumbnail change,
category selection and a card Save. System file dialogs are outside tab capture.
The user reported completing Save; independent reload verification was not
performed during this observation.

The adapter is implemented in src/trailers.rs with reviewed controls and native
handler sources in templates/store.toml. It creates a trailer, dispatches its
video through the registered drop handler, waits for native cloud-upload and
conversion acknowledgement, optionally uploads a thumbnail, fills explicit
settings and uses the card Save. It reloads and compares the complete ordered
list, preserves unrelated trailers and downloads the saved thumbnail.

Use trailers and trailer-plan first. trailer-upload creates a new record;
trailer-configure changes an existing record by the exact ID returned by trailers.
See [trailers](trailers.md) for requests, input limits and recovery commands. A private persistent
failure guard prevents blind retries, including after restarting the utility.
Discard only clears that guard and does not undo remote changes.

Offline browser acceptance exercises native handlers with simulated AJAX/cloud
storage, file selection, conversion, thumbnail upload and Save. Authenticated
read-only extraction has been checked. A live automated upload/Save has not been
performed; it requires specifically requested files and settings. Video
replacement, reordering and base/country edits remain unsupported.
Publication is exclusively a manual user action. Neither the assistant nor the
utility may publish; only read-only pre-publication diff inspection may be automated.

## Deleting a converted trailer

The user demonstrated the native X button on one converted trailer and accepted
the browser confirmation, "Are you sure you want to delete this trailer?".
Fresh extraction and a reload verified that the selected trailer disappeared
while the other trailer remained. Private footage and the click/dialog journal
are referenced by the private continuation note.

The reviewed ConfirmDeleteTrailer handler appends a delete_trailer hidden input
only after confirmation and submits the card through SetMovieData. There is no
separate deletion endpoint or extra Save in this observed workflow.

trailer-delete implements this path with exact trailer ID and expected display
name, private list/image backups, a persistent failure guard, native response
acknowledgement and full-list comparison after reload. It rejects base-linked
or unconverted targets. The offline fixture covers acceptance, cancellation,
unexpected confirmation text and preservation of other records. No automated
live deletion was performed for testing. Discard cannot undo a deletion.
