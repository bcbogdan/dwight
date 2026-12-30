# Command line

[Dwight docs](README.md) · Planned

Use `dwight` to query the [local daemon](ARCHITECTURE.md#startup-and-recovery) from a terminal or script. A calculation should work over SSH. Opening the palette requires an active graphical session. The [five desktop-only modules](DESKTOP.md) are excluded from CLI discovery, search and invocation.

## Command and action IDs

The CLI connects to `dwightd` over the local socket using synchronous blocking I/O (`UnixStream` / named pipe, avoiding `tokio` runtime startup) to stay within the [< 20 ms P95 cold CLI budget](PERFORMANCE.md#latency-and-resource-targets). The canonical command ID is `plugin_id:command` (e.g. `@builtin/contacts:search`); an action adds `:action_id`. Only the CLI expands `contacts:search` to `@builtin/contacts:search`. Custom commands require the full plugin ID. Colons are reserved separators. RPC, policy, logs and stored references always use canonical IDs.

## Arguments, output and confirmation

`dwight run` maps arguments to [`command.invoke`](PLUGINS.md#commands-views-and-host-operations) using the command's declared parameter names. `--args-json` accepts the full input object instead. `--json` writes only the validated result data to stdout. Return nonzero on errors, with diagnostics on stderr. A destructive operation requires a fresh interactive terminal confirmation showing the target and arguments. Piped or unattended calls fail with `confirmation_required`; no blanket `--yes` override.

## Explain a search result

Run `dwight explain ter` to see why Terminal ranks above another local match. `--json` returns [per-result score contributions](SEARCH.md#explaining-a-ranking) and the catalog generation. This read-only diagnostic covers the app and command catalog visible to the CLI. It never fires an action, queries a live provider or trains the ranker.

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
dwight run @builtin/contacts:search --args-json '{"query":"Alex","field":"email"}'

# Manage built-in and custom plugins
dwight plugins list
dwight plugins disable @builtin/contacts
dwight plugins reload com.user.git-branches

# Drive the native GUI overlay remotely (e.g. from tmux, Karabiner, or window manager)
dwight ui open --plugin @builtin/file-search --layout miller --arg ~/projects
```
