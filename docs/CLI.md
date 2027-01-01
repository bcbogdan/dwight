# Command line

[Dwight docs](README.md) · [Glossary](domain.md) · Planned

Use `dwight` from a terminal or script. Hiding the palette keeps Dwight running. Quitting the [resident app](ARCHITECTURE.md#startup-and-recovery) stops its control socket, workers and live index.

**Delivery:** Phase 1a ships pure `dwight calc` and argument-free `dwight ui open` using native activation. Phase 1b adds the control socket, `search`, `explain`, app launch via `run` and cached rates. Additional commands and targeted views arrive with their [roadmap phases](ROADMAP.md).

| Request | Execution |
|---|---|
| `dwight calc "32% of 540"` | Run the shared pure evaluator in the CLI, even when the desktop is running. Works over SSH without a graphical login, socket, history or plugin process. |
| Search, app launch, cached currency conversions and other stateful commands | Call the resident app over the [control socket](PROTOCOL.md#connection-and-initialization). If it is absent, return `service_unavailable`. Never start a second indexer or silently search an empty catalog. |
| `dwight ui open` | Explicitly launch or signal the single desktop instance. Without an eligible graphical session return `ui_unavailable`. |

Other commands never start the desktop app. Reading data covered by Dwight's OS permissions requires [headless consent](CONFIGURATION.md#headless-consent). The [desktop-only modules](DESKTOP.md) are excluded from CLI discovery, search and invocation.

`dwight search` searches the permitted local catalog. Palette shortcuts such as `fs ` are literal text here. Use `dwight files abc` for file matches or `dwight calc "2+2"` for a calculation.

## Command and action IDs

The canonical command ID is `plugin_id:command` (e.g. `@builtin/app-launcher:open`); an action adds `:action_id`. Only the CLI expands `app-launcher:open` to `@builtin/app-launcher:open`. Custom commands require the full plugin ID. Colons are reserved separators. RPC, policy, logs and stored references always use canonical IDs.

## Arguments, output and confirmation

`dwight run` maps arguments to [`command.invoke`](PLUGINS.md#commands-views-and-host-operations) using the command's declared parameter names. `--args-json` accepts the full input object instead. `--json` writes only the validated result data to stdout. Return nonzero on errors, with diagnostics on stderr.

For commands requiring confirmation, [preflight](PROTOCOL.md#action-validation-and-errors) happens before the handler runs. Set `interactive_terminal: true` only for an attached interactive terminal. Show the operation, target and arguments from `confirmation_challenge`, default to Cancel and resubmit the unchanged invocation on the same connection with its single-use `confirmation_id` only on approval. Piped or unattended calls fail with `confirmation_required`. Report cancellation and expiry separately. Never auto-approve, retry a mutation or offer a blanket `--yes`.

## Explain a search result

Run `dwight explain ter` to see why Terminal ranks above another local match. `--json` returns [per-result score contributions](SEARCH.md#explaining-a-ranking) and the catalog generation. This read-only diagnostic covers the app and command catalog visible to the CLI. It never fires an action, queries a plugin or trains the ranker.

## Planned commands

```bash
# Instant natural-language calculation
dwight calc "32% of 540"                         # -> 172.8
dwight calc "5pm ldn in sf" --json

# Root search & file search from terminal
dwight search "visual studio" --json
dwight files "LayoutEngine" --dir ~/projects --content --limit 20

# Execute permitted commands with headless support
dwight run @builtin/system-commands:audio-output --args-json '{"device":"AirPods Pro"}'
dwight run calendar:next --json
dwight run @builtin/app-launcher:open --args-json '{"name":"Terminal"}'

# List plugins visible to the CLI
dwight plugins list

# Drive the native GUI overlay remotely (e.g. from tmux, Karabiner, or window manager)
dwight ui open --plugin @builtin/file-search --layout miller --arg ~/projects
```

The initial control API supports `plugins.list`. Reserve `dwight plugins disable @builtin/app-launcher` and `dwight plugins reload com.user.git-branches` for a later CLI-only extension. Disable must revoke active work and remove affected rows. Reload must repeat the [native trust checks](PLUGINS.md#host-requirements) before starting a replacement. Neither operation may grant approval.
