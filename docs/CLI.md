# Command line

[Dwight docs](README.md) · [Glossary](domain.md) · Planned

Use `dwight` from a terminal or script. Hiding the palette keeps Dwight running. Quitting the [resident app](ARCHITECTURE.md#startup-and-recovery) stops its control socket, workers and pending queries.

**Scope:** The CLI is outside the [current objective](ROADMAP.md#current-objective). Pure `dwight calc` and argument-free `dwight ui open` use the shared evaluator and native activation respectively. Targeted `ui open`, `search`, `explain`, app launch via `run` and cached rates require the control socket.

| Request | Execution |
|---|---|
| `dwight calc "32% of 540"` | Call the [shared evaluator](plugins/CALCULATOR.md#arithmetic) directly, even when the desktop is running. Works over SSH without a graphical login, socket, history or plugin process. |
| Search, app launch, cached currency conversions and other stateful commands | Call the resident app over the [control socket](PROTOCOL.md#connection-and-initialization). An absent resident returns `service_unavailable`; missing cached rates return `rates_unavailable`. Never bypass the resident to run a search tool. |
| `dwight ui open` | Explicitly launch or signal the single desktop instance. Without an eligible graphical session return `ui_unavailable`. |
| `dwight ui open --plugin …` | Launch without arguments if Dwight is stopped, then wait for the control socket and [request the destination](PROTOCOL.md#opening-a-destination). Return `busy` if the user is already typing in the palette. |

Only `dwight ui open` may start the desktop app. It returns activation status and gives the caller no control of a palette session. Exclude [desktop-only commands](DESKTOP.md) and their data from discovery, search, execution and targeted opens.

On macOS, resolve the [control socket](PROTOCOL.md#connection-and-initialization) via `confstr(_CS_DARWIN_USER_TEMP_DIR)` rather than `$TMPDIR` alone so SSH sessions match LaunchServices' `/var/folders/...` directory instead of splitting onto `/tmp`; enforce macOS's 104-byte `sockaddr_un.sun_path` limit, falling back to `/tmp/dwight-$UID/control.sock` (or `/tmp/dwight-dev-$UID/control.sock` for development builds) with `0700` and `O_NOFOLLOW` if the `confstr` path would exceed `sun_path`. If the CLI and the running app use different protocol versions, return `incompatible_version` and suggest restarting Dwight.

Use the strongest qualified [mutual peer checks](PROTOCOL.md#local-peer-identity) without downgrade. Access relying on Dwight's OS consent, including cached data, requires verified peers, current permissions and [headless consent](CONFIGURATION.md#headless-consent) for `cli` and the data class.

`dwight search` searches only the permitted local catalog. It can use [personalized ranking](SEARCH.md#learning-from-selections); CLI requests never train it. Palette shortcuts such as `fs ` are literal text here. Use `dwight files abc` for file matches or `dwight calc "2+2"` for a calculation. JSON output includes [catalog readiness](PROTOCOL.md#catalog-readiness), so a script can tell a miss from unfinished indexing. Plain output reports unfinished indexing on stderr.

## Command and action IDs

The canonical command ID is `plugin_id:command` (e.g. `@builtin/app-launcher:open`); an action adds `:action_id`. Only the CLI expands `app-launcher:open` to `@builtin/app-launcher:open`. Custom commands require the full plugin ID. Colons are reserved separators. RPC, policy, logs and stored references always use canonical IDs.

## Arguments, output and confirmation

`dwight run` maps supported IDs to fixed [control methods](PROTOCOL.md#connection-and-initialization). Each method validates its arguments and result. `--args-json` supplies the full input object instead of positional arguments. [Registering a command](PLUGINS.md#commands-views-and-host-operations) alone does not make it callable from the CLI.

For example, `dwight run app-launcher:open "Terminal"` calls [`launch`](plugins/APP-LAUNCHER.md#terminal-and-mcp) with `{"name":"Terminal"}`. Supply exactly one nonempty `name` or `app_id`. The resident resolves one permitted installation and rechecks its version on disk before launch. A missing or ambiguous match fails without opening anything. During the first app scan return `not_ready`, which is safe to retry because nothing launched.

`--json` writes only validated result data to stdout. For example, `dwight calc "32% of 540" --json` prints `{"value":172.8}`. On error, leave stdout empty, write diagnostics to stderr and exit nonzero.

**Confirmation:** No current CLI method needs it. An operation that does fails with [`confirmation_required`](PROTOCOL.md#action-validation-and-errors), even on an interactive terminal, and opens no desktop prompt. Design terminal approval with the first method that needs it. Never auto-approve or offer a blanket `--yes`.

Recheck permissions and the exact target at [commit](CORE-DATA-MODEL.md#commit-at-most-once). Report expiry before execution as `timeout` and uncertain execution as `outcome_unknown`. Never replay a mutation.

## Explain a search result

Run `dwight explain ter` to see why Terminal ranks above another local match. `--json` returns [per-result score contributions](SEARCH.md#explaining-a-ranking) and the catalog generation. This read-only diagnostic covers the app and command catalog visible to the CLI. It never fires an action or queries a plugin.

## Planned commands

```bash
# Instant natural-language calculation
dwight calc "32% of 540"                         # -> 172.8
dwight calc "5pm ldn in sf" --json

# Catalog and file search
dwight search "visual studio" --json
dwight files "LayoutEngine" --dir ~/projects --content --limit 20

# Launch an app
dwight run @builtin/app-launcher:open --args-json '{"name":"Terminal"}'

# Later: each needs its own control method first
dwight run @builtin/system-commands:audio-output --args-json '{"device":"AirPods Pro"}'
dwight run calendar:next --json

# List plugins visible to the CLI
dwight plugins list

# The directory argument selects browsing. The layout only sets presentation.
dwight ui open --plugin @builtin/file-search --layout miller --arg ~/projects
```

The initial control API supports `plugins.list`. Reserve `dwight plugins disable @builtin/app-launcher` and `dwight plugins reload com.user.git-branches` for a later CLI-only extension. Disable must revoke active work and remove affected rows. Reload must repeat the [native trust checks](PLUGINS.md#host-requirements) before starting a replacement. Neither operation may grant approval.
