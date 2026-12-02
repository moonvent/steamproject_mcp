# Private curator selection profiles

Selection preferences belong to the selected app's private storage, not source
code. Each user can create several named profiles, choose thresholds and genres,
change priorities and edit one criterion without changing the others. New setup
starts with a neutral template with all criteria disabled; enable at least one
before screening. No profile operation sends a message or game offer.

## Questionnaire and individual edits

The local CLI requires neither Chrome nor ChromeDriver. It uses the private active
app unless a global `--app` or `--config` is supplied after `curator-profile`.

```bash
./run.sh curator-profile wizard
./run.sh curator-profile wizard --profile alternative
./run.sh curator-profile wizard --profile alternative --section audience
./run.sh curator-profile show
./run.sh curator-profile list
./run.sh curator-profile edit audience --changes '{"minimum_followers":200,"preferred_followers":800}'
```

With no `--profile`, the questionnaire edits the active profile, or creates
`primary` if none exists. The questionnaire asks about general settings, criterion order and each enabled
criterion. Enter retains the current value; arrays use JSON syntax and booleans
accept yes/no. `--section` asks only about that section. Invalid values or EOF
before completion leave the saved file unchanged. Saving validates the whole
profile, preserves private backups and selects that profile as active.

`save --profile PROFILE_ID FILE.json` imports a complete definition. `show` returns
the current definition and structured `questions`, suitable for an assistant to
conduct the same questionnaire in conversation. There is no game-specific profile
bundled in the repository. Profile IDs use lowercase ASCII letters, digits,
underscores or hyphens; arbitrary paths are rejected.

These MCP commands work without opening a browser. The same requests are
available inside an existing JSON Lines browser session:

```json
{"command":"curator-profile"}
{"command":"curator-profile-edit","section":"audience","changes":{"preferred_followers":800}}
{"command":"curator-profile-edit","section":"priority","changes":{"order":["audience","recency","cadence","topics","editorial","language","social"]}}
```

`curator-profile-save` takes `profile` (ID) and a full `definition` from the
questionnaire. `curator-profile-edit` optionally takes `profile`; omission selects
the active one. Section names are `general`, `priority`, `recency`, `audience`,
`cadence`, `topics`, `editorial`, `language` and `social`. Changes are a shallow
patch to that section only. Unknown fields, wrong types, repeated priority entries
and contradictory thresholds fail without overwriting the file. Local profile
operations remain available while an unrelated remote mutation guard is active.

## Criteria

| Section | Configurable settings | Evidence and behavior |
| --- | --- | --- |
| `recency` | `ideal_days`, `target_days`, `exclude_after_days` | Native last-updated activity text is a proxy, not independent proof of the exact latest-review timestamp. Relative-time rounding is retained as an interval. Clearly inactive values are excluded; uncertain cutoff boundaries require review. |
| `audience` | `minimum_followers`, `preferred_followers` | Parses an exact native Steam follower count. Below minimum is excluded; preferred count ranks higher. Unknown or abbreviated formats are not guessed. |
| `cadence` | `minimum_per_week`, `preferred_per_week`, `window_days` | Needs a complete recent review sample. Each full week must meet the minimum. A high lifetime count or one large burst does not establish regular posting. Whole weeks at the end of the sampling window are used. |
| `topics` | `preferred_tags`, `minimum_matches`, `prefer_small_indie_games` | Matches native tags case-insensitively. The profile may contain more than the native search form's three tags. Small-indie specialization needs a separate observation and is a preference. |
| `editorial` | `require_original_texts`, `exclude_key_giveaways`, `exclude_bulk_templates`, `repeated_posts_per_day`, `daily_volume`, `negative_share` | Originality and giveaway focus require supplied observations. A sample can establish a daily burst of identical normalized texts. Text differences alone do not prove quality. `daily_volume` (maximum reviews of any text on one day) and `negative_share` (minimum lifetime not-recommended percent) are rules with `mode` `off`, `penalize` or `exclude` and a `threshold`; penalize lowers the rating to weak (decision `consider`). A partial sample can prove a burst but not its absence. |
| `language` | `game_languages`, `require_overlap` | Uses confirmed in-game language codes. A known native language filter or supplied language observation establishes overlap. Raw numeric language labels are not decoded into guessed language names. |
| `social` | `preferred_platforms`, `prefer_active`, `active_within_days` | Optional bonus for a qualifying observed channel and activity date. A link alone does not prove activity; missing social data does not block recommendation. |

Every section also has `enabled`. `general` can change `name`, `unknown_policy`
(`review` or `exclude`) and `evidence_max_age_days`. Stale evidence is unavailable,
not a positive result. In-game languages must be confirmed; translated store text
does not establish them. Preferences are selection criteria, not claims about a
particular game's implemented features or a curator's actual behavior.

## Screening and explanations

```json
{"command":"curator-screen","pages":2,"limit":10}
```

This reads only the requested Curator Connect search pages and applies the active
profile locally. `profile` chooses another saved profile. Optional `query` uses
the existing complete native filters; omitting it preserves the current/native
search defaults. Profiles provide subsequent evaluation, not a hidden replacement
of native filters. `pages` defaults to 1, is capped at 50 and starts at the native
query's page. `limit` defaults to 20 and is capped at 100.

Candidates are deduplicated by exact ID. Ranking compares criteria in configured
priority order, not a weighted sum: lower-priority advantages cannot override a
better higher-priority rating. Excluded candidates always sort last. Decisions
are `recommended`, `consider`, `needs_review` or `excluded`, with a rating and
reason for every criterion. Unknown required facts never become confirmed
matches; under `unknown_policy: exclude`, they are excluded explicitly.

The response includes counts, bounded exclusion explanations and exact coverage
(`pages_read`, native total, first/last page and whether the search was exhausted).
A bounded sample is not a claim to have searched every curator. Full assessments,
input snapshots, profile and supplied evidence are preserved privately; tool
responses return only the requested shortlist and bounded exclusion details.
No social crawling, whole-store audit or offer sending is performed.

## Public review lists

`curator-screen` with `read_reviews: N` (0..30, default 0) first ranks the
native candidates, then reads the public recommendation lists of the top N
non-excluded curators that have no supplied evidence, and ranks again. The list
is the one the store's own curator page loads (`sort=recent`), read without the
partner session or Chrome, up to ten pages of fifty. Each read becomes attributed
evidence: a review sample over the profile's cadence window (complete when the
list reaches past the window start or ends) and lifetime recommendation totals.
Cadence, `daily_volume` and `negative_share` can then be evaluated. Originality,
giveaway focus and social activity still need supplied observations.

Dates are native calendar days without time zone ("30 November" means the
current year; older dates carry a year), so per-day counts can shift by one day.
Unknown markup, types or dates fail that curator's read; the error is reported in
`public_reviews.errors` instead of a guessed value. Parsed lists and raw pages are
kept privately under the screening report's `public-reviews/` directory.

```json
{"command":"curator-screen","query":{"term":"","language":"english","tags":["Action","Arcade","Indie"],"os":[],"vr_only":false,"page":1},"pages":3,"read_reviews":20}
{"command":"curator-reviews","curator_id":"101","window_days":28}
{"command":"curator-profile-edit","section":"editorial","changes":{"daily_volume":{"mode":"penalize","threshold":4}}}
```

`curator-reviews` reads one curator's list and returns compact statistics plus up
to 30 window texts; the full list stays under `apps/<app-id>/curator-reviews/`.
The ID above is synthetic; use exact IDs from `curator-search`.

## Curator classifications

Some curators do not fit the game regardless of numbers: lists and trackers
instead of reviews, unrelated niches (VR only, turn-based only, co-op only before
multiplayer ships) or unclear focus. `curator-classify` keeps a private per-app
list under `apps/<app-id>/curator-classifications.json` (with backups):

```json
{"command":"curator-classify"}
{"command":"curator-classify","set":[{"curator_id":"101","name":"Example Reviewer","verdict":"disputed","reason":"Only reviews games with cats; unclear fit","source":"Assistant reading of native description, 2026-01-01"}]}
{"command":"curator-classify","remove":["101"]}
```

`unsuitable` excludes the curator, with the reason first in exclusion details.
`disputed` keeps it visible with decision `disputed`, ranked after the other
non-excluded results, for a human decision. `suitable` records a check without
changing the ranking. Screening and offline evaluation apply the list
automatically; criterion exclusions still apply to disputed and suitable curators.
A classification is an attributed judgment (reason and source are required), not
a verified fact. Results include a shortened native description so the focus can
be judged. The ID above is synthetic.

## Review and social evidence

The current native search extractor supplies profile descriptions, tags, follower
text and activity text, but not a complete chronological review history or verified
channel activity. Editorial, weekly-cadence and unrecognized-language criteria
therefore remain `needs_review` until actual observations are supplied. Do not
turn marketing text, lifetime counts, missing fields or a channel URL into facts.

`curator-screen` and `curator-evaluate` accept an `evidence` array keyed by exact
`curator_id`. Every entry requires `observed_at` (Unix seconds) and a nonempty
`source`. Optional fields are `languages`, `review_sample`, `original_texts`,
`primarily_key_giveaways`, `bulk_template_posts`, `small_indie_focus` and `socials`.
The supplied observations are attributed, not independently verified by the tool.

A review sample has `start`, `end` (Unix seconds, end exclusive), `complete` and
`reviews`. Each review requires a distinct `id`, `published_at` and raw `text`.
The complete interval must cover the configured cadence window. Partial samples
can establish observed identical-text bursts but cannot establish a publication
rate or absence of template posts. Original raw text is saved unchanged; only
computed repetition comparisons normalize case/whitespace. Distinct texts alone
do not establish original writing. Duplicate review IDs and future/out-of-window
timestamps fail validation.

A social observation has `platform`, `url` and optional `last_activity_at`.
Evidence without any social observation (e.g. read review lists) rates social as
unknown, not weak.
Known YouTube/Twitch labels require a matching platform host. Activity is based
on the supplied timestamp within the profile's window, never the link's presence.

For offline evaluation, `curator-evaluate` takes a `snapshots` array. Each snapshot
has `observed_at`, optional complete native `query`, and `candidates` using the
unmodified fields returned by `curator-search`: `curator_id`, `name`, `url`,
`description`, `followers_text`, `reviews_and_updated_text`,
`review_language_text`, `tags`. Supplied snapshots are user-provided evidence;
they do not prove that the tool fetched them. Native screen reads build their own
snapshots from the checked browser response.

```bash
./run.sh curator-profile evaluate /PRIVATE/snapshots.json --evidence /PRIVATE/evidence.json
```

## Storage and validation

Profiles: `apps/<app-id>/curator-profiles/<profile-id>.json`.
Active selection: `apps/<app-id>/active-curator-profile`.
Raw previous settings: `apps/<app-id>/curator-profile-backups/<timestamp>/`.
Reports and inputs: `apps/<app-id>/curator-screenings/<timestamp>/`.
Everything is under `paths::root()` and respects `STEAMPROJECT_HOME`. Writes use
private permissions and atomic replacement. App-specific criteria, language lists,
observations and reports must stay outside Git. Other apps have independent
profiles. None of these settings authorizes a real curator send.

```bash
cargo test
cargo clippy -- -D warnings
cargo build
python3 tools/test_curator_profiles_cli.py
python3 tools/test_mcp_stdio.py
./run.sh --headless
cargo package --list --allow-dirty
```
