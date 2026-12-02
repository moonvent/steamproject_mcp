# Curator Connect

The JSON Lines and MCP interfaces expose `curators`, `curator-search`,
`curator-send-plan`, `curator-send` and `curators-discard`. Call the relevant command directly; a full store
audit is not required. Each command verifies its own target page. Finish pending store edits or schema plans before Curator Connect.
The browser and private app selection are shared with the existing adapters.

Curator Connect sends playable review-copy offers directly through Steam.
It does not generate Steam keys. Sending is immediate, including before release;
it is not a store draft Save. No extra `save` or publication step is involved.
Only send to specifically authorized recipients with concrete copy counts and
message text. A request to implement or test this adapter does not authorize live
sends. The adapter does not enable Curator Connect or create its reviewer package.
See [Valve's documentation](https://partner.steamgames.com/doc/marketing/curators?l=english)
for prerequisites, permissions and the consequences of sending offers.

## History

```json
{"command":"curators"}
```

Reads the active app's management page using reviewed identity, counter and row
recipes. The response contains `offers_sent`, `offers_available` and `offers`.
Each offer includes exact `curator_id`, `name`, `url`, `copies_offered`,
`copies_remaining`, `date_offered_text` and `status_text`.
`copies_accepted` is computed as offered minus remaining and marked with
`copies_accepted_derived: true`. It does not identify individual reviewers.

An empty native status is `null`, not an assertion that an offer is pending or
accepted. Dates remain native text; a missing year is not invented. The management
page does not expose saved messages or recipient player identities. Coverage is
the rendered native offer table, not a separate historical ledger or public review
feed. Unexpected tables, row counts or counters produce errors instead of a
partial list. Private raw discovery snapshots are not included in the repository.

## Search

```json
{"command":"curator-search"}
{"command":"curator-search","include_options":true}
{"command":"curator-search","query":{"term":"Example Reviewer","language":"all","tags":[],"os":[],"vr_only":false,"page":1}}
```

Omitting `query` reads the current search page or opens it with the app's native
defaults. A query supplies every filter explicitly. `tags` accepts up to three
exact names from `tag_catalog`; `os` accepts `windows`, `mac`, `linux` in any order.
Set `include_options: true` to request the full tag catalog and language choices
only when needed. They are omitted by default to keep repeated results compact.
Use an exact language code returned in `languages`, including `all` for no language
restriction. `page` starts at 1. The native search term limit is 64 UTF-16 units.

Results include `filters`, `pagination` and `curators` with exact IDs/names, profile
URLs, descriptions, tags, follower text, review/update text and native review
language text. Native numeric-looking review language values remain raw data;
they are not guessed to be language codes. When requested, `languages` describes
filter options instead. Social/follower text is preserved rather than parsed
into unsupported platform metrics. A response covers one native page, up to 30
records, with an explicit total and page range.

The adapter uses reviewed native GET handlers, waits for queued searches, checks
HTTP completion against the requested parameters and verifies filter/page readback.
The exact native no-results marker establishes an empty result. Loading, failed
GETs, stale results and unknown markup are errors. Searches change browser filter
state only; they do not add recipients or send offers. A typed message blocks
searches and navigation. A nonempty recipient list blocks navigation; a search with
a list present is allowed only when the complete list and message read back
unchanged afterwards. Native paging pads small numbers with spaces
("Showing 1 -  1 of   1").
Curators that already have the game are still counted in the native range, but
their cards are omitted behind the exact note "Curators that already have this
game have been excluded from your search results." Fewer cards than the range is
accepted only with that note and is reported as `pagination.hidden_existing_offers`.
Before a search only the list and message are read, so a results page that fails
the card recipe can still be searched away from; its error names the unexpected
curator link. The failed page is never used as a result.

## Add to List

```json
{"command":"curator-add","curator_id":"101","expected_name":"Example Reviewer"}
{"command":"curator-add","curator_id":"101","expected_name":"Example Reviewer","copies":2,"search":{"term":"Example","language":"all","tags":[],"os":[],"vr_only":false,"page":1}}
```

Clicks the native **Add to List** control for one exact curator and verifies the
resulting unsaved list: previous rows unchanged plus exactly the new row with its
ID, name, profile URL and copies (native default 1, optional 1..5). When the
curator is not on the current results page, it searches the exact name with no
restrictions, or the supplied complete `search`. Offer history is read in a
separate tab so the search page and its list stay intact; curators with existing
offers, already listed curators and an exhausted quota are rejected.

Nothing is sent and no remote state changes. The list stays on the page.

```json
{"command":"curator-copies","curator_id":"101","expected_name":"Example Reviewer","copies":2}
{"command":"curator-remove","curator_id":"101","expected_name":"Example Reviewer"}
```

`curator-copies` changes one listed row's native quantity select (1..5);
`curator-remove` calls the row's own native delete handler after checking that
its icon is bound to that row. Both require the search page with the list already
open (they never navigate, which would lose the list), verify that only that row
changed and that the message is unchanged, and send nothing.

```json
{"command":"curator-message","message":"Please consider Example Game for review. Thank you for your time."}
```

`curator-message` types the message (1..1800 UTF-16 units, ASCII hyphens) into
the empty native field of a list built with `curator-add` and verifies that the
list is unchanged and the message reads back exactly. Existing text is never
overwritten. It does not press Send. `curator-send` expects an empty form and cannot
continue a list built this way; sending such a list is a separate manual action.
Live acceptance: one authorized row was added and a following filtered search kept
it unchanged. No Send was performed.

## Published contacts

```json
{"command":"curator-contacts","curator_ids":["101","202"]}
```

Reads each curator's public store About page and the linked Steam Community group
page without Chrome or the partner session. Returns the curator name, email
addresses with where each was found (`description`, `links`, `group`), external
links with Steam's link filter unwrapped, and the group URL. Only addresses the
curator wrote on these two pages are reported; external websites and social
profiles are not crawled and obfuscated forms are not guessed. Unknown markup
fails that curator instead of returning a partial guess. Raw pages and the result
stay under private `apps/<app-id>/curator-contacts/<timestamp>/`. Nothing is
contacted; any mail is sent by the user.

## Configurable selection profiles

Use `curator-profile` / `curator-profile-save` / `curator-profile-edit` to conduct
a private questionnaire or change one criterion. `curator-screen` applies the
active profile to bounded native search pages; `curator-evaluate` works offline.
See [selection profiles](curator-profiles.md) for thresholds, priority, genres,
languages, evidence and missing-data handling. Profiles do not authorize sends.

## Plan and send

```json
{"command":"curator-send-plan","definition":{"recipients":[{"curator_id":"101","expected_name":"Example Reviewer","copies":1}],"message":"Please consider Example Game for review. Thank you for your time."}}
```

The ID above is synthetic. Use the exact native ID/name from a fresh search.
`copies` is explicit, from 1 to 5. A definition has 1 to 100 distinct recipients
and a nonempty message of up to 1800 UTF-16 units. New messages use ASCII hyphens.
Native names and other raw source text are preserved unchanged.

Each recipient is resolved against a fresh native search. By default it searches
that recipient's exact name with language `all`, no tags/OS restrictions, no VR
restriction and page 1. For a name longer than 64 UTF-16 units, an ambiguous search
page, or a recipient discovered with specific filters, supply its complete
optional `search` query:

```json
{"curator_id":"101","expected_name":"Example Reviewer","copies":1,"search":{"term":"Example","language":"english","tags":["Action"],"os":[],"vr_only":false,"page":1}}
```

Plan reads history, verifies the remaining offer quota, rejects recipients that
already have offers and checks every exact ID/name. Recipients can come from
different searches/pages. The preview includes current history, resolved profile
URLs, the exact definition and `sent: false`. It does not fill or submit the form.
Review this preview against the authorized request. To send, use the identical
`definition` with `command: "curator-send"` or the `curator-send` MCP tool.

Send repeats the plan and fresh history checks. Private backups under
`apps/<app-id>/curator-backups/<timestamp>/` precede form changes. The native
`AddCurator` handler builds each row; the adapter sets each native quantity,
fills the message and verifies the complete recipient list, message, session
binding, form destination and submit control. A submit-time guard rejects changed
content or destination. The form's native Send control submits immediately.

A successful result requires an authenticated HTTP success response on the
reviewed send/management route, followed by a fresh management read. Exactly the
requested new offers and quantities must appear and counters must agree.
Previous offers must remain present with unchanged identity, quantity and dates.
Remaining-copy counts may decrease and status may change while curators accept
existing offers; increases or unrelated structural changes fail verification.

The management page cannot independently read back saved message text. Results
explicitly distinguish exact pre-submit message readback from persisted recipient
and quantity verification. They do not prove email delivery, that a curator
accepted the game, or that a review will be written.

## Uncertain outcomes

A persistent `apps/<app-id>/curator-operation.json` guard starts before filling
and records when submission is attempted. Failure blocks further sends, including
after a utility restart. A lost response may still mean some or all offers were
created. Inspect `curators` and the private before/request/filled/response/after
backups before any recovery. The adapter's own matching unsent form may be backed
up and abandoned for this read; unrelated manual changes remain protected.

`curators-discard` performs a fresh history read and clears the local guard only.
It cannot revoke a license, expire an offer or undo a send. Never resend an
uncertain batch blindly. Updating quantities, expiring/resending offers, enabling
the service, package editing and publication are outside this adapter.

## Acceptance

Manual navigation through management, search and expanded filters was recorded
privately. Fresh authenticated history and filtered search reads passed through the actual
MCP subprocess, starting directly on Curator Connect without a full store audit.
The native empty-search marker was checked, original filters were restored and
complete before/after offer history matched.
No live Add to List, Send, offer expiry or quantity update was performed as a test.
The synthetic headless fixture exercises the reviewed native search and row
creation handlers, quantity/message readback, submission guards, simulated form
submission and offer comparison. It rejects failed searches, schema drift,
wrong AppIDs and changed destinations without contacting Steam.

The response/navigation and persisted-history sequence for an automated live send
still requires acceptance with specifically authorized recipients and message.
Do not claim live send acceptance from successful discovery, plan previews or the
offline fixture. Unexpected live response shapes leave the uncertainty guard in
place and require read-only inspection before a recipe correction or retry.
