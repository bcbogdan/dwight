# Calculator

[Dwight docs](README.md) · [Plugin SDK](plugins.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Planned · `@builtin/calculator`

Calculator answers arithmetic, percentages and conversions as you type. This page covers the expressions it accepts, how it evaluates them, copying the answer and headless use.

You’re adding 18% to a budget of 120. Type `120` and Dwight searches the catalog. Type `+` and Calculator shows “Enter a number to add”. Finish with `18%` and the card shows `141.6`. Press `Enter` to copy it, or `Shift+Enter` to paste it into the spreadsheet when Dwight can verify the target.

| At a glance | |
|---|---|
| Source | `plugins/calculator`, outside the [current objective](roadmap.md#current-objective) |
| Proposed layouts | `compact` (default, an inline hero card in Root Search). `list` and `preview` for dedicated history and breakdowns. |
| Capabilities | `clipboard:read`, `clipboard:write`, `os:paste`, `network:rates` (optional background rate refresh) |
| [Input](#what-can-i-calculate) | Arithmetic and scientific functions, percentages, units, currency, time zones and dates |
| [Actions](#copy-or-paste-the-displayed-answer) | Copy Result (`Enter`), Paste into Active App (`Shift+Enter`), Open History (`list`). Later: Copy Full Expression, Copy Raw Value. |
| [CLI](#terminal-and-mcp) | `dwight calc "32% of 540"` |
| [MCP](#terminal-and-mcp) | `dwight_calculate` |

## One expression, one answer

![Root Search, CLI and MCP share local evaluation. Only a separate desktop action copies or pastes the result.](images/plugin-calculator.svg)

Calculation is a local read. Copy and Paste require separate choices.

- **`plugins/calculator`** registers `@builtin/calculator:calculate`. Its read-only [`query`](plugins.md#commands-views-and-host-operations) returns one `Answer` or `Message`. The plugin owns later rate caches and private calculator history.
- **`dwight-core`** routes the request, checks policy, publishes the result with private action bindings and dispatches approved effects.
- **`dwight-ui`** owns input, layout, focus and the previous window. Its adapter performs approved clipboard and paste work.

**Arithmetic runs inline.** The shared, pure, bounded Rust arithmetic evaluator runs synchronously inline by default in Root Search. The CLI calls it directly. Move expensive cases to a bounded worker only if the [scheduling benchmark](performance.md#scheduling-decisions) exceeds budget under stress. Later rate-cache lookups, history reads and other non-pure handlers stay asynchronous on bounded workers.

Qualify Paste separately from Copy.

### Arithmetic

Use one bounded evaluator and formatter for the displayed answer, copied text, plain CLI output and JSON `value`.

- **Syntax:** Accept decimal literals using `.`, parentheses, unary signs, `+`, `-`, `*`, `/` and integer powers `^`. Powers associate right and bind before unary signs. Multiplication and division precede addition and subtraction. `p% of x` means `(p / 100) * x`. `x + p%` and `x - p%` apply the percentage to `x`. Reserve natural-language ratios, scientific notation and unit conversions for separate handlers.
- **Bounds:** Limit input to 1,024 UTF-8 bytes, 128 tokens and 32 nested parentheses. Reject exponents outside `-63…63` before exponentiation. Parse decimal literals as exact fractions. Reduce after each operation; limit numerator and denominator to 128 decimal digits each. Use checked, bounded intermediate arithmetic, including during repeated multiplication. Exceeding any limit returns `numeric_limit`.
- **Formatting:** Round once at output to at most 12 fractional digits, ties to even. Use ASCII digits, optional leading minus, `.` as decimal point, no grouping or exponent, no trailing fractional zeros and `0` for negative zero. Show the same text in the hero, Copy and plain CLI. Emit those digits as a JSON number without conversion through binary floating point. Test the serialized digits directly; clients using binary64 may lose precision.
- **Errors:** A valid start that needs more input produces interactive guidance. Invalid expressions and incomplete headless submissions return `invalid_expression`; a zero divisor or zero raised to a negative exponent returns `division_by_zero`. Reject `0^0` as `invalid_expression`. No failed evaluation produces a selectable answer, clipboard write or CLI stdout.

In Root Search, prefix each test input with `= ` to exercise the evaluator independently of automatic routing. Check the hero and Copy for successful results. Quit Dwight, then repeat without the prefix using the plain CLI and `--json`. Check all outputs against the same expected digits. Repeat under a comma-decimal locale.

| Expression | Result or error |
|---|---|
| `32% of 540`, `120 + 18%` | `172.8`, `141.6` |
| `0.1 + 0.2`, `1 / 3`, `(1 / 3) * 3` | `0.3`, `0.333333333333`, `1` |
| `0.0000000000005`, `0.0000000000015`, `-0` | `0`, `0.000000000002`, `0` |
| `2^53 + 1`, `-2^2` | `9007199254740993`, `-4` |
| `1 / 0`, `2^1000000` | `division_by_zero`, `numeric_limit` |
| `1 +` | Guidance in the palette; `invalid_expression` on the CLI |

## Get an answer in Root Search

| Committed input | What happens |
|---|---|
| `12` | The core searches the catalog. Calculator receives nothing. |
| `12 +` | The operator selects Calculator. Its first `query` receives `12 +` and returns a hint: “Enter a number to add”. |
| `12 + 3` | Calculator replaces the hint with `15` and offers Copy. |
| `12 + 3 /` | The previous result becomes inert immediately. Calculator prompts for a divisor. |
| `12 + 3 / 0` | Calculator explains division by zero in place. No action is available. |
| Backspace to `12` | No prefix matches. The core cancels the last Calculator query and searches the catalog. |

Publish one [whole snapshot](core.md#sessions-and-snapshots): an `Answer` with the expression, displayed value and available actions, or a `Message` with guidance or a diagnostic and no binding. Rune keeps focus in the input. Each attempt gets a fresh `RequestStamp`, even at the same edit. Cancel superseded reads and reject late results, including those from retired registrations.

### How expression recognition works

The [command registration](plugins.md#example-manifest) sets `prefix = "= "` and `min_chars = 1`. The resident adds the variable prefix. [Search defines routing](search.md#routing-a-query); Calculator parses only the routed expression under the host deadline and [arithmetic limits](#arithmetic).

Use `= 2048`, `= (2 + 3) * 4` or `= 2^8` for expressions that need an explicit shortcut. `12 + apples` reaches Calculator for a diagnostic. `2026-01` means subtraction; use `fs 2026-01` to search for that filename.

## What can I calculate?

These examples show Calculator input. In Root Search, use `= ` when an expression lacks the number-and-operator prefix. The CLI and MCP already target Calculator directly.

| Kind | Try | What the evaluator needs to do |
|---|---|---|
| Arithmetic and scientific | `(2 + 3) * 4`, `0xff to dec`, `42 in bin` | Respect precedence and parentheses; return `20`, `255` and binary `101010` respectively. Also support exponents, roots, trigonometry, logs, constants, bitwise operations and radix conversions. |
| Percentages | `32% of 540`, `120 + 18%`, `85 is what % of 200` | Distinguish a fraction of a base, a relative increase and a ratio: `172.8`, `141.6` and `42.5%`. |
| Units | `10ft in m`, `72F to C`, `250MB in GiB` | Convert compatible dimensions, including temperature offsets and decimal versus binary data sizes. Cover length, mass, temperature, volume, area, speed and data sizes. |
| Time zones and dates | `5pm ldn in sf`, `now in tokyo`, `3 weeks from today`, `days until Dec 31` | Resolve zones, dates and offsets for the relevant instant. Also support Unix epoch conversions. Pin clock and zone in tests; ambiguous names and daylight-saving transitions need explicit resolution rules. |
| Currency | `4500 JPY to USD`, `$150 in EUR` | Use cached fiat rates, with crypto optional. Show the rate timestamp in plain text and its age when offline. Missing required rates return `rates_unavailable`. |

**Rate refresh:** Only optional background refresh may use `network:rates`, scoped to the rates integration. Never wait for a network reply on an edit. Without the grant or connectivity, use the populated cache; other calculations continue offline. The provider, refresh schedule, cache lifetime and typed refresh operation remain open. No general network access is implied.

## Copy or paste the displayed answer

`activate` identifies the displayed answer and action. The host resolves the [private immutable binding](core.md#action-validation-and-errors) without recalculating or consulting rates or the clock. [Early Enter](ui.md#fast-typing-and-activation) requires a fresh press on the answer for async routes and unseen frames.

1. **Copy Result (`Enter`).** `@builtin/calculator:calculate:copy` binds `Copy("141.6")` in the budget example. Require `clipboard:write`. On clipboard acknowledgement dismiss only the current palette and restore prior focus unless the user switched apps. Denial or failure keeps the answer visible.
2. **Copy Full Expression or Copy Raw Value (later).** Open `Mod+.` and choose the expression with its answer or the canonical numeric text. Bind each representation separately to `Copy(text)`. Define nonnumeric formats before enabling them.
3. **Paste into Active App (`Shift+Enter`).** Await `Paste { text }` with `os:paste`. The originating UI restores and verifies the window captured when the palette opened before sending input. If temporary clipboard use is necessary, require `clipboard:read` and `clipboard:write`, preserve supported formats and restore only if the clipboard is unchanged since Dwight wrote it.
4. **If Paste is unavailable or fails,** offer explicit Copy when permitted. A Wayland compositor may prevent target verification even when copying works. Never paste into a substitute window, copy automatically or report success before acknowledgement. A missing required desktop returns `ui_unavailable`; denied consent returns `permission_denied`. [Desktop operation availability](core.md#operation-availability)

Copy and Paste follow the [core commit rules](core.md#commit-at-most-once). Because each offered action carries a unique opaque `SelectionHandle`, withdrawing an answer invalidates its old handle cleanly even if the same value returns, without extra value-revival tracking. See [typing while copying](core.md#example-type-while-copying).

## Review a calculation

1. **Choose Open History from the Action Panel.** After validation, open the dedicated `list` view locally, preserving the prior query. Load permitted `Rows` asynchronously through a read-only `query`.
2. **Select an entry.** Move locally with `Ctrl+J` / `Ctrl+K`. `Mod+L` switches to `preview` for a breakdown such as `540 × 0.32 = 172.8`. [Layout changes](ui.md#layout-resolution) preserve text and selection; request only missing data. `Mod+[` returns to the previous view.
3. **Disable collection or clear stored history.** These controls are independent of [ranking history](configuration.md#settings-and-local-data) and Clipboard History. Keep entries local and exclude expressions from default logs. MCP cannot read or update history.

**Open contracts:** Define the history destination, retention, recording trigger and storage access before shipping. Proposed policy: record successful desktop copies and pastes outside read-only handlers. Skip intermediate edits and headless calculations. Preserve the original value and timestamp so revisiting a conversion cannot silently substitute today’s rate.

## Terminal and MCP

- **CLI:** `dwight calc "32% of 540" --json` validates the expression and prints `{"value":172.8}`. Plain output is `172.8`. [Errors](cli.md#arguments-output-and-confirmation) go to stderr with nonzero exit. Pure arithmetic always runs in the CLI, including over SSH, without a socket, saved state, host calls or graphical login.
- **Resident:** Cached conversions use a fixed [control method](protocol.md#connection-and-initialization) with [peer verification](protocol.md#local-peer-identity). Enforce caller scope on cache reads and delivery. A missing resident gives `service_unavailable`; missing rates give `rates_unavailable`. Define and validate richer outputs for units, radix text, dates, zones and rate provenance before exposing them.
- **MCP:** `dwight_calculate` always requires the resident, including for arithmetic. [Default access](mcp.md#default-access) covers local evaluation and cached rates only. `dwight_search` only searches the catalog. Neither headless path accesses calculator history, opens a window, copies, pastes or refreshes rates.

## Glossary

**Expression**:
The calculation being entered. In `= 32% of 540`, the expression is `32% of 540`; the leading `= ` directs the query to Calculator. In `12 +`, both the number and operator belong to the expression.

**Input guidance**:
A message explaining what to enter next, such as “Enter a number to add” for `12 +`. It has no action.

**Pure calculation**:
A calculation needing no saved data, network or desktop access. The CLI evaluates `32% of 540` directly, even over SSH with Dwight closed.

**Relative percentage**:
A percentage added to or subtracted from the base amount. `120 + 18%` gives `141.6`, while `18% of 120` gives just the increase, `21.6`.

**Displayed value**:
The exact text bound to Copy Result. Round only the final answer: `1 / 3` displays `0.333333333333` while `(1 / 3) * 3` gives `1`.

**Full expression**:
The original expression together with its answer. For a numeric answer, Copy Raw Value gives just the number.

**Cached rate**:
A previously obtained exchange rate with a timestamp. An offline conversion can use it and show its age; a missing rate leaves that conversion unavailable.

**Calculator history**:
A private collection of past calculations for review, separate from search preferences and copied text. A breakdown explains a calculation, for example `540 × 0.32 = 172.8`.

Also used here:

- [Core terms](core.md#glossary): Result (here an answer), Snapshot, Request stamp, Action binding and Commit.
- [Trigger prefix and Variable prefix](search.md#glossary): `= ` and the number-and-operator pattern.
- [Paste target](ui.md#glossary): the app that receives the answer.

## Performance

Use the real-Mac 60/120 Hz [scheduling benchmark](performance.md#scheduling-decisions) to verify that [inline arithmetic](#one-expression-one-answer) adds no input delay or missed frames under stress. The evaluation budget is an unmeasured proposal, separate from the host deadline. Measure guidance and answers separately.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| First operator in `120 +` | Core receives query to Calculator guidance ready for display, including routing and queueing | < 5 ms |
| Final edit of `120 + 18%` in warm Root Search | Core receives query to calculator hero ready for display, including routing, queueing and evaluation | < 5 ms |
| Same edit, first current answer | UI input commit to first matching frame submitted to the GPU | Meets the [GPU submission target](ui.md#performance) |
| Same edit, first visible answer | UI input commit to first matching frame actually presented | Meets the [presentation target](ui.md#performance) |
| `dwight calc "32% of 540"` with the desktop app stopped | Fresh CLI process launch through result output and process exit | Meets the [CLI process target](cli.md#performance) |

Fail on stale answers, unintended actions, timeouts or competing searches. Measure clipboard acknowledgement and target restoration separately.

## Testing

Use [controlled adapters](core.md#testing) for delays and permission changes. Verify focus and clipboard behavior on real desktops.

| Scenario | Expected result |
|---|---|
| Run the [arithmetic vectors](#arithmetic) in the palette and repeat on the CLI after Quit | Hero, copied text, plain output and serialized JSON digits agree. Errors leave the clipboard untouched. |
| Commit `120`, `120 +`, then `120 + 18%` | Zero Calculator calls for the number alone. Exactly one Calculator query and zero catalog lookups per subsequent edit. The hint cannot be copied. Copying `141.6` requires an acknowledged host operation. Headless calculation makes no clipboard call. |
| Type `2`, then `2 +`, then `2 + 3` | No Calculator call for `2`. One query per subsequent edit: a hint first, then `5`. No catalog lookup on either Calculator edit. |
| Try `2+`, `2 -`, `2*`, `2 /` and `= 2 +` | Each returns guidance. No Copy, Paste or pending activation. `dwight calc "2 +"` reports `invalid_expression`. |
| Delete `+` from `2+` before guidance arrives | Catalog matches for `2` remain visible. Ignore the late hint. |
| Paste `12 + apples` or `1 / 0` | Calculator reports the problem. No catalog fallback or stale Copy action. |
| Type `fs 2+3` with File Search enabled | File Search receives `2+3` literally. Calculator receives no request. |
| Type `120 + 18%` | Only Calculator runs on the final edit. One hero shows `141.6`. A denied Copy leaves it visible; acknowledged Copy closes once. |
| Type `= 32% of 540` with Calculator disabled | No other provider receives the text. |
| Press `Enter` before the answer arrives; then deliver it | No clipboard write until a fresh press. |
| Edit before Copy commits, restore the answer, then release the adapter | No write. If Copy committed first, write the original value once and leave the newer view open. |
| Refresh cached rates between query and Copy | Copy the exact displayed value if still current. Reject a withdrawn binding. |
| Go offline with cached JPY rates, then remove the cache | First conversion shows rate age. Second returns `rates_unavailable`. Arithmetic still works. |
| Close the target before Paste; separately change the clipboard during temporary paste | No input goes to another window. A newer clipboard value survives restoration. |
| Run the numeric CLI example over SSH with Dwight stopped; repeat via MCP with Dwight running | Same validated value, no overlay, clipboard or rate refresh. MCP leaves history untouched. |
