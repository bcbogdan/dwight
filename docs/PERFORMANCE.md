# Performance and verification

[Dwight docs](README.md) · Targets and planned tests

These are initial engineering targets. [Phase 0](ROADMAP.md#phase-0-rune-and-platform-feasibility) establishes reference measurements; record any target changes with the workload and rationale.

## Latency and resource targets

| Metric | Initial target | Measurement |
|---|---|---|
| Warm overlay open | P95 < 30 ms | OS shortcut event to first visible, input-ready frame with warm daemon and UI |
| Root search: submission | P95 < 12 ms | Committed input to GPU submission of the first frame containing current matches, excluding loading placeholders |
| Root search: presentation | P95 < 35 ms at 60 Hz; < 25 ms at 120 Hz | Same input event to actual presentation of that frame, including compositor and refresh delay |
| Scrolling and layout changes | Native display refresh rate | Report missed frames and P95 frame time at 60 Hz and 120 Hz where supported (16.7 ms and 8.3 ms frame intervals) |
| Lazy text/code preview | P95 < 75 ms | Stable selection to first readable frame, including the 25 ms dwell, RPC, decoding and drawing |
| `dwight calc "32% of 540"` | P95 < 20 ms | Launch a fresh CLI process against a warm daemon; measure through result output and process exit |
| Idle footprint | Establish baseline before setting limits | Report daemon, UI and plugin RSS separately, plus GPU memory, idle CPU and wakeups after 60 seconds idle |

## Benchmark protocol

Use release builds on a named reference machine. Record CPU, GPU, RAM, OS, display refresh rate, scale, Rune revision, enabled plugins and index sizes. Run at least 100 measured iterations per latency case after warm-up; report P50, P95 and failures separately per platform and refresh rate. Use a fixed query set against 500 app/command entries, then repeat with 100,000 indexed paths when file search ships. Use 64 KiB local UTF-8 files for previews. Measure cold daemon startup, initial indexing, uncached reads and simultaneous provider load separately.

Measure both search intervals from the same monotonic timestamp using queries with known local matches. Record time to complete results separately. If presentation timing is unavailable, report it as unmeasured; a frame submission timestamp cannot stand in for presentation.

## Acceptance tests

Pin fonts, locale, scale, fixture data and animation clock for headless tree and image comparisons. On real desktops, verify shortcut registration, focus restoration, IME input, screen-reader announcements and reduced motion. Include these cases in automated acceptance tests:

| Scenario | Expected result |
|---|---|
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
