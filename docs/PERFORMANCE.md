# Performance and verification

[Dwight docs](README.md) · Targets and planned tests

These are proposed budgets. No desktop results have been measured yet. [Phase 0](ROADMAP.md#phase-0-rune-and-platform-feasibility) establishes reference measurements; record any target changes with the workload and rationale.

## Latency and resource targets

| Metric | Initial target | Measurement |
|---|---|---|
| Warm overlay open | P95 < 30 ms | OS shortcut event to first visible, input-ready frame with warm daemon and UI |
| Warm local RPC | P95 < 2 ms | Round trip on an established connection using a benchmark-only echo with 1 KiB of JSON each way, including framing, encoding and decoding |
| App and command ranking | P95 < 5 ms | Daemon receives a decoded query to local catalog results ready for serialization, including queueing, policy and ranking over 500 entries |
| Root search: submission | P95 < 12 ms | Committed input to GPU submission of the first frame containing current matches, excluding loading placeholders |
| Root search: presentation | P95 < 35 ms at 60 Hz; < 25 ms at 120 Hz | Same input event to actual presentation of that frame, including compositor and refresh delay |
| Indexed filename search | P95 < 50 ms | Committed edit in File Search to first presented matching filename from 100,000 indexed paths, excluding content search and preview |
| Scrolling and layout changes | Native display refresh rate | Report missed frames and P95 frame time at 60 Hz and 120 Hz where supported (16.7 ms and 8.3 ms frame intervals) |
| Lazy text/code preview | P95 < 75 ms | Stable selection to first readable frame, including the 25 ms dwell, RPC, decoding and drawing |
| `dwight calc "32% of 540"` | P95 < 20 ms | Launch a fresh synchronous CLI process (`UnixStream` / blocking I/O, no `tokio` runtime startup) against a warm daemon; measure through result output and process exit |
| Hidden palette | Zero frames during 60 seconds of idle time | After dismissal and animation completion, leave the desktop undisturbed. Record wakeups, CPU, GPU memory and per-process RSS as baselines |

## Plugin budgets

These are proposed P95 limits for warm runs. Each link opens the plugin's full workload, timing boundaries and failure checks. The table highlights one measurement per plugin so a slow operation can be traced to the right part of Dwight.

| Plugin | Workload | Timed interval | Proposed P95 |
|---|---|---|---|
| [App Launcher](plugins/APP-LAUNCHER.md#performance) | `term`, 500 apps and commands | Decoded query to ranked results ready to serialize | < 5 ms |
| [Calculator](plugins/CALCULATOR.md#performance) | `32% of 540` in Root Search | Decoded query to answer ready to serialize | < 5 ms |
| [File Search](plugins/FILE-SEARCH.md#performance) | 100,000 indexed paths | Committed edit to first presented matching filename | < 50 ms |
| [System Commands](plugins/SYSTEM-COMMANDS.md#performance) | Commit one level in a 32-app mixer | Decoded action to authorized OS adapter dispatch | < 5 ms |
| [Window Management](plugins/WINDOW-MANAGEMENT.md#performance) | Left Half or Restore, two displays | Decoded action to authorized desktop bridge dispatch | < 5 ms |
| [Calendar](plugins/CALENDAR.md#performance) | `review`, 1,000 occurrences | Decoded query to filtered agenda ready to serialize | < 15 ms |
| [Contacts](plugins/CONTACTS.md#performance) | `Alex`, 10,000 contacts | Decoded query to matching contacts ready to serialize | < 20 ms |
| [Emoji and symbols](plugins/EMOJI-PICKER.md#performance) | First 20 matches in the picker | Decoded query to results ready to serialize | < 10 ms |
| [Clipboard History](plugins/CLIPBOARD-HISTORY.md#performance) | Filter 100 entries of 1 KiB each | Decoded entry list to filtered results ready to serialize | < 5 ms |
| [Snippets](plugins/SNIPPETS.md#performance) | Fill one field used 20 times | Committed input to presented expansion | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| [Quicklinks](plugins/QUICKLINKS.md#performance) | Resolve `a&b` in a URL query value | Decoded submission to validated URL ready to serialize | < 2 ms |
| [AI Chat](plugins/AI-CHAT.md#performance) | Stop a streaming reply | Stop activation to request invalidation in `dwightd` | < 5 ms |
| [Hello example](plugins/HELLO.md#performance) | `HOL`, preview, choose over v1 stdio | Start encoding query to decoded action outcome | < 3 ms |

**Separate dispatch from completion.** A fast handoff can still leave the user waiting. Record adapter acknowledgement, observed focus, provider time to first token and other external delays separately where applicable. Measure confirmations from approval onward and report time in the prompt separately. For intervals spanning processes, use a shared monotonic timebase or report the spans separately. Never subtract timestamps from unrelated clocks.

**Exercise failure paths.** Use synthetic contacts, messages and clipboard data. Simulate destructive actions and remote model calls with isolated adapters. Record the fixture and delay profile alongside results. Recheck responsiveness with a slow adapter, revoked access and a newer request in flight. A stale result, leaked value or duplicate action fails the scenario regardless of timing.

## Benchmark protocol

Use release builds on a named reference machine. Record CPU, GPU, RAM, OS, display refresh rate, scale, Rune revision, enabled plugins and index sizes. Run at least 100 measured iterations per latency case after warm-up; report P50, P95 and failures separately per platform and refresh rate. Use a fixed query set against 500 app/command entries, then repeat with 100,000 indexed paths when file search ships. Use 64 KiB local UTF-8 files for previews. Measure cold daemon startup, initial indexing, uncached reads and simultaneous provider load separately.

**Trace a keystroke.** Use queries with known local matches. From one monotonic start in the UI, record input commit, request send, first current result received, GPU submission and presentation. Correlate daemon queueing, matching and serialization durations by request ID. Keep query text and result contents out of traces. Report `local_complete` and final provider completion separately.

The RPC and ranking budgets help locate delays. Measure end-to-end percentiles directly; adding stage percentiles cannot predict them. Only a result for the latest revision counts. A cached shell can satisfy the opening target but cannot satisfy a search target. If presentation timing is unavailable, mark it unmeasured. Count timeouts, lost input and stale frames as failures.

### Responsiveness under load

Run each case separately against the same idle baseline. Report absolute P95, change from baseline, missed frames and failures. The opening and local Root Search targets still apply during refreshes, provider delays and index replacement. Measure cold startup and full rebuild duration separately.

| Case | Procedure | Required observation |
|---|---|---|
| Delayed session | Delay `session.open` by 250 ms and type `term` immediately after the shortcut. | Opening stays within budget. The focused field receives all four characters once. Report first results separately from warm search. |
| Slow providers | Delay a widget refresh by 500 ms. Configure eight eligible providers to respond after their deadlines. Type `term` with 40 ms between edits, then pause. | Only `term` reaches live providers. Local matches and `local_complete` arrive independently. Repeat with fast providers to check [dispatch and row limits](SEARCH.md#scheduling-live-providers). |
| Full rescan | Rebuild 100,000 paths while searching the published generation. Inject creates, deletes and renames before handoff. | Filename search stays within budget. Compare the replacement with a clean walk after writes stop. Record peak RSS while both generations exist and settled RSS after readers finish. |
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
| Type `term` then `Enter` before local results arrive | Launch the eligible top local match once within the pending window. Further typing, expiry or a destructive match cancels it. |
| Place the caret inside `term`, then press `Ctrl+J` and `Ctrl+K` with search or results focused under each Vim setting | Move down one result and back up. Preserve focus, text and caret. Issue no new query. |
| Type `j` with results focused under each setting | Off inserts `j` in search. Results only and Modal move down without issuing a query. |
| In Modal, type `hjkl`, press `Esc`, `j`, `gg`, `G`, then `/` | Keep `hjkl` intact, move through the loaded results and return to the saved caret in Insert. |
| Press `Esc` during IME composition or in the Action Panel | Only the active surface handles the key. Preserve the underlying mode and query. |
| Press `l` on a folder, then on a leaf in Normal | Enter the folder once. The leaf stays selected without executing an action. |
| `32% of 540` yields a hero while a plugin returns late | Keep the exact answer; copying requires an acknowledged host operation. Headless calculation makes no clipboard call. |
| An unapproved provider registers a trigger or updates its manifest | No query text or execution until approval. Revocation also invalidates outstanding grants and tokens. |
| Cancel a slow preview during a concurrent invocation | The invocation and its host reply complete. Late preview content cannot replace the selection. |
| Switch to Miller, type during the transition and receive a duplicate effect | Requery the new activation with parent data and buffered input exactly once. Recover a missing event by snapshot. |
| Lose the UI during confirmation or the connection after a mutation | Fail closed before approval; report an unknown outcome after uncertain execution. Never replay a mutation. |
| Run the CLI on Linux without a display or session bus | Local calculation and permitted file reads work. A desktop-only request returns `ui_unavailable`. |
| Start Wayland without a shortcut portal, or revoke the binding | Manual launch still works. The UI shows the actual binding or setup instructions. |
| Lose paste support while a result is highlighted | Invalidate pending activation. Copy remains available when authorized and requires explicit selection. |
| Copy excluded text, pause capture, then revoke access | Excluded and paused writes never appear. Revocation clears all entries and pins. |
| Close the target window before choosing Left Half | No other window moves. A new invocation captures a fresh target. |
| Cancel a snippet prompt, then reuse the snippet | Clipboard stays untouched. The new prompt starts empty. |
| Supply `a&b` to the [example Quicklink](DESKTOP.md#quicklinks) | Preview shows `q=a%26b` on the saved host. Only Open launches a browser. |
| Stop a chat stream, start a new chat and receive an old chunk | Discard the chunk. No automatic retry or previous messages reach the new chat. |

## Platform qualification

Run shared Rust and SDK tests on macOS and Linux from Phase 0. Exercise the same host-operation contracts with fake adapters for success, missing support, revoked consent and service loss. Before declaring Linux desktop support, test GNOME Wayland, KDE Plasma Wayland and an X11 session separately. Record distribution, architecture, desktop/compositor and portal versions. Publish each capability as supported, limited, unsupported or untested, including manual alternatives. A successful headless build alone does not qualify a desktop.
