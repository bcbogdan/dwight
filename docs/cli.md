# Command line

[Dwight docs](README.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Planned

Use `dwight` from a terminal or script to calculate, search, launch an app or open the palette. This doc covers what each request runs, IDs, arguments, output and planned commands. The [control protocol](protocol.md) owns the socket and its rules.

The CLI is outside the [current objective](roadmap.md#current-objective).

## What each request runs

| Request | Execution |
|---|---|
| `dwight calc "32% of 540"` | Call the [shared evaluator](plugin-calculator.md#arithmetic) directly, even when the desktop is running. Works over SSH without a graphical login, socket, history or plugin process. |
| `search`, `explain`, app launch through `run`, cached currency conversions and other stateful commands | Call the resident app over the [control socket](protocol.md#connection-and-initialization). An absent resident returns `service_unavailable`; missing cached rates return `rates_unavailable`. Never bypass the resident to run a search tool. |
| `dwight ui open` | Explicitly launch or signal the single desktop instance through native activation. Without an eligible graphical session return `ui_unavailable`. |
| `dwight ui open --plugin …` | Launch without arguments if Dwight is stopped, then wait for the control socket and [request the destination](protocol.md#opening-a-destination). Return `busy` if the user is already typing in the palette. |

Only `dwight ui open` may start the desktop app. It returns activation status and gives the caller no control of a palette session.

Hiding the palette keeps Dwight running, so the CLI still works. Quitting the [resident app](architecture.md#startup-and-recovery) stops its control socket, workers and pending queries.

**Search:** `dwight search` covers only the permitted local catalog. It can use [personalized ranking](search.md#learning-from-selections); CLI requests never train it. Palette shortcuts such as `fs ` are literal text here. Use `dwight files abc` for file matches or `dwight calc "2+2"` for a calculation. JSON output includes [catalog readiness](protocol.md#catalog-readiness), so a script can tell a miss from unfinished indexing. Plain output reports unfinished indexing on stderr.

**Version mismatch:** If the running app uses a different [protocol version](protocol.md#connection-rules), report `incompatible_version` and suggest restarting Dwight.

**Access:** [Peer checks](protocol.md#local-peer-identity) apply to every connection. Data behind Dwight's OS consent, including cached data, also needs current permissions and [headless consent](configuration.md#headless-consent) for `cli` and the data class. [Desktop-only commands](protocol.md#desktop-only-commands) and their data never appear in discovery, search, execution or targeted opens.

## Command and action IDs

The canonical command ID is `plugin_id:command` (e.g. `@builtin/app-launcher:open`); an action adds `:action_id`. Only the CLI expands `app-launcher:open` to `@builtin/app-launcher:open`. Custom commands require the full plugin ID. Colons are reserved separators. RPC, policy, logs and stored references always use canonical IDs.

| Part | Form |
|---|---|
| Name | One or more words of `a-z` and `0-9` joined by single hyphens, starting with a letter, at most 64 bytes. Used for commands, actions and each name in a plugin ID. |
| Plugin ID | `@builtin/name`, `@core/name`, or two or more names joined by dots, such as `com.user.git-branches`. At most 128 bytes. |

Reject anything else instead of trimming or changing case, so each ID has one spelling and cannot lead outside its [data folder](configuration.md#settings-and-local-data). A bare `git-branches` is not a plugin ID because it would read as built-in shorthand. Other `@` scopes are invalid. The grammar can be relaxed later, but narrowing it would orphan saved grants and history.

## Arguments, output and confirmation

`dwight run` maps supported IDs to fixed [control methods](protocol.md#methods). Each method validates its arguments and result. `--args-json` supplies the full input object instead of positional arguments. [Registering a command](plugins.md#commands-views-and-host-operations) alone does not make it callable from the CLI.

For example, `dwight run app-launcher:open "Terminal"` calls [`launch`](plugin-app-launcher.md#terminal-and-mcp) with `{"name":"Terminal"}`. Supply exactly one nonempty `name` or `app_id`. The resident resolves one permitted installation and rechecks its version on disk before launch. A missing or ambiguous match fails without opening anything. During the first app scan return `not_ready`, which is safe to retry because nothing launched.

`--json` writes only validated result data to stdout. For example, `dwight calc "32% of 540" --json` prints `{"value":172.8}`. On error, leave stdout empty, write diagnostics to stderr and exit nonzero.

**Confirmation:** No current CLI method needs it. An operation that does fails with [`confirmation_required`](core.md#action-validation-and-errors), even on an interactive terminal, and opens no desktop prompt. Design terminal approval with the first method that needs it. Never auto-approve or offer a blanket `--yes`.

**Mutations:** The resident rechecks permissions and the exact target at [commit](core.md#commit-at-most-once). Report expiry before execution as `timeout` and uncertain execution as `outcome_unknown`. Never replay a mutation.

## Explain a search result

Run `dwight explain ter` to see why Terminal ranks above another local match. `--json` returns [per-result score contributions](search.md#explaining-a-ranking) and the catalog generation. This read-only diagnostic covers the app and command catalog visible to the CLI. It never fires an action or queries a plugin.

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

The initial control API supports `plugins.list`. Reserve `dwight plugins disable @builtin/app-launcher` and `dwight plugins reload com.user.git-branches` for a later CLI-only extension. Disable must revoke active work and remove affected rows. Reload must repeat the [native trust checks](plugins.md#host-requirements) before starting a replacement. Neither operation may grant approval.

## Glossary

**Invocation**:
A direct request with arguments, such as a terminal calculation that returns a value without opening the palette.

Also used here:

- [Caller scope and desktop-only command](protocol.md#glossary): this client's caller context is `cli`.
- [Resident app](architecture.md#glossary): needed by everything except pure calculations.
- [Headless consent](configuration.md#glossary): approved separately for `cli`.
- [Action, commit, confirmation and unknown outcome](core.md#glossary).
- [Local search catalog, ranking history and frecency](search.md#glossary).

## Performance

These targets are proposals and have not been measured. Follow the shared [benchmark protocol](performance.md#benchmark-protocol).

| Workload | Measurement | Proposed P95 |
|---|---|---|
| `dwight calc "32% of 540"` | With the desktop app stopped, fresh CLI process launch through local evaluation, output and process exit | < 20 ms |
| `dwight search term --json` | Against a warm app, process launch through connection, peer checks, policy, ranking, output and exit | No target yet. Record a baseline. |

Report `dwight calc` and resident-backed requests separately. The control round trip alone meets the [protocol target](protocol.md#performance).

## Testing

| Action | Expected result |
|---|---|
| Stop Dwight and request MCP calculation, CLI arithmetic and CLI currency conversion | Only CLI arithmetic succeeds. The other requests return `service_unavailable`. With Dwight running but no cached rates, conversion returns `rates_unavailable`. |
| Run the CLI without a display, session bus or running app | Pure calculation succeeds. File search returns `service_unavailable`; `dwight ui open` returns `ui_unavailable`. No implicit launch. |
| Hide the palette, search and launch via CLI, quit Dwight and repeat | The hidden app serves the warm catalog and submits exactly one authorized launch. After quit both requests fail with `service_unavailable`. Only one owner writes history after relaunch. |
| Call a confirmation-required operation from a terminal or pipeline | Return `confirmation_required` without dispatch. No CLI confirmation flow until a method needs one. |
| Run `dwight calc "32% of 540" --json` | Stdout contains only `{"value":172.8}`. |
| Run a failing request with `--json` | Stdout is empty, diagnostics go to stderr and the exit status is nonzero. |
| Run `dwight run app-launcher:open "Terminal"`, then the same request with the canonical ID and `--args-json` | Both call `launch` with the same input. Logs and policy see the canonical ID. |
| Run a custom command without its full plugin ID | The CLI does not expand it to a built-in or guess an owner. Nothing runs. |
| Run a registered command that has no control method | It fails. Registration alone does not make it callable. |
| Launch a missing app, then a name shared by two permitted installations | `app_not_found`, then `ambiguous_app`. Nothing opens. |
| Launch during the first app scan, then retry after it finishes | `not_ready` first, with nothing launched. The retry launches once. |
| Run `dwight search "fs readme"` | Search the catalog for that literal text. File Search is not called. |
| Search during the first app scan, with and without `--json` | JSON reports `catalog: indexing`. Plain output reports unfinished indexing on stderr. |
| Run `dwight explain ter --json` with fixed catalog, history and clock | Contributions reproduce the displayed order. No plugin query, action or history update. |
| Launch an app through the CLI several times | Ranking history does not change. |
| Connect an updated CLI to an older running app | Report `incompatible_version` and suggest restarting Dwight. |
| Run `dwight ui open --plugin @builtin/file-search` while the user is typing | Return `busy`. The palette keeps its text and view. |
| Run `dwight ui open --plugin @builtin/clipboard-history` | Reject the desktop-only destination without showing it. |

Cover the CLI rows of [qualification by capability](roadmap.md#qualification-by-capability), including pure arithmetic over SSH. Shared connection and identity cases are in the [protocol tests](protocol.md#testing).
