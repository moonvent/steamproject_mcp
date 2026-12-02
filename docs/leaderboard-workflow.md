# Leaderboard creation

## Overview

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
reset, score editing or publication support. The procedure and acceptance
limits follow below.

The demonstrated path is the app landing page, Edit Steamworks Settings,
Leaderboards, the Add a leaderboard form, then Create. Create sends the native
form immediately through SubmitCreateLeaderboard and POST /apps/editleaderboard/{app}.
Steam warns that these changes are committed immediately. There is no separate Save step. The native acknowledgement increments a created
counter; a fresh page load is required to see the new record in the list.

Commands: `leaderboards`, `leaderboard-plan`, `leaderboard-create`, and
`leaderboards-discard`. Plan checks the complete explicit definition against the
fresh list without filling or submitting. Create rechecks, backs up the full list
and request privately, fills the native form, verifies readback, clicks only
Create, waits for acknowledgement, reloads, and verifies that exactly one matching
record appeared and all previous definitions are unchanged. It does not read or
modify player scores, implement game integration, or establish publication status.

All settings are required. `newName` is an ASCII API name containing letters,
digits or underscores; `display_name` may be empty. `sortmethod` is `"1"` for
Ascending or `"2"` for Descending. `displaytype` is `"1"` for Numeric, `"2"` for
Seconds or `"3"` for Milliseconds. `onlytrustedwrites`, `onlyfriendsreads` and
`onlyusersinsameparty` are `"0"` or `"1"`, matching the native -, Trusted,
Friends and MMS options. The two limits are signed 32-bit integers. Native tooltips specify that positive
values limit the requested range, zero is the default, and negative values disable
that read scope; WebAPI can still read all scores. Do not infer
restriction choices or scoring semantics from a gameplay description alone.

No pending local store/schema edits may exist. An uncertain submission creates a
persistent private leaderboard-operation.json guard. Inspect the current list and
leaderboard-backups before clearing it with leaderboards-discard. Discard only
clears local uncertainty; it cannot undo creation. Never retry blindly. Editing,
renaming, deletion, reset, bulk operations and publication are not implemented.

The offline fixture executes the reviewed native creation handler with simulated
transport, checks acknowledgement and complete-list comparison, and rejects wrong
AppID, destination, input type, options, ambiguous fields and changed handlers.
A manual creation and fresh authenticated extraction were verified. Automated
live creation remains untested and requires specifically authorized content.
