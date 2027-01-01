# Calculator

[Plugin specs](README.md) · [Plugin terms](calculator/domain.md) · Planned · `@builtin/calculator` · [Product summary](../SEARCH.md#calculator)

You’re filling in a budget and need 32% of 540. Open Dwight from the spreadsheet and type `32% of 540`. Dwight shows a single answer, `172.8`. Press `Enter` to copy it, or `Shift+Enter` to paste it into the spreadsheet when Dwight can verify the target.

## One expression, one answer

![Root Search, CLI and MCP share local evaluation. Only a separate desktop action copies or pastes the result.](../images/plugin-calculator.svg)

Calculation is a local read. The answer is a selectable item with an expression, value and available actions. Copying or pasting requires a separate choice. The same calculation can run over SSH without a clipboard or display.

- **`plugins/calculator`** is a Rust `Plugin` that `dwight-ui` registers with the core at startup. Its pure Rust parser and evaluator serve `@builtin/calculator:calculate` (`kind = "both"`). The core calls the [SDK handlers](../PLUGINS.md#commands-views-and-host-operations) directly: `query` supplies a `View`, `execute` handles an item action and `invoke` returns structured calculation data.
- **`dwight-core`** owns routing, committed revisions, layout, item generations, policy and execution. It supplies effective grants, `available_operations`, a deadline and cancellation token. Privileged work goes through `ctx.host.call`. Proposed ownership for cached rates and private calculator history is local to the core, with the evaluator reading only the inputs needed for a calculation.
- **`dwight-ui`** owns the draft, caret, highlight, rendering and previous window. Its local adapter performs approved clipboard and paste work.

[Phase 1a](../ROADMAP.md#phase-1a-daily-driver-mvp) covers arithmetic and percentages, the `compact` hero, Copy and CLI. Phase 1b adds the other calculation families, pending Enter and Paste on qualified desktops. The roadmap adds `list` in Phase 2, `preview` in Phase 3 and MCP in Phase 4.

### Phase 1a arithmetic

Use the same bounded evaluator and formatter in `query` and `invoke`. `execute` copies the bound string. The following rules apply to numeric results, including the JSON number in `ActionOutcome.data.value`.

- **Syntax:** Accept decimal literals using `.`, parentheses, unary signs, `+`, `-`, `*`, `/` and integer powers `^`. Powers associate right and bind before unary signs. Multiplication and division precede addition and subtraction. `p% of x` means `(p / 100) * x`. `x + p%` and `x - p%` apply the percentage to `x`. Reserve natural-language ratios, scientific notation and unit conversions for 1b.
- **Bounds:** Limit input to 1,024 UTF-8 bytes, 128 tokens and 32 nested parentheses. Reject exponents outside `-63…63` before exponentiation. Parse decimal literals as exact fractions. Reduce after each operation; limit numerator and denominator to 128 decimal digits each. Use checked, bounded intermediate arithmetic, including during repeated multiplication. Exceeding any limit returns `numeric_limit`.
- **Formatting:** Round once at output to at most 12 fractional digits, ties to even. Use ASCII digits, optional leading minus, `.` as decimal point, no grouping or exponent, no trailing fractional zeros and `0` for negative zero. Show the same text in the hero, Copy and plain CLI. Emit those digits as a JSON number without conversion through binary floating point. Test the serialized digits directly; clients using binary64 may lose precision.
- **Errors:** Invalid or incomplete explicit expressions return `invalid_expression`; a zero divisor or zero raised to a negative exponent returns `division_by_zero`. Reject `0^0` as `invalid_expression`. No failed evaluation produces a selectable answer, clipboard write or CLI stdout.

In Root Search, prefix each test input with `= ` so bare numbers and incomplete expressions also reach Calculator. Check the hero and Copy for successful results. Quit Dwight, then repeat without the prefix using the plain CLI and `--json`. Check all outputs against the same expected digits. Repeat under a comma-decimal locale.

| Expression | Result or error |
|---|---|
| `32% of 540`, `120 + 18%` | `172.8`, `141.6` |
| `0.1 + 0.2`, `1 / 3`, `(1 / 3) * 3` | `0.3`, `0.333333333333`, `1` |
| `0.0000000000005`, `0.0000000000015`, `-0` | `0`, `0.000000000002`, `0` |
| `2^53 + 1`, `-2^2` | `9007199254740993`, `-4` |
| `1 / 0`, `1 +`, `2^1000000` | `division_by_zero`, `invalid_expression`, `numeric_limit` |

## Get an answer in Root Search

1. **Type `32% of 540`.** Each committed edit gets a new revision. After checking [explicit triggers](../SEARCH.md#routing-a-query), the core checks the syntax locally. A complete expression routes only to Calculator. Recognition needs no evaluation, stored state or plugin request. The evaluator remains responsible for numeric limits and errors.
2. **Type `= 32% of 540` to ask only Calculator.** The core strips the `= ` trigger and routes the remainder exclusively to this provider. If it is disabled or denied, keep the query out of other providers. The [example manifest](../PLUGINS.md#example-manifest) proposes one grapheme minimum after routing, one result and a 10 ms deadline.
3. **Read the card.** `query` receives `scope = "root"`, the active layout and remaining budget. With `ranking = "answer"` the hero containing the expression and value is the whole result. No catalog lookup runs.
4. **Keep editing.** Plain `term`, `2048` or `2 +` stays in the catalog. `= 2048` explicitly asks for a numeric value. Explain invalid explicit expressions, unavailable inputs and timeouts in place. Never activate an earlier value.

Publish only the answer for the [current revision](../PROTOCOL.md#session-state-and-streaming). A newer edit cancels the previous read. Discard late replies even when the evaluator ignores cancellation.

### How expression recognition works

Calculator owns the grammar. At startup the resident app pairs a pure syntax check with `@builtin/calculator:calculate`. The core runs that check only after [explicit prefixes](../SEARCH.md#routing-a-query) have been ruled out. It receives a yes or no; arithmetic rules stay out of the core. Native plugins cannot install recognizers.

**Proposed approach:** Share one tokenizer and parser between recognition and evaluation. For `32% of 540`, the tokenizer identifies `32`, `%`, `of` and `540`. The parser checks that these form a complete percentage expression and consume the entire input. `32% of` is incomplete and `32% of 540.txt` has trailing text. Both stay in the local catalog. Only a selected, authorized Calculator query computes the result.

Limit recognition to the [arithmetic grammar's structural bounds](#phase-1a-arithmetic). Checking whether a divisor is zero or an exponent is too large belongs to evaluation. An explicit `= ` bypasses recognition and lets Calculator report syntax and limit errors directly.

**Open decision:** Should `-42` or `(42)` count as a calculation? For initial arithmetic, we propose requiring a binary operator or supported percentage expression for implicit routing. This keeps standalone numbers searchable. `= -42` and `= (42)` remain explicit requests.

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

Bind each action to the exact string it will use, e.g. `value = "172.8"` for Copy. On keydown `action.execute` identifies the session, view, revision, stable key, item generation and action ID. The host checks grants and passes the [retained binding](../PROTOCOL.md#action-validation-and-errors) to `execute`. Copy from that binding without consulting the clock or rates again. Publishing a changed answer advances its generation and invalidates earlier activations.

1. **Copy Result (`Enter`).** `@builtin/calculator:calculate:copy` awaits `CopyText { text }` with `clipboard:write`. For the budget example the UI writes `172.8`. After acknowledgement the plugin returns an `ActionOutcome` requesting `CloseOverlay`. The core delivers validated `session.effects` once. Dismiss and restore prior focus unless the user has switched apps. Denial or failure keeps the answer visible.
2. **Copy Full Expression or Copy Raw Value (later).** Open `Mod+.` and choose the desired representation. Use the same checked `CopyText` path. Full Expression includes the entered expression and answer. Raw Value uses the canonical numeric text. Define nonnumeric formats before enabling these actions for other result types.
3. **Paste into Active App (`Shift+Enter`).** Await `Paste { text }` with `os:paste`. The originating UI restores and verifies the window captured when the palette opened before sending input. If temporary clipboard use is necessary, require `clipboard:read` and `clipboard:write`, preserve supported formats and restore only if the clipboard is unchanged since Dwight wrote it.
4. **If Paste is unavailable or fails,** offer explicit Copy when permitted. A Wayland compositor may prevent target verification even when copying works. Never paste into a substitute window, copy automatically or report success before acknowledgement. A missing required desktop returns `ui_unavailable`; denied consent returns `permission_denied`. [Desktop operation availability](../ARCHITECTURE.md#operation-availability)

**Fast typing:** Only `copy` among calculator actions is eligible for [pending Enter](../PALETTE.md#fast-typing-and-activation). With a pending Root Search and no current result, wait up to 100 ms for `local_complete`. Copy once only if the hero is the eligible top item and no confirmation is required. Further edits, navigation, focus loss, expiry or revocation cancel the pending action. Never queue Paste.

If the deadline expires while the clipboard operation is queued, close the [commit gate](../CORE-DATA-MODEL.md#commit-exactly-once) and report `timeout`. If the adapter already committed and the acknowledgement is missing, report `outcome_unknown`. Verify the destination before trying again. A late acknowledgement cannot close a superseding view. [Action validation and effects](../PROTOCOL.md#action-validation-and-errors)

## Review a calculation

1. **Choose Open History from the Action Panel.** The intended destination is the dedicated `list` view. The host validates the navigation request, preserves the prior query and activates a fresh view. The plugin supplies permitted history rows through a read-only `query` with `scope = "command"`.
2. **Select an entry.** Use `Ctrl+J` / `Ctrl+K` to move locally and `Mod+L` to switch to `preview` for a breakdown where supported. Preserve the selected key across the layout change. For example, a percentage breakdown can show `540 × 0.32 = 172.8`. `Mod+[` returns to the previous view. [Layout resolution](../PALETTE.md#layout-resolution)
3. **Disable collection or clear stored history.** These controls are independent of [ranking history](../CONFIGURATION.md#settings-and-local-data) and Clipboard History. Keep entries local and exclude expressions from default logs. MCP cannot read or update history.

**Open contracts:** Define the history destination, retention, recording trigger and storage access before shipping. Proposed policy: record successful desktop copies and pastes outside read-only handlers. Skip intermediate edits and headless calculations. Preserve the original value and timestamp so revisiting a conversion cannot silently substitute today’s rate.

## Terminal and MCP

The [numeric command](../PLUGINS.md#example-manifest) declares `pure = true` for invocation. The CLI always evaluates pure expressions locally, including over SSH, without a socket, saved state or host calls. A conversion requiring cached rates uses the resident app: `service_unavailable` if it is absent, `rates_unavailable` if the cache is empty.

- **CLI:** `dwight calc "32% of 540" --json` validates `{"expression":"32% of 540"}` and calls the same pure handler as `@builtin/calculator:calculate`. Validate `ActionOutcome.data` and print `{"value":172.8}`. Plain output is `172.8`. Errors go to stderr with nonzero exit. [CLI output](../CLI.md#arguments-output-and-confirmation)
- **MCP:** `dwight_calculate` always calls the resident app, including for arithmetic. Return `service_unavailable` if it is absent. [Default access](../MCP.md#default-access) covers local evaluation and cached rates only. `dwight_search` only searches the catalog. No calculator history, clipboard, paste or network refresh. Neither headless path opens a window or executes the hero’s action.
- **Schema boundary:** The SDK example accepts only a numeric `value`. Define and validate richer outputs for units, radix text, dates, time zones and rate provenance before promising those JSON responses. The example’s `clipboard:write` permission covers Copy only; Paste and optional refresh need their own declarations and grants.

## Performance

Use the [shared targets](../PERFORMANCE.md#latency-and-resource-targets) and [benchmark protocol](../PERFORMANCE.md#benchmark-protocol). Run release builds with a warm desktop app, fixed clock and 500 app/command entries. The core evaluation budget below is an additional proposal, separate from the provider deadline.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Final edit of `32% of 540` in warm Root Search | Core receives query to calculator hero ready for display, including routing, queueing and evaluation | < 5 ms |
| Same edit, first current matches | UI input commit to first matching frame submitted to the GPU | < 12 ms |
| Same edit, first visible matches | UI input commit to first matching frame actually presented | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| `dwight calc "32% of 540"` with the desktop app stopped | Fresh CLI process launch through result output and process exit | < 20 ms |

Repeat with a blocked background rate refresh. Record timeouts, competing searches and stale frames as failures. Measure clipboard acknowledgement and target restoration separately from evaluation; neither is part of the read budget.

## Acceptance cases

Use [controlled adapters](../PERFORMANCE.md#acceptance-tests) for delays and permission changes. Verify focus and clipboard behavior on real desktops.

| Scenario | Expected result |
|---|---|
| Type `2`, then `2 +`, then `2 + 3` | The first two edits search the local catalog. Only the complete expression calls Calculator. |
| Compare `2 +`, `= 2 +` and `1 / 0` | Ordinary incomplete input stays searchable. The explicit expression reaches Calculator and returns `invalid_expression`. Division by zero passes recognition and fails during evaluation. Neither error starts a catalog search. |
| Type `fs 2+3` with File Search enabled | File Search receives `2+3` literally. Calculator receives no request. |
| Type the budget expression | Only Calculator runs on the final edit. One hero shows `172.8`. A denied Copy leaves it visible; acknowledged Copy closes once. |
| Type `= 32% of 540` with Calculator disabled | No other provider receives the text. |
| Edit the expression while `Enter` is pending, then deliver the old answer | No stale card or clipboard write. |
| Refresh cached rates between query and Copy | If the original result remains current, copy its exact value. If replaced, reject the obsolete generation. Never copy a value the user did not see. |
| Go offline with cached JPY rates, then remove the cache | First conversion shows rate age. Second returns `rates_unavailable`. Arithmetic still works. |
| Close the target before Paste; separately change the clipboard during temporary paste | No input goes to another window. A newer clipboard value survives restoration. |
| Run the numeric CLI example over SSH with Dwight stopped; repeat via MCP with Dwight running | Same validated value, no overlay, clipboard or rate refresh. MCP leaves history untouched. |
