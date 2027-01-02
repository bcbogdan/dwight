# Command line

[Dwight docs](README.md) · [Glossary](domain.md) · Planned

Use `dwight` from a terminal or script. Hiding the palette keeps Dwight running. Quitting the [resident app](ARCHITECTURE.md#startup-and-recovery) stops its control socket, workers and live index.

**Delivery:** Phase 1a ships pure `dwight calc` and argument-free `dwight ui open` using native activation. Phase 1b adds the control socket, `search`, `explain`, app launch via `run` and cached rates. Additional commands and targeted views arrive with their [roadmap phases](ROADMAP.md).

| Request | Execution |
|---|---|
| `dwight calc "32% of 540"` | Call the [shared evaluator](plugins/CALCULATOR.md#phase-1a-arithmetic) directly, even when the desktop is running. Works over SSH without a graphical login, socket, history or plugin process. |
| Search, app launch, cached currency conversions and other stateful commands | Call the resident app over the [control socket](PROTOCOL.md#connection-and-initialization). An absent resident returns `service_unavailable`; missing cached rates return `rates_unavailable`. Never start a second indexer or silently search an empty catalog. |
| `dwight ui open` | Explicitly launch or signal the single desktop instance. Without an eligible graphical session return `ui_unavailable`. |

Only `dwight ui open` may start the desktop app. It returns activation status and gives the caller no control of a palette session. Exclude [desktop-only commands](DESKTOP.md) and their data from discovery, search, execution and targeted opens.

Use the strongest qualified [mutual peer checks](PROTOCOL.md#local-peer-identity) without downgrade. Access relying on Dwight's OS consent, including cached data, requires verified peers, current permissions and [headless consent](CONFIGURATION.md#headless-consent) for `cli` and the data class.

`dwight search` searches only the permitted local catalog. It can use [personalized ranking](SEARCH.md#learning-from-selections); CLI requests never train it. Palette shortcuts such as `fs ` are literal text here. Use `dwight files abc` for file matches or `dwight calc "2+2"` for a calculation.

## Command and action IDs

The canonical command ID is `plugin_id:command` (e.g. `@builtin/app-launcher:open`); an action adds `:action_id`. Only the CLI expands `app-launcher:open` to `@builtin/app-launcher:open`. Custom commands require the full plugin ID. Colons are reserved separators. RPC, policy, logs and stored references always use canonical IDs.

## Arguments, output and confirmation

`dwight run` maps supported IDs to fixed [control methods](PROTOCOL.md#connection-and-initialization). Each method validates its arguments and result. `--args-json` supplies the full input object instead of positional arguments. [Registering a command](PLUGINS.md#commands-views-and-host-operations) alone does not make it callable from the CLI.

For example, `dwight run app-launcher:open "Terminal"` calls [`launch`](plugins/APP-LAUNCHER.md#terminal-and-mcp) with `{"name":"Terminal"}`. Supply exactly one nonempty `name` or `app_id`. The resident resolves one permitted installation and rechecks its version on disk before launch. A missing or ambiguous match fails without opening anything.

`--json` writes only validated result data to stdout. For example, `dwight calc "32% of 540" --json` prints `{"value":172.8}`. On error, leave stdout empty, write diagnostics to stderr and exit nonzero.

For operations requiring [confirmation](PROTOCOL.md#action-validation-and-errors), the resident checks permissions and resolves the exact target before dispatch:

1. Set `interactive_terminal: true` only on an attached interactive terminal, including over SSH. Piped or unattended calls fail with `confirmation_required`.
2. Show the operation, target and arguments from `confirmation_challenge`. Default to Cancel. Only on approval, resubmit the same method and unchanged arguments on the same connection with the single-use `confirmation_id` and a fresh RPC ID. The original deadline still applies.
3. Revalidate at [commit](CORE-DATA-MODEL.md#commit-exactly-once). Report decline as `cancelled`, expiry before execution as `timeout` and uncertain execution as `outcome_unknown`. Never auto-approve, offer a blanket `--yes` or replay a mutation.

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

# Execute permitted commands with headless support
dwight run @builtin/system-commands:audio-output --args-json '{"device":"AirPods Pro"}'
dwight run calendar:next --json
dwight run @builtin/app-launcher:open --args-json '{"name":"Terminal"}'

# List plugins visible to the CLI
dwight plugins list

# Open a permitted desktop view
dwight ui open --plugin @builtin/file-search --layout miller --arg ~/projects
```

The initial control API supports `plugins.list`. Reserve `dwight plugins disable @builtin/app-launcher` and `dwight plugins reload com.user.git-branches` for a later CLI-only extension. Disable must revoke active work and remove affected rows. Reload must repeat the [native trust checks](PLUGINS.md#host-requirements) before starting a replacement. Neither operation may grant approval.
