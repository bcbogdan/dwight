# Calculator

[Plugin specs](README.md) · Planned · `@builtin/calculator` · [Product summary](../SEARCH.md#calculator)

You’re filling in a budget and need 32% of 540. Open Dwight from the spreadsheet and type `32% of 540`. The answer `172.8` appears above the other results. Press `Enter` to copy it, or `Shift+Enter` to paste it into the spreadsheet when Dwight can verify the target.

## One expression, one answer

![Root Search, CLI and MCP share local evaluation. Only a separate desktop action copies or pastes the result.](../images/plugin-calculator.svg)

Calculation is a local read. The answer is a selectable item with an expression, value and available actions. Copying or pasting requires a separate choice. The same calculation can run over SSH without a clipboard or display.

- **`plugins/calculator`** links into `dwightd` as a Rust `Plugin`. Its pure Rust parser and evaluator serve `@builtin/calculator:calculate` (`kind = "both"`). The daemon calls the proposed [SDK v2 handlers](../PLUGINS.md#commands-views-and-host-operations) directly: `query` supplies a `View`, `execute` handles an item action and `invoke` returns structured calculation data.
- **`dwightd`** owns routing, committed revisions, layout, item generations, policy and execution. It supplies effective grants, `available_operations`, a deadline and cancellation token. Privileged work goes through `ctx.host.call`. Proposed ownership for cached rates and private calculator history is local to the daemon, with the evaluator reading only the inputs needed for a calculation.
- **`dwight-ui`** owns the draft, caret, highlight, rendering and previous window. It performs approved clipboard and paste work for its desktop. Clients use [client RPC v1](../PROTOCOL.md#connection-and-initialization). The experimental native plugin v1 stdio protocol is separate.

[Phase 1](../ROADMAP.md#phase-1-first-usable-launcher) covers local calculation, the `compact` hero, Copy and CLI. The roadmap adds `list` in Phase 2, `preview` in Phase 3 and MCP in Phase 4.

## Get an answer in Root Search

1. **Type `32% of 540`.** After `session.open`, the UI sends full committed text through `session.query` with a new revision per edit. With live calculation enabled, `dwightd` calls `query` immediately alongside local catalog matching. Empty Root Search does not calculate.
2. **Type `= 32% of 540` to ask only Calculator.** The daemon strips the `= ` trigger and routes the remainder exclusively to this provider. If it is disabled or denied, keep the query out of other providers. The [example v2 manifest](../PLUGINS.md#example-v2-manifest) proposes one grapheme minimum after routing, one result and a 10 ms deadline.
3. **Read the card.** `query` receives `scope = "root"`, the active layout and remaining budget. For a complete calculation it returns a hero containing the original expression and value. With `ranking = "answer"`, the host puts it first without fuzzy filtering and gives the built-in precedence over competing answers. A user-pinned selection stays pinned.
4. **Keep editing.** Ordinary text such as `term` yields no calculator card. An incomplete expression cannot activate an earlier value. For explicit calculation, explain an invalid expression or unavailable input so the user can correct it. On timeout, report partial results and keep other valid sources usable.

The daemon merges the snapshot into the current revision and emits ordered `view.patch` updates. A newer edit cancels the previous read. Discard late replies on both sides. A missing sequence suspends actions until `session.snapshot` restores the current state. [Streaming and cancellation](../PROTOCOL.md#session-state-and-streaming)

## What can I calculate?

| Try | What the evaluator needs to do |
|---|---|
| `(2 + 3) * 4`, `0xff to dec`, `42 in bin` | Respect precedence and parentheses; return `20`, `255` and binary `101010` respectively. Also support powers, roots, trigonometry, logs, constants and bitwise operations. |
| `32% of 540`, `120 + 18%`, `85 is what % of 200` | Distinguish a fraction of a base, a relative increase and a ratio: `172.8`, `141.6` and `42.5%`. |
| `10ft in m`, `72F to C`, `250MB in GiB` | Convert compatible dimensions, including temperature offsets and decimal versus binary data sizes. Cover length, mass, temperature, volume, area, speed and data sizes. |
| `5pm ldn in sf`, `now in tokyo`, `3 weeks from today` | Resolve zones, dates and offsets for the relevant instant. Also support days until a date and Unix epoch conversions. Pin clock and zone in tests; ambiguous names and daylight-saving transitions need explicit resolution rules. |
| `4500 JPY to USD`, `$150 in EUR` | Use cached fiat rates, with crypto optional. Show the rate timestamp in plain text and its age when offline. Missing required rates return `rates_unavailable`. |

**Rate refresh:** Only optional background refresh may use `network:rates`, scoped to the rates integration. Never wait for a network reply on an edit. Without the grant or connectivity, use the populated cache; other calculations continue offline. The provider, refresh schedule, cache lifetime and typed refresh operation remain open. No general network access is implied.

## Copy or paste the displayed answer

On keydown the UI captures the highlighted item and action. `action.execute` includes session, view, revision, stable key, item generation and action ID. The host resolves the exact displayed answer and rechecks grants and support before `execute`. If a rate or time update changes the value, increment its generation and reject stale activation. Never silently recalculate a different value for the clipboard.

1. **Copy Result (`Enter`).** `@builtin/calculator:calculate:copy` awaits `CopyText { text }` with `clipboard:write`. For the budget example the UI writes `172.8`. After acknowledgement the plugin returns an `ActionOutcome` requesting `CloseOverlay`. The daemon delivers validated `session.effects` once. Dismiss and restore prior focus unless the user has switched apps. Denial or failure keeps the answer visible.
2. **Copy Full Expression or Copy Raw Value.** Open `Mod+.` and choose the desired representation. Use the same checked `CopyText` path. Proposed distinction: Full Expression includes the entered expression and answer, while Raw Value omits display formatting for numeric answers. Exact serialization, precision and treatment of nonnumeric answers remain open.
3. **Paste into Active App (`Shift+Enter`).** Await `Paste { text }` with `os:paste`. The originating UI restores and verifies the window captured when the palette opened before sending input. If temporary clipboard use is necessary, require `clipboard:read` and `clipboard:write`, preserve supported formats and restore only if the clipboard is unchanged since Dwight wrote it.
4. **If Paste is unavailable or fails,** offer explicit Copy when permitted. A Wayland compositor may prevent target verification even when copying works. Never paste into a substitute window, copy automatically or report success before acknowledgement. A missing required bridge returns `ui_unavailable`; denied consent returns `permission_denied`. [Desktop operation availability](../ARCHITECTURE.md#operation-availability)

**Fast typing:** Only `copy` among calculator actions is eligible for [pending Enter](../PALETTE.md#fast-typing-and-activation). With a pending Root Search and no current result, wait up to 100 ms for `local_complete`. Copy once only if the hero is the eligible top item and no confirmation is required. Further edits, navigation, focus loss, expiry or revocation cancel the pending action. Never queue Paste.

If a connection drops during a write or paste, report `outcome_unknown`. Verify the destination before trying again. Reconnect with a fresh session and repeat only the current safe read. A completed write cannot close a superseding view. [Action validation and effects](../PROTOCOL.md#action-validation-and-errors)

## Review a calculation

1. **Choose Open History from the Action Panel.** The intended destination is the dedicated `list` view. The host validates the navigation request, preserves the prior query and activates a fresh view. The plugin supplies permitted history rows through a read-only `query` with `scope = "command"`.
2. **Select an entry.** Use `Ctrl+J` / `Ctrl+K` to move locally and `Mod+L` to switch to `preview` for a breakdown where supported. Preserve the selected key across the layout change. For example, a percentage breakdown can show `540 × 0.32 = 172.8`. `Mod+[` returns to the previous view. [Layout resolution](../PALETTE.md#layout-resolution)
3. **Disable collection or clear stored history.** These controls are independent of [ranking history](../CONFIGURATION.md#settings-and-local-data) and Clipboard History. Keep entries local and exclude expressions from default logs. MCP cannot read or update history.

**Open contracts:** Define the history destination, retention, recording trigger and storage access before shipping. Proposed policy: record successful desktop copies and pastes outside read-only handlers. Skip intermediate edits and headless calculations. Preserve the original value and timestamp so revisiting a conversion cannot silently substitute today’s rate.

## Terminal and MCP

- **CLI:** `dwight calc "32% of 540" --json` sends `command.invoke` with `@builtin/calculator:calculate` and `{"expression":"32% of 540"}`. Validate the input, call `invoke` without a view or item ID, validate `ActionOutcome.data` and print `{"value":172.8}`. Plain output is `172.8`. Errors go to stderr with nonzero exit. [CLI output](../CLI.md#arguments-output-and-confirmation)
- **MCP:** When the adapter is running, `dwight_calculate` is [allowed by default](../MCP.md#default-access) for local evaluation and cached rates only. Use the same invocation and schemas. Enforce the same scope through `dwight_search`. No calculator history, clipboard, paste or network refresh. Neither headless path opens a window or executes the hero’s action.
- **Schema boundary:** The SDK example accepts only a numeric `value`. Define and validate richer outputs for units, radix text, dates, time zones and rate provenance before promising those JSON responses. The example’s `clipboard:write` permission covers Copy only; Paste and optional refresh need their own declarations and grants.

## Performance

Use the [shared targets](../PERFORMANCE.md#latency-and-resource-targets) and [benchmark protocol](../PERFORMANCE.md#benchmark-protocol). Run release builds with a warm daemon, fixed clock and 500 app/command entries. Measure at least 100 runs per case after warm-up. The daemon evaluation budget below is an additional proposal, separate from the provider deadline.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Final edit of `32% of 540` in warm Root Search | Daemon receives decoded query to calculator hero ready for serialization, including routing, queueing and evaluation | < 5 ms |
| Same edit, first current matches | UI input commit to first matching frame submitted to the GPU | < 12 ms |
| Same edit, first visible matches | UI input commit to first matching frame actually presented | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| `dwight calc "32% of 540"` over local IPC | Start a fresh CLI process to process exit, including result output | < 20 ms |

Repeat with delayed providers and a blocked background rate refresh. Track the first frame containing the correct hero separately if other matches arrive earlier. Record timeouts and stale frames as failures. Measure clipboard acknowledgement and target restoration separately from evaluation; neither is part of the read budget.

## Acceptance cases

Use [controlled adapters](../PERFORMANCE.md#acceptance-tests) for delays and permission changes. Verify focus and clipboard behavior on real desktops.

| Scenario | Expected result |
|---|---|
| Type the budget expression; delay a competing answer | One built-in hero shows `172.8`. A denied Copy leaves it visible; acknowledged Copy closes once. |
| Type `= 32% of 540` with Calculator disabled | No other provider receives the text. |
| Edit the expression while `Enter` is pending, then deliver the old answer | No stale card or clipboard write. |
| Go offline with cached JPY rates, then remove the cache | First conversion shows rate age. Second returns `rates_unavailable`. Arithmetic still works. |
| Close the target before Paste; separately change the clipboard during temporary paste | No input goes to another window. A newer clipboard value survives restoration. |
| Run the numeric CLI example without a display and repeat via MCP | Same validated value, no UI, clipboard or rate refresh. MCP leaves history untouched. |
