# Performance and verification

[Dwight docs](README.md) · [Glossary](domain.md) · Targets and planned tests

These are proposed budgets. No desktop results have been measured yet. [Phase 0](ROADMAP.md#phase-0-rune-and-platform-feasibility) establishes reference measurements; record any target changes with the workload and rationale.

## Latency and resource targets

| Metric | Initial target | Measurement |
|---|---|---|
| Warm overlay open | P95 < 35 ms at 60 Hz; < 25 ms at 120 Hz | OS shortcut event to first visible, input-ready frame with warm desktop app |
| Launch dismissal | P95 < 35 ms at 60 Hz; < 25 ms at 120 Hz | `Enter` to first presented frame without the overlay, with immediate OS submission and delayed startup |
| External control RPC (1b) | P95 < 2 ms | Round trip on an established control connection using a benchmark-only echo with 1 KiB of JSON each way, including framing, encoding and decoding |
| App and command ranking | P95 < 5 ms | Submit a local query to ranked results ready for display, including queueing, policy and ranking over 500 entries |
| Root search: submission | P95 < 12 ms | Committed input to GPU submission of the first frame containing current matches, excluding loading placeholders |
| Root search: presentation | P95 < 35 ms at 60 Hz; < 25 ms at 120 Hz | Same input event to actual presentation of that frame, including compositor and refresh delay |
| Indexed filename search | P95 < 50 ms | Committed edit in File Search to first presented matching filename from 100,000 indexed paths, excluding content search and preview |
| Scrolling and layout changes | Native display refresh rate | Report missed frames and P95 frame time at 60 Hz and 120 Hz where supported (16.7 ms and 8.3 ms frame intervals) |
| Lazy text/code preview | P95 < 75 ms | Stable selection to first readable frame, including the 25 ms dwell, loading, decoding and drawing |
| `dwight calc "32% of 540"` | P95 < 20 ms | With the desktop app stopped, measure fresh CLI process launch through local evaluation, output and process exit |
| Hidden palette | Zero frames during 60 seconds of idle time | After dismissal and animation completion, leave the desktop undisturbed. Record wakeups, CPU, GPU memory and per-process RSS as baselines |

## Plugin budgets

These are proposed P95 limits for warm runs. Each link opens the plugin's full workload, timing boundaries and failure checks. The table highlights one measurement per plugin so a slow operation can be traced to the right part of Dwight.

| Plugin | Workload | Timed interval | Proposed P95 |
|---|---|---|---|
| [App Launcher](plugins/APP-LAUNCHER.md#performance) | `term`, 500 apps and commands | Query submission to ranked results ready for display | < 5 ms |
| [Calculator](plugins/CALCULATOR.md#performance) | `120 +` and `120 + 18%` in Root Search | Query submission to guidance or answer ready for display, measured separately | < 5 ms |
| [File Search](plugins/FILE-SEARCH.md#performance) | 100,000 indexed paths | Committed edit to first presented matching filename | < 50 ms |
| [File Manager](plugins/FILE-MANAGER.md#performance) | Warm local directory with 1,000 entries | `→` keydown in Miller results to first presented page of 100 current entries | < 50 ms |
| [System Commands](plugins/SYSTEM-COMMANDS.md#performance) | Commit one level in a 32-app mixer | Action submission to authorized OS adapter dispatch | < 5 ms |
| [Window Management](plugins/WINDOW-MANAGEMENT.md#performance) | Left Half or Restore, two displays | Action submission to authorized desktop adapter dispatch | < 5 ms |
| [Calendar](plugins/CALENDAR.md#performance) | `review`, 1,000 occurrences | Query submission to filtered agenda ready for display | < 15 ms |
| [Emoji and symbols](plugins/EMOJI-PICKER.md#performance) | First 20 matches in the picker | Query submission to results ready for display | < 10 ms |
| [GIF Picker](plugins/GIF-PICKER.md#performance) | `wave`, 1,000 local GIF names, first 24 matches | Dedicated query submission to metadata ready, including queueing and policy, excluding decode | < 10 ms |
| [Clipboard History](plugins/CLIPBOARD-HISTORY.md#performance) | Filter 100 entries of 1 KiB each | Desktop adapter receives filter to matching rows ready for display | < 5 ms |
| [Snippets](plugins/SNIPPETS.md#performance) | Fill one field used 20 times | Committed input to presented expansion | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| [Quicklinks](plugins/QUICKLINKS.md#performance) | Resolve `a&b` in a URL query value | Open action submission to validated destination ready for dispatch | < 2 ms |
| [AI Chat](plugins/AI-CHAT.md#performance) | Stop a streaming reply | Stop activation to request invalidation in `dwight-core` | < 5 ms |
| [Hello example](plugins/HELLO.md#performance) | `HOL`, preview, choose over stdio | Start encoding query to decoded action outcome | < 3 ms |

**Separate dispatch from completion.** A fast handoff can still leave the user waiting. Record adapter acknowledgement, observed focus, provider time to first token and other external delays separately where applicable. Measure confirmations from approval onward and report time in the prompt separately. For intervals spanning processes, use a shared monotonic timebase or report the spans separately. Never subtract timestamps from unrelated clocks.

**Exercise failure paths.** Use synthetic calendar events, messages and clipboard data. Simulate destructive actions and remote model calls with isolated adapters. Record the fixture and delay profile alongside results. Recheck responsiveness with a slow adapter, revoked access and a newer request in flight. A stale result, leaked value or duplicate action fails the scenario regardless of timing.

## Benchmark protocol

Use release builds on a named reference machine. Record CPU, GPU, RAM, OS, display refresh rate, scale, Rune revision, enabled plugins and index sizes. For each millisecond latency case, collect **at least 1,000 measured iterations after warm-up** per platform and refresh rate. Report sample counts, median, nearest-rank P95 and failures separately. Label smaller exploratory runs as preliminary. Use synthetic adapters for repeated actions with external effects.

Use a fixed query set against 500 app/command entries, then repeat with 100,000 indexed paths when file search ships. Use 64 KiB local UTF-8 files for previews. Measure cold core startup, initial indexing, uncached reads and simultaneous provider load separately.

**Separate startup costs.** Measure pure CLI calculation without contacting the desktop. For `dwight search term --json`, include process launch, connection setup, peer verification, policy, ranking, output and exit against a warm resident app. Report first execution after install or update separately.

**Trace a keystroke.** Use queries with known local matches. Record input commit, routing, core submission, result publication, render wake, GPU submission and presentation using a monotonic clock. Distribute edits across the refresh interval and include edits just after vsync. Count catalog searches, plugin queries and child starts per revision. Keep query text and result contents out of traces. Report catalog and triggered latencies separately.

**Phase 0: compare local matching strategies.** Run the same 500-entry fixture on a real Mac with catalog matching in the edit handler and on the bounded worker pool. Include filtering, ranking and in-memory history in both. Keep calculator work and I/O off the input thread. Replay `term` with `Enter` at 0, 5, 10 and 25 ms after the final edit, with pending activation disabled. Repeat during refresh. Report input-to-presentation latency, missed frames, presses requiring a second keypress and wrong launches. Any stale activation fails. Keep workers unless inline matching improves response without delaying input or missing frame targets. Recheck with larger catalogs before extending that choice.

**If [service extraction](ARCHITECTURE.md#when-to-extract-a-service) becomes necessary:** Compare the embedded app with a separate worker receiving queries over local RPC. Hold renderer, ranking code, history and edit timings fixed. Compare presentation latency, cold startup, aggregate RSS, idle wakeups and recovery after killing the worker or app. Repeat under simultaneous external search. This comparison is outside the Phase 0 gate.

The RPC and ranking budgets help locate delays. Measure end-to-end percentiles directly; adding stage percentiles cannot predict them. Only a result for the latest revision counts. A cached shell can satisfy the opening target but cannot satisfy a search target. If presentation timing is unavailable, mark it unmeasured. Count timeouts, lost input and stale frames as failures.

### Responsiveness under load

Run each case separately against the same idle baseline. Report absolute P95, change from baseline, missed frames and failures. The opening and local Root Search targets still apply during refreshes, provider delays and index replacement. Measure cold startup and full rebuild duration separately.

| Case | Procedure | Required observation |
|---|---|---|
| Delayed session | Delay `session.open` by 250 ms and type `term` immediately after the shortcut. | Opening stays within budget. The focused field receives all four characters once. Report first results separately from warm search. |
| Slow launch | Submit immediately and delay completion by five seconds. Reopen Dwight before delivering success or failure. | One dispatch, dismissal within budget, no false timeout and no change to the reopened palette. Measure OS submission and actual startup separately. |
| Unresponsive foreground app | In 1a assert zero window inspections. From 1b stall inspection for two seconds. Open Dwight, type, dismiss and reopen over a different window. | Opening and typing stay within budget. After 250 ms the target stays unresolved. No late result enables Paste, moves the palette or redirects placement. |
| Busy adapter | Saturate preview delivery and compute workers, then cancel a read and issue a permitted Copy using a test adapter. | Input and cancellation progress. Record adapter queue delay and action completion independently. Withhold the Copy acknowledgement: at the default 2 s deadline return `outcome_unknown` without replay. |
| Many registered commands | Register 1, 10 and 100 private search commands. Type `term` with 40 ms between edits, then pause for one second. Repeat with a miss. | One local lookup per committed edit. Zero plugin queries, backend reads or child starts, even after the pause. Record P95 for each registry size. |
| Full rescan | File Search rebuilds 100,000 paths while querying its previous generation. Inject creates, deletes and renames before handoff. | Filename search stays within budget and the core catalog gains zero path entries. Compare the replacement with a clean walk after writes stop. Record peak RSS while both generations exist and settled RSS after readers finish. |
| Warm restart | Quit, change files, reopen the portable index and search before reconciliation finishes. | Report time to first verified page and time to reconciliation separately. No deleted or excluded names appear. |
| Exclusive routing | Submit `fs 2+2`, then `term`. Deliver the file page late and add a new matching app. Repeat with a disabled prefix, a timeout and an empty file result. | One filename request when authorized, zero calculator calls. No secondary search on failure. The local list and highlight stay fixed; the new app appears on the next search. Revocation still removes affected rows immediately. |
| Rapid navigation | Move every 15 ms across 64 KiB text previews while another provider responds late, then stop. | Selection tracks input locally. Only the final stable selection triggers a lazy fetch. Measure from that selection, including dwell. |

Use the [test adapters](ARCHITECTURE.md#shared-code-and-native-adapters) for repeatable correctness checks. Measure latency on real desktop builds with the same workloads. Record the fixture revision, query set, history state and sample count so a regression can be reproduced.

## Acceptance tests

Pin fonts, locale, scale, fixture data and animation clock for headless tree and image comparisons. On real desktops, verify shortcut registration, focus restoration, IME input, screen-reader announcements and reduced motion. Include these cases in automated acceptance tests:

| Scenario | Expected result |
|---|---|
| Reopen after viewing clipboard history; leave all live sources unchanged | First frame contains no prior private content. An unchanged refresh schedules no extra frame. |
| Type before session creation, dismiss, then receive the late open reply | Discard the draft and close the abandoned session. No text or action reaches a later session. |
| Compare optimized and exhaustive ranking with a fixed clock, catalog and history | Result order and tie-breaks match, including Unicode queries. `dwight explain` accounts for the order without changing it. |
| Choose one app repeatedly for `ter`, then disable and clear history | Affinity changes only eligible matches. Disabling restores unpersonalized order. Clearing survives restart. MCP results never change from this learning. |
| Revoke a root during a rescan or overflow the watcher queue | No revoked rows or previews survive. Never publish an incomplete generation. Unaffected searches continue. |
| Type `term` then `Enter` before local results arrive | Phase 1a requires a fresh keypress. From 1b, launch the eligible top local match once within the pending window. Further typing, expiry or a destructive match cancels it. |
| Activate Terminal twice before submission; lose focus on launch | One dispatch. The UI suppresses repeats; a concurrent action in the session returns `busy`. Only confirmed success can train ranking, once. A late callback cannot close a new view. |
| Press `Shift+Enter` on an app or calculation in 1a | No activation, clipboard write or misleading hint. In 1b verify Reveal selects the installed bundle and Paste requires a verified target. |
| Run the [arithmetic vectors](plugins/CALCULATOR.md#phase-1a-arithmetic) in 1a and repeat on the CLI after Quit | Hero, copied text, plain output and serialized JSON digits agree. Errors leave the clipboard untouched. |
| Refresh rates after publishing a calculator result; separately update only a running indicator | Reject the changed copy target. The unchanged launch target remains eligible. |
| Place the caret inside `term`, then press `Ctrl+J` and `Ctrl+K` with search or results focused under each Vim setting | Move down one result and back up. Preserve focus, text and caret. Issue no new query. |
| Type `j` with results focused under each setting | Off inserts `j` in search. Results only and Modal move down without issuing a query. |
| In Modal, type `hjkl`, press `Esc`, `j`, `gg`, `G`, then `/` | Keep `hjkl` intact, move through the loaded results and return to the saved caret in Insert. |
| Press `Esc` during IME composition or in the Action Panel | Only the active surface handles the key. Preserve the underlying mode and query. |
| Press `l` on a folder, then on a leaf in Normal | Enter the folder once. The leaf stays selected without executing an action. |
| Commit `120`, `120 +`, then `120 + 18%` | Zero Calculator calls for the number alone. Exactly one Calculator query and zero catalog lookups per subsequent edit. The hint cannot be copied. Copying `141.6` requires an acknowledged host operation. Headless calculation makes no clipboard call. |
| An unapproved provider registers a trigger or updates its manifest | No query text or execution until approval. Revocation also invalidates outstanding grants and tokens. |
| Cancel a slow preview during a concurrent invocation | The invocation and its host reply complete. Late preview content cannot replace the selection. |
| Switch to Miller, type during the transition and receive a duplicate effect | Apply buffered input once. Show the latest local snapshot and ignore stale updates from the old view. |
| Request five confirmations on one adapter from independent callers | One visible, three waiting, fifth returns `busy`. Expire at 60 s or an earlier parent deadline. `timeout` executes nothing. |
| Cancel a requester or revoke a grant, then deliver approval | Zero handler invocations and zero OS changes. A fresh request needs its own approval. |
| Try a CLI challenge on a different connection, with changed arguments or after consumption | No dispatch. An unchanged, live challenge on its original connection authorizes exactly one invocation. |
| Grant File Search a protected root while headless consent is off, then enable consent and revoke it during a lookup | No protected results or counts escape before approval or after revocation, including through cached Root Search. |
| Disable App Launcher during a catalog refresh, then deliver the old batch after re-enabling it | No stale apps or actions return. Calculator still answers. Only a fresh publication can restore app rows. |
| Request `action.execute` or `session.open` over the control socket | Refuse both. No external caller can create a palette session or act as the local UI. |
| Request a desktop-only command through `ui.open` or attach an action to an activation request | Reject the request before showing the view or dispatching work. Apply the same checks to CLI startup arguments. |
| Stop Dwight and request MCP calculation, CLI arithmetic and CLI currency conversion | Only CLI arithmetic succeeds. The other requests return `service_unavailable`. With Dwight running but no cached rates, conversion returns `rates_unavailable`. |
| Lose the UI during confirmation or the connection after a mutation | Fail closed before approval; report an unknown outcome after uncertain execution. Never replay a mutation. |
| Run the CLI without a display, session bus or running app | Pure calculation succeeds. Indexed file search returns `service_unavailable`; `dwight ui open` returns `ui_unavailable`. No implicit launch. |
| From 1b hide the palette, search and launch via CLI, quit Dwight and repeat | The hidden app serves the warm catalog and submits exactly one authorized launch. After quit both requests fail with `service_unavailable`. Only one owner writes history after relaunch. |
| Disable the control listener in a test build, then type `term` and copy a calculation | Both interactive flows work. No edit, preview, confirmation or clipboard request needs a control connection. |
| Start Wayland without a shortcut portal, or revoke the binding | Manual launch still works. The UI shows the actual binding or setup instructions. |
| Lose paste support while a result is highlighted | Invalidate pending activation. Copy remains available when authorized and requires explicit selection. |
| Copy excluded text, pause capture, then revoke access | Excluded and paused writes never appear. Revocation clears all entries and pins. |
| Stage a move, resolve a conflict and replace the source during confirmation | No replacement moves or existing file is overwritten. Report each entry separately. Reopening never replays a move. |
| Search at root, then type in GIF Picker with an approved provider | No provider request until explicit submission. Revoking approval cancels reads, removes previews and prevents export. |
| Close the target window before choosing Left Half | No other window moves. A new invocation captures a fresh target. |
| Cancel a snippet prompt, then reuse the snippet | Clipboard stays untouched. The new prompt starts empty. |
| Supply `a&b` to the [example Quicklink](DESKTOP.md#quicklinks) | Preview shows `q=a%26b` on the saved host. Only Open launches a browser. |
| Stop a chat stream, start a new chat and receive an old chunk | Discard the chunk. No automatic retry or previous messages reach the new chat. |

## Platform qualification

Run shared Rust and SDK tests on macOS and Linux from Phase 0. Exercise the same host-operation contracts with fake adapters for success, missing support, revoked consent and service loss. Before declaring Linux desktop support, test GNOME Wayland, KDE Plasma Wayland and an X11 session separately. Record distribution, architecture, desktop/compositor and portal versions. Publish each capability as supported, limited, unsupported or untested, including manual alternatives. A successful headless build alone does not qualify a desktop.
