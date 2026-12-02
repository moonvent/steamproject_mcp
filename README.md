# steamproject_mcp

MCP server and CLI that let an AI agent work on your Steamworks app through your
own signed-in browser session: store page drafts, stats and achievements,
localization, trailers, artwork, leaderboards, events and Curator Connect outreach.

- **Your session, no secrets.** You sign in to Steamworks yourself in a dedicated
  Chrome profile. The program needs no Steam password or partner API key.
- **Drafts, never publication.** Saves write Steamworks drafts and are verified
  after reload. No tool publishes anything; publication stays a manual action.
- **Checked every step.** Each operation validates the page, AppID, language and
  the exact native controls against reviewed templates, keeps private backups and
  stops on unexpected markup instead of guessing.
- **Private by default.** App configuration, backups, screenshots and reports
  live outside the repository.

Built in Rust with the official MCP SDK (`rmcp`) and WebDriver (`thirtyfour`).
An independent tool, not an official Valve product.

## MCP tools

The `mcp` subcommand exposes 39 tools over stdio. Calls run one at a time in one
browser session.

| Area | Tools | What they do |
|---|---|---|
| Store page | `audit`, `fields`, `get`, `set`, `save`, `discard`, `read`, `pull`, `plan`, `fill`, `store-open` | Inspect store-editor tabs, read and fill fields and descriptions, save a verified draft. |
| Stats and achievements | `stats`, `achievements`, `stat-plan`, `achievement-plan`, `schema-save`, `schema-discard` | Read the schemas, preview one definition, save it as a draft. |
| Description media | `description-media`, `description-media-plan`, `description-media-upload`, `description-media-discard` | Add localized MP4/WebM versions to a description media group through the native uploader, verified after reload. See [description media](docs/description-media.md). |
| Pre-publication check | `pending-diff` | Read-only technical diff before your manual publication. |
| Curator Connect | `curators`, `curator-search`, `curator-add`, `curator-copies`, `curator-remove`, `curator-message`, `curator-send-plan`, `curator-send`, `curators-discard` | Offer history, native search, building the send list and message, previewed sends. |
| Curator selection | `curator-profile`, `curator-profile-save`, `curator-profile-edit`, `curator-screen`, `curator-evaluate`, `curator-reviews`, `curator-classify`, `curator-contacts` | Private selection profiles, ranked screening with reasons, public review lists, verdicts and published contact emails. |

Curator selection tools, apart from `curator-screen`, work without Chrome.
Trailers, artwork, client icons, localization import, leaderboards, events, Tag
Wizard reads and build review are available through the JSON Lines interface.
Full arguments and results: [MCP workflow](docs/mcp-workflow.md).

## Requirements

Linux x86_64, Git, Rust (stable), Chrome or Chromium, Bash, curl, unzip and
Python 3, plus a Steamworks account with access to your app. Other platforms can
build the binary with a manually installed matching ChromeDriver; the supplied
installer and launcher target Linux.

## Install

```bash
git clone https://github.com/moonvent/steamproject_mcp.git
cd steamproject_mcp
./tools/install_driver.sh   # ChromeDriver matching your Chrome
cargo build
```

## Connect an MCP client

Point the client at `run.sh` with an absolute path and your numeric AppID:

```json
{
  "mcpServers": {
    "steamproject": {
      "command": "/ABSOLUTE/PATH/TO/steamproject_mcp/run.sh",
      "args": ["mcp", "--app", "YOUR_APP_ID", "--video"]
    }
  }
}
```

For Claude Code:

```bash
claude mcp add steamproject -- /ABSOLUTE/PATH/TO/steamproject_mcp/run.sh mcp --app YOUR_APP_ID
```

Keep the real AppID in your private client configuration. Omit `--app` to use the
last selected app. `--video` adds optional native Chrome screen recordings.

On the first browser tool call a Chrome window opens. Sign in to Steamworks there
(including Steam Guard) and repeat the call; the session is kept in a private
profile for later runs. Do not run two utilities against the same profile.
Each tool opens and checks its own target page, so no startup audit is needed.

## Other interfaces

```bash
./run.sh --app YOUR_APP_ID --json   # one JSON request per stdin line, for agents
./run.sh --app YOUR_APP_ID          # interactive terminal
./run.sh curator-profile wizard     # curator selection questionnaire, no Chrome
./run.sh paths                      # private storage locations
```

JSON Lines example:

```json
{"command":"fields","tab":"basic"}
{"command":"set","tab":"basic","field":"name:app[name]","value":"Your Game"}
{"command":"save"}
```

## Safety model

- **No publication.** Store pages, stats, artwork and events are only saved as
  drafts; publishing stays in your hands in Steamworks.
- **Immediate actions are explicit.** Curator Connect sends, uploads, deletions
  and build review submission act immediately. They need concrete authorized
  input, keep private backups and verify the result.
- **No blind retries.** An uncertain write leaves a persistent guard that blocks
  retries until you inspect the current state; the matching `*-discard` command
  clears only that local guard and cannot undo anything.
- **Visible work.** Screenshots and a step journal record authenticated
  operations (never login or Steam Guard pages) under private storage.

## Private storage

Linux default: `${XDG_DATA_HOME:-~/.local/share}/steamproject-update`; override it
with `STEAMPROJECT_HOME`.

```text
apps/<app-id>/     # app configuration, backups, profiles, reports
browser-profile/   # signed-in browser session
runtime/           # recordings, audits, driver logs
tools/             # downloaded ChromeDriver
active-app         # last selected app
```

Directories are owner-only. Never commit or share their contents. Details:
[private storage](docs/store-editing.md#private-storage-details).

## Documentation

- [MCP workflow](docs/mcp-workflow.md) - tools, arguments, results, errors
- [Store editing, recordings and audits](docs/store-editing.md)
- [Stats and achievements](docs/stats-achievements.md)
- [Localization](docs/localization.md)
- [Trailers](docs/trailers.md) and [demonstrated procedure](docs/trailer-workflow.md)
- [Artwork and client icons](docs/artwork.md)
- [Pending diff and build review](docs/review-and-diff.md)
- [Leaderboards](docs/leaderboard-workflow.md)
- [Events](docs/event-workflow.md)
- [Curator Connect](docs/curator-workflow.md) and [selection profiles](docs/curator-profiles.md)
- [AGENTS.md](AGENTS.md) - rules for coding agents working on this repository

## Development

```bash
cargo test
cargo clippy -- -D warnings
./run.sh --headless                      # offline browser fixtures
python3 tools/test_mcp_stdio.py          # MCP subprocess checks
python3 tools/test_curator_profiles_cli.py
cargo package --list --allow-dirty
```

Offline checks use synthetic data and need no Steam account. The Cargo package
uses an explicit allowlist (source, docs, templates, examples, tools) and excludes
profiles, reports, driver binaries and build output.
Environment: `STEAMPROJECT_HOME`, `CHROMEDRIVER`, `CHROME_BINARY` (installer),
`STEAMPROJECT_TEMPLATES` (custom reviewed recipe file).

MIT licensed.
