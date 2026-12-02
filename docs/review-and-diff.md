# Pending diff and build review

Read-only technical diff before manual publication, and the game build review queue.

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
