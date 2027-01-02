# Performance and verification

[Dwight docs](README.md) · [Glossary](domain.md) · Targets and planned tests

Proposed budgets, unmeasured. Establish baselines during [desktop qualification](ROADMAP.md#macos-launch-matrix). Document workloads and reasons for target changes.

## Latency and resource targets

| Metric | Initial target | Measurement |
|---|---|---|
| Warm overlay open | P95 < 35 ms at 60 Hz; < 25 ms at 120 Hz | OS shortcut event to first visible, input-ready frame with warm desktop app |
| Launch dismissal | P95 < 35 ms at 60 Hz; < 25 ms at 120 Hz | `Enter` to first presented frame without the overlay, with immediate OS submission and delayed startup |
| External control RPC | P95 < 2 ms | Round trip on an established control connection using a benchmark-only echo with 1 KiB of JSON each way, including framing, encoding and decoding |
| App and command ranking | P95 < 5 ms | Submit a local query to ranked results ready for display, including queueing, policy and ranking over 500 entries |
| Local Root Search: submission | P95 < 12 ms | Committed input to GPU submission of the first frame containing current catalog matches, excluding loading placeholders |
| Local Root Search: presentation | P95 < 35 ms at 60 Hz; < 25 ms at 120 Hz | Same input event to actual presentation of that frame, including compositor and refresh delay |
| Fresh filename picker | P95 < 100 ms | First eligible edit to first presented verified hit on a 25,000-file local fixture, including helper startup. Separately require initial feedback within 50 ms. |
| Filename search | P95 < 50 ms | Committed edit in a warm picker to first presented verified filename, excluding content search and preview |
| Scrolling and layout changes | Native display refresh rate | Report missed frames and P95 frame time at 60 Hz and 120 Hz where supported (16.7 ms and 8.3 ms frame intervals) |
| Lazy text/code preview | P95 < 75 ms | Stable selection to first readable frame for a 64 KiB excerpt, including the 25 ms dwell, loading, decoding, viewport-first syntax highlighting (~80–120 visible lines immediately; remainder lazily on scroll or off-thread) and drawing |
| `dwight calc "32% of 540"` | P95 < 20 ms | With the desktop app stopped, measure fresh CLI process launch through local evaluation, output and process exit |
| Hidden palette | Zero frames during 60 seconds of idle time | After dismissal and animation completion, leave the desktop undisturbed. Record wakeups, CPU, GPU memory and per-process RSS as baselines |

## Plugin budgets

Warm runs. Follow each plugin’s link for all workloads, timing boundaries and failure checks.

| Plugin | Workload | Timed interval | Proposed P95 |
|---|---|---|---|
| [App Launcher](plugins/APP-LAUNCHER.md#performance) | `term`, 500 apps and commands | Query submission to ranked results ready for display | < 5 ms |
| [Calculator](plugins/CALCULATOR.md#performance) | `120 +` and `120 + 18%` in Root Search | Query submission to guidance or answer ready for display, measured separately | < 5 ms |
| [File Search](plugins/FILE-SEARCH.md#performance) | Warm picker, known matches | Committed edit to first presented matching filename | < 50 ms |
| [File Manager](plugins/FILE-MANAGER.md#performance) | Warm local directory with 1,000 entries | `→` keydown in Miller results to first presented page of 100 current entries | < 50 ms |
| [System Commands](plugins/SYSTEM-COMMANDS.md#performance) | Commit one level in a 32-app mixer | Action submission to authorized OS adapter dispatch | < 5 ms |
| [Window Management](plugins/WINDOW-MANAGEMENT.md#performance) | Left Half or Restore, two displays | Action submission to authorized desktop adapter dispatch | < 5 ms |
| [Calendar](plugins/CALENDAR.md#performance) | `review`, 1,000 occurrences | Query submission to filtered agenda ready for display | < 15 ms |
| [Emoji and symbols](plugins/EMOJI-PICKER.md#performance) | First 20 matches in the picker | Query submission to results ready for display | < 10 ms |
| [GIF Picker](plugins/GIF-PICKER.md#performance) | `wave`, 1,000 local GIF names, first 24 matches | Dedicated query submission to metadata ready, including queueing and policy, excluding decode | < 10 ms |
| [Clipboard History](plugins/CLIPBOARD-HISTORY.md#performance) | Filter 100 entries of 1 KiB each | Filter receipt to matching rows ready for display | < 5 ms |
| [Snippets](plugins/SNIPPETS.md#performance) | Fill one field used 20 times | Committed input to presented expansion | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| [Quicklinks](plugins/QUICKLINKS.md#performance) | Resolve `a&b` in a URL query value | Open action submission to validated destination ready for dispatch | < 2 ms |
| [AI Chat](plugins/AI-CHAT.md#performance) | Stop a streaming reply | Stop activation to active request invalidation | < 5 ms |
| [Hello example](plugins/HELLO.md#performance) | `HOL`, preview, choose over stdio | Start encoding query to decoded action outcome | < 3 ms |

**Separate dispatch from completion.** Report adapter acknowledgement, observed focus, time to first token and other external delays separately. Measure from approval onward; report prompt time separately. Use one monotonic clock across processes or report separate spans.

**Failure paths.** Use synthetic calendar, message and clipboard data. Simulate destructive actions and remote calls. Record fixtures and delays. Repeat with slow adapters, revoked access and superseded requests. Any stale result, leak or duplicate action fails.

## Benchmark protocol

Use release builds. Record machine, CPU, GPU, RAM, OS, refresh rate, scale, build and Rune revisions, enabled plugins, fixture and query set versions, index sizes and history state. Fix the clock for ranking. Use recording adapters for repeated external effects.

Warm each case, exclude warm-up and collect **at least 1,000 measured iterations** per latency case, variant, load, platform and refresh rate. Report counts, median, nearest-rank P95 and failures separately. Label smaller runs preliminary. Measure end to end directly; never sum percentiles. Mark unavailable presentation timing unmeasured.

**Trace each edit.** Measure input delay from the OS event timestamp to handler start. Trace input commit, routing, query submission, queue delay, publication, render wake, GPU submission and presentation. Distribute edits across the refresh interval, including just after vsync. Count lookups, plugin queries and child starts per `RequestStamp`, including replacements at unchanged text. Exclude query and result contents. Separate catalog and triggered latencies. Only current results count; an empty shell qualifies only for opening. Count timeouts and stale frames as failures.

### Scheduling decisions

Run local catalog matching (≤ 2,000 rows) and the shared pure bounded arithmetic evaluator **synchronously inline by default**. Keep arbitrary plugin handlers, slow queries, I/O, network or rate-cache conversions and decoding asynchronous on bounded workers, and keep [early-Enter fresh-press](PALETTE.md#fast-typing-and-activation) for async routes and unseen frames. On a real Mac at **60 and 120 Hz**, validate inline execution against a bounded worker for each workload separately and calibrate the **> 2,000-row** worker offload threshold. Hold the other path, renderer, fixtures and input timings fixed. Run idle and during catalog refresh.

1. **Catalog.** Run synchronous inline `nucleo-matcher` by default over ≤ 2,000 pre-encoded `Utf32String` rows with a reused `Matcher`, running `fuzzy_match` across all permitted candidates, computing `fuzzy_indices` for top-K displayed rows only and capping results at top-50, with identical policy filtering, scoring, in-memory history and title/subtitle-before-key tie-breaking. Compare against exhaustive ranking, offload catalogs above the calibrated > 2,000-row threshold to a bounded worker, and measure higher-level `nucleo` separately to isolate its scheduling costs. Include 500-row baselines, broad matches, long Unicode fields and > 2,000-row stress fixtures.
2. **Arithmetic (when Calculator is implemented).** Run the [shared pure bounded evaluator](plugins/CALCULATOR.md#arithmetic) synchronously inline by default and validate against a bounded worker. Measure guidance (`120 +`), complete answers (`120 + 18%`) and worst-case valid and rejected expressions separately. Check exact digits, guidance and errors.

Replay `term` with `Enter` **0, 5, 10 and 25 ms** after the final edit event, pending activation off (keeping early-Enter fresh-press for async routes and unseen frames). Schedule input independently of handler progress. Report input delay, missed frames, required repeat presses, wrong launches and end-to-end presentation per condition. Measure uninterrupted presentation separately if activation dismisses the palette.

**Validate and calibrate per workload.** Retain inline execution where it holds no input delay regression or missed frames under stress, and P95 under 5 ms to rank or produce guidance/answers, 12 ms to GPU submission and 35/25 ms to presentation at 60/120 Hz respectively. Any lost input, stale activation, wrong launch, ranking or arithmetic mismatch fails. Calibrate the > 2,000-row worker offload threshold downward if stress benchmarks exceed budget, moving expensive cases to bounded workers without truncating valid input or skipping candidates.

### Additional measurements

- Separate cold startup, first run after install or update, catalog refresh, uncached reads and concurrent provider load. For files, record tool versions, fixture size, coverage and verification time. On macOS measure `fd` startup, first paths, full listing, Nucleo matching and peak memory separately. Include 64 KiB local UTF-8 previews.
- Measure pure CLI calculation with the app stopped. Time `dwight search term --json` against a warm app from process launch through connection, peer checks, policy, ranking, output and exit.
- Only if considering [service extraction](ARCHITECTURE.md#when-to-extract-a-service), compare embedded and local RPC with identical rendering, ranking, history and edits. Measure presentation, cold startup, total RSS, idle wakeups and recovery after killing either process. Repeat during external search.

### Responsiveness under load

Compare each case with idle. Report P95, change from baseline, missed frames and failures. Opening and local search budgets still apply. Time catalog rebuilds separately.

| Case | Procedure | Required observation |
|---|---|---|
| Delayed source | Stall a source for 250 ms. Open and immediately type `term`. | `open_session` returns synchronously. Opening stays within budget. Focus, caret and IME work; all four characters arrive once. Time delayed data separately. |
| Slow launch | Submit immediately and delay completion by five seconds. Reopen Dwight before delivering success or failure. | One dispatch, dismissal within budget, no false timeout and no change to the reopened palette. Measure OS submission and actual startup separately. |
| Unresponsive foreground app | With no target-dependent features assert zero window inspections. For Paste, stall inspection for two seconds. Open Dwight, type, dismiss and reopen over a different window. | Opening and typing stay within budget. After 250 ms the target stays unresolved. No late result enables Paste, moves the palette or redirects placement. |
| Busy adapter | Saturate preview delivery and compute workers, then cancel a read and issue a permitted Copy using a test adapter. | Input and cancellation progress. Record adapter queue delay and action completion independently. Withhold the Copy acknowledgement: at the default 2 s deadline return `outcome_unknown` without replay. |
| Many registered commands | Register 1, 10 and 100 private search commands. Type `term` with 40 ms between edits, then pause for one second. Repeat with a miss. | One local lookup per committed edit. Zero plugin queries, backend reads or child starts, even after the pause. Record P95 for each registry size. |
| Slow system search | Stall a provider, switch from `fs abc` to `term` and launch. Deliver late output during cancellation. Repeat with the tool unavailable. | Local ranking and launch stay within budget. No late page, fallback search, orphaned process or file entries in the catalog. Measure cancellation delay. |
| macOS picker reuse | Type `fs re` through `fs readme`. Delay the only match 500 ms. Repeat with navigation before a better match, a capped listing, dismiss-and-reopen within the idle TTL and a miss. | Show progress by 50 ms, then the hit without another edit. Freeze order on interaction. One listing across edits, Update results, Back and warm reopen within the idle TTL (e.g., 5 minutes); zero `rg` calls. Rescan starts one more. Report caps and verify immediate disposal on revocation, root/exclusion change, memory cap, TTL expiry or quit. |
| Slow verification | Stall target verification for 500 ms. Type after `Enter` while verification is pending. | Input stays responsive. Invalidation wins, no OS call occurs and the operation settles once. Measure lock hold time separately from I/O. |
| Changing result height | Alternate one, eight and zero compact rows every 80 ms. Render `compact` height changes inside a fixed max-bounds transparent overlay surface (resizing the native window and swapchain only on explicit layout switches or display changes). Compare immediate versus spring resizing at 60 and 120 Hz. | Search stays anchored. Count missed frames, input delay and swapchain reallocations (expect zero per-keystroke swapchain reallocations across compact height changes). Keep immediate resizing as the default. |
| Stale system results | Return deleted, renamed, duplicate and excluded entries alongside valid hits. Repeat with known gaps in coverage. | Preserve provider order for verified hits only. Report verification cost and coverage separately. Service errors never appear as an empty search. |
| Exclusive routing | Submit `fs 2+2`, then `term`. Deliver the file page late and add a new matching app. Repeat with a disabled prefix, a timeout and an empty file result. | One filename request when authorized, zero calculator calls. No secondary search on failure. The local list and highlight stay fixed; the new app appears on the next search. Revocation still removes affected rows immediately. |
| Rapid navigation | Move every 15 ms across 64 KiB text previews while another provider responds late, then stop. | Selection tracks input locally. Only the final stable selection triggers a lazy fetch. Measure from that selection, including dwell. |

Use [test adapters](ARCHITECTURE.md#shared-code-and-native-adapters) for correctness and real desktop builds for latency.

## Acceptance tests

Select cases for the [current objective](ROADMAP.md#integration-checks). Tests for other plugins and clients apply when those consumers are implemented.

Pin fonts, locale, scale, fixture data and animation clock for headless tree and image comparisons. On real desktops, verify shortcut registration, focus restoration, IME input, screen-reader announcements and reduced motion. Include these cases in automated acceptance tests:

| Scenario | Expected result |
|---|---|
| Reopen after viewing clipboard history; leave all live sources unchanged | First frame contains no prior private content. An unchanged refresh schedules no extra frame. |
| Replace a query without changing the text, then dismiss and reopen | Each attempt gets a fresh `RequestStamp`. Discard late snapshots. Never replay input. |
| Compare optimized and exhaustive ranking with a fixed clock, catalog and history | Result order and tie-breaks match, including Unicode queries. `dwight explain` accounts for the order without changing it. |
| Train Terminal frecency, then disable or clear history with launches and SQLite writes outstanding | Explicit aliases retain priority (query affinity stays deferred). Both invalidate outstanding learning via `HistoryEpoch`. Disable restores unpersonalized order; a single dedicated SQLite connection for `history.sqlite3` lets `wal_checkpoint(TRUNCATE)` complete without reader contention so clear survives queued writes and restart. CLI never trains; MCP neither reads nor trains. |
| Revoke a root during a system query and deliver a delayed page | No revoked rows, counts, cursors or previews survive. Unaffected searches continue. |
| Press `Enter` after publication but before the new highlight appears in a frame | Never activate an unseen selection. If no displayed selection is still current, require a fresh press. Never queue activation. |
| Append a page while preview A is loading, select B, receive A late and retry a failed page | Earlier handles survive append. A cannot overwrite B. Run the same script on both hosts. Every settlement arrives once even when intermediate snapshots are skipped. |
| Activate Terminal twice before submission; lose focus on launch | Suppress repeats; concurrent activation returns `busy`. Dismiss on submission. Track settlement by `OperationId` after dismissal. Only eligible desktop `Opened` trains, once. Late callbacks cannot close a new view. |
| Race edit, dismissal, withdrawal, replacement, revocation or expiry against [commit](CORE-DATA-MODEL.md#commit-at-most-once) | Check the target off-lock, then serialize invalidation with zero-I/O in-memory commit checks (live binding, target check, grants, desktop and deadline) and consumption of one `CommitPermit`, releasing the lock before invoking the OS adapter. Invalidation first prevents mutation. Commit first permits one dispatch. Expiry before commit gives `timeout`; uncertain execution gives `outcome_unknown`. Never replay. |
| Press `Shift+Enter` with and without a secondary action | An empty slot shows no hint and does nothing. Reveal selects the installed bundle. Paste requires a verified target. |
| Run the [arithmetic vectors](plugins/CALCULATOR.md#arithmetic) in the palette and repeat on the CLI after Quit | Hero, copied text, plain output and serialized JSON digits agree. Errors leave the clipboard untouched. |
| Change a Copy target, withdraw and restore an identical app, or update only its badge | Reject changed and withdrawn bindings; each offer issues a unique opaque `SelectionHandle`, so withdrawal invalidates the old handle cleanly without extra value-revival tracking. A restored installation needs a fresh search. A badge in a whole snapshot preserves the binding. |
| Place the caret inside `term`, then press `Ctrl+J` and `Ctrl+K` with search or results focused under each Vim setting | Move down one result and back up. Preserve focus, text and caret. Issue no new query. |
| Type `j` with results focused under each setting | Off inserts `j` in search. Results only and Modal move down without issuing a query. |
| In Modal, type `hjkl`, press `Esc`, `j`, `gg`, `G`, then `/` | Keep `hjkl` intact, move through the loaded results and return to the saved caret in Insert. |
| Press `Esc` during IME composition or in the Action Panel | Only the active surface handles the key. Preserve the underlying mode and query. |
| Press `l` on a folder, then on a leaf in Normal | Enter the folder once. The leaf stays selected without executing an action. |
| Commit `120`, `120 +`, then `120 + 18%` | Zero Calculator calls for the number alone. Exactly one Calculator query and zero catalog lookups per subsequent edit. The hint cannot be copied. Copying `141.6` requires an acknowledged host operation. Headless calculation makes no clipboard call. |
| Approve an executable but withhold prefix consent, then change its manifest | No automatic dispatch without both approvals. Manifest changes require reapproval. Revocation invalidates outstanding grants and tokens. |
| Lose contact after dispatching an independent native mutation | Dispatch commits the operation. Report `outcome_unknown` without replay. |
| Cancel a slow native request with the handler blocked | The reader accepts cancellation independently. Enforce one active request per child, deadlines and restart limits. Discard late results. |
| Cycle layouts on name hits with `fs:index` only. Separately enter a folder with `fs:read` and type while it loads | Layout changes preserve row keys and issue zero queries. Only explicit navigation loads Miller data. Ignore superseded results. Back restores the picker with fresh bindings. |
| Request five confirmations on one adapter from independent callers | One visible, three waiting, fifth returns `busy`. Expire at 60 s or an earlier parent deadline. `timeout` executes nothing. |
| Cancel a requester or revoke a grant, then deliver approval | Zero handler invocations and zero OS changes. A fresh request needs its own approval. |
| Call a confirmation-required operation from a terminal or pipeline | Return `confirmation_required` without dispatch. No CLI confirmation flow until a method needs one. |
| Connect a mismatched client, search during catalog startup and saturate the listener across connections | Reject incompatible versions. Distinguish loading from a completed miss. Bound global work and keep desktop input responsive. |
| Fail a qualified peer check on either end; separately revoke headless consent mid-lookup | Reject failed checks without downgrade. Protected results and counts require verified peers, caller and OS grants and current consent, including cache hits. |
| Disable App Launcher during refresh, re-enable and deliver the old batch | Use a test hook or configuration reload. Reject retired registrations and stale source snapshots independently. File Search stays usable. Only fresh publication restores apps. |
| Request a palette session, activation of a selection or arbitrary command over the control socket | Reject methods outside the fixed controls. No external caller can impersonate the UI. |
| Request a desktop-only command through `ui.open` or attach an action to an activation request | Reject the request before showing the view or dispatching work. Apply the same checks to CLI startup arguments. |
| Stop Dwight and request MCP calculation, CLI arithmetic and CLI currency conversion | Only CLI arithmetic succeeds. The other requests return `service_unavailable`. With Dwight running but no cached rates, conversion returns `rates_unavailable`. |
| Lose the UI during confirmation or the connection after a mutation | Fail closed before approval; report an unknown outcome after uncertain execution. Never replay a mutation. |
| Run the CLI without a display, session bus or running app | Pure calculation succeeds. File search returns `service_unavailable`; `dwight ui open` returns `ui_unavailable`. No implicit launch. |
| Hide the palette, search and launch via CLI, quit Dwight and repeat | The hidden app serves the warm catalog and submits exactly one authorized launch. After quit both requests fail with `service_unavailable`. Only one owner writes history after relaunch. |
| Disable the control listener in a test build, then type `term` and copy a calculation | Both interactive flows work. No edit, preview, confirmation or clipboard request needs a control connection. |
| Start Wayland without a shortcut portal, or revoke the binding | Manual launch still works. The UI shows the actual binding or setup instructions. |
| Lose paste support while a result is highlighted | Withdraw Paste. Authorized Copy still requires explicit selection. |
| Copy excluded text, pause capture, then revoke access | Excluded and paused writes never appear. Revocation clears all entries and pins. |
| Stage a move, resolve a conflict and replace the source during confirmation | No replacement moves or existing file is overwritten. Report each entry separately. Reopening never replays a move. |
| Search at root, then type in GIF Picker with an approved provider | No provider request until explicit submission. Revoking approval cancels reads, removes previews and prevents export. |
| Close the target window before choosing Left Half | No other window moves. A new invocation captures a fresh target. |
| Cancel a snippet prompt, then reuse the snippet | Clipboard stays untouched. The new prompt starts empty. |
| Supply `a&b` to the [example Quicklink](DESKTOP.md#quicklinks) | Preview shows `q=a%26b` on the saved host. Only Open launches a browser. |
| Stop a chat stream, start a new chat and receive an old chunk | Discard the chunk. No automatic retry or previous messages reach the new chat. |

## Platform qualification

Run shared Rust and SDK tests on macOS and Linux. Exercise the same host-operation contracts with fake adapters for success, missing support, revoked consent and service loss. Before declaring Linux desktop support, test GNOME Wayland, KDE Plasma Wayland and an X11 session separately. Record distribution, architecture, desktop/compositor and portal versions. Publish each capability as supported, limited, unsupported or untested, including manual alternatives. A successful headless build alone does not qualify a desktop.
