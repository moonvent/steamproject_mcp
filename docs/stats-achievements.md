# Stats and achievements

Legacy Steamworks stat and achievement editors: reads, plans, draft Saves, icons and deletion.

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
