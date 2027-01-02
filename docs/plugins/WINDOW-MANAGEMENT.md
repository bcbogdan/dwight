# Window Management

[Plugin specs](README.md) · [Plugin terms](window-management/domain.md) · Planned · `@builtin/window-management` · [Product summary](../DESKTOP.md#window-management)

Put your editor beside a browser. With the editor active, open Dwight, type `Left Half` and check the app, window and display in the subtitle. Press `Enter`. Later, focus that editor window again and choose Restore to bring it back to its previous size and position.

## Which window moves?

One invocation operates on the window active **before Dwight took focus**. Two windows with the same title are different targets. Selecting a result changes the placement, never the target. To choose another window, dismiss Dwight, focus that window and start again.

- **`dwight-ui`** owns foreground capture, native handles, display information and focus restoration. Its desktop adapter resolves the target and applies bounds in the originating graphical session. Native handles stay in the adapter.
- **`dwight-core`** owns the interactive session, permitted commands, ranked rows and action bindings. It dispatches approved operations directly to the [local desktop adapter](../ARCHITECTURE.md#os-ownership).
- **`plugins/window-management`** is a linked plugin that supplies placement choices, computes proposed bounds and keeps restore points. Its [injected window services](../PLUGINS.md#typed-host-operations) run under the request's effective grants, available operations, deadline and cancellation token.

This is a **desktop-only** feature. Exclude commands, targets, titles, display details and results from [CLI](../CLI.md) and [MCP](../MCP.md#default-access) discovery, search, previews, resources and invocation. Opening the palette with `dwight ui open` does not give the caller a placement action.

## Find the window and choose a placement

1. **Open Dwight.** Record the original foreground identity without blocking. `open_session` constructs a fresh local session synchronously. Resolve the window reference and inspect it asynchronously after the first frame. If the adapter cannot prove it is the original window, withhold placement. Never reuse a previous session's reference.
2. **Search for `Left Half`.** The UI keeps draft text and selection local and calls `Session::query` with committed text. The core matches static placement titles in the desktop [Root Search catalog](../SEARCH.md#root-search). A title match alone cannot move anything.
3. **Check the subtitle.** With `os:windows:read`, the host can use the original window inspection from step 1 to label the matching row with the app, window and display. Typing never queries the plugin or starts another inspection. If the adapter cannot identify the original window, explain how to select it again. Never use Dwight itself or whichever window happens to be foreground now.
4. **Choose a current result.** [Press `Enter`](../PALETTE.md#fast-typing-and-activation) once the placement is available to run its primary action. `Mod+.` opens the Action Panel for the highlighted item. `Escape` follows the usual [palette rules](../PALETTE.md#keyboard-shortcuts) without committing a move.

[`GetWindowTarget`](../PLUGINS.md#typed-host-operations) supplies an opaque reference, permitted labels, usable area and placement support. Keep the target session-local and window titles and geometry out of the static index and [ranking history](../SEARCH.md#learning-from-selections). Keep placements inactive until verified. For the originating session only, publish the verified subtitle and initial binding together in a whole snapshot, preserving row order. Require a fresh press. If a bound target changes, withdraw the action until a fresh search.

## Apply the selected bounds

![The adapter verifies the original window and display before moving anything. A successful move saves the previous bounds. Failure preserves the previous restore point.](../images/plugin-placement.svg)

1. **Activate the row.** `Session::activate` selects the exact displayed placement by identity. The core checks the private binding. A change of target, display or action value invalidates it. Reordering alone does not.
2. **Authorize the move.** The plugin's `run` computes bounds for the chosen placement and requests `PlaceWindow`. Require both `os:windows:read` and `os:windows:manage`. The core checks the live request, operation, target, arguments, current support and grants. Read permission alone allows inspection only.
3. **Verify the destination.** Off the session/invalidation lock, the adapter verifies the same window and display, including any chosen destination display. Then serialize invalidation with the brief zero-I/O in-memory commit checks (live binding, target check, grants, desktop, availability and deadline) and [permit consumption](../CORE-DATA-MODEL.md#commit-at-most-once), releasing the lock before applying bounds. If either target disappears, cancel and ask the user to select again. Never redirect a pending move to the remaining monitor.
4. **Apply once.** Use logical coordinates within the display's usable area. Account for scale, docks, panels, menu bars and the window's minimum size. The adapter returns the applied bounds or an error. The plugin saves the previous bounds only after a successful change.
5. **Finish.** Settle the operation once after acknowledgement. Apply [feedback or dismissal](../PROTOCOL.md#action-effects-and-navigation) only to the current palette. If dismissed, [restore focus](../PALETTE.md#focus-recovery-and-accessibility) where possible unless the user switched apps. A refusal leaves the palette usable.

### Placement choices

| Choose | Expected behavior |
|---|---|
| Left Half or another half | Split the usable rectangle along the selected axis. Anchor the result to the chosen edge. |
| Top Right or another quarter | Split both axes and anchor to the chosen corner. Use the display's logical origin, including negative offsets. |
| Center | Center the window within the usable area, preserving its size when it fits. |
| Maximize | Fill the usable area. Keep system-reserved space clear. |
| Next Display | Identify the destination before executing. Recompute bounds in that display's logical coordinates and fit them to its usable area. Omit the move when there is no other display. |
| Restore | Look up this window's bounds from just before its last successful change. Apply them subject to current display limits. |

For example, on a display with usable origin `(100, 24)` and size `1440 × 900`, Left Half starts at `(100, 24)` and measures `720 × 900`. Top Right starts at `(820, 24)` and measures `720 × 450`. A scale factor of two does not double those logical sizes.

**Proposed edge behavior:** If a minimum size makes an exact tile impossible, explain the constraint and leave the window unchanged. The shared requirements leave rounding, display ordering and the position preserved across a display move open. Show the chosen display before committing a move.

## Restore after moving or unplugging a display

1. **Focus the same window and reopen Dwight.** Capture a fresh reference and repeat the read and manage checks. Restore can only use bounds associated with that exact window. A newly opened window with the same title has no claim on the old bounds.
2. **Choose Restore.** If the saved display has already gone away, clamp the saved rectangle to a remaining usable display. Verify the current target and resolved destination again at execution. If that destination disappears after selection, cancel the stale request.
3. **Check the result.** Report the applied bounds. A refused, cancelled or ineffective move must not overwrite the last useful restore point. With no saved bounds, leave Restore unavailable.

**Proposed storage:** Keep one previous rectangle and its display per live window in plugin memory across palette openings. Key it by a desktop-scoped identity the adapter can verify across captures. Discard entries when the window closes or the graphical session ends. A restore point grants no authority; obtain a fresh window reference for each move. The retention policy and behavior of consecutive Restore actions still need agreement.

## Use a shortcut

1. **Assign a placement shortcut.** Register it through the host's [binding rules](../PALETTE.md#opening-the-palette). Reject conflicts in overlapping contexts. Show only the granted binding; keep palette search available if registration fails.
2. **Press it while the intended window is active.** Capture a fresh target before any focus change. Apply the same inspection, authorization, revalidation and acknowledgement rules as for a selected row. A shortcut grants no authority to manage windows.
3. **Recover from a failed capture.** Explain the failure and let the user refocus the target and try again. Never queue a placement for the next window to gain focus.

The shortcut dispatch contract is open. One proposal is for the desktop to open a scoped interactive session, resolve the registered choice against its current target and dispatch that validated action. No headless command or new public RPC is specified.

## Platform limits and recovery

- **macOS first:** Explain Accessibility consent before requesting it in an explicit flow. If declined, keep the target unchanged and offer settings guidance. Check full-screen Spaces and multiple displays separately.
- **Linux next:** Probe the actual [Wayland or X11 connection](../ARCHITECTURE.md#desktop-integrations). Wayland shortcut portal approval says nothing about compositor placement rights. On X11 check what the window manager permits. Omit unsupported placements. Windows remains a separate future target.
- **Failure:** Distinguish [unsupported operations, denied consent and service loss](../ARCHITECTURE.md#operation-availability). Invalidate affected rows on revocation. Cancel obsolete reads and discard late replies. Before a move commits, honor cancellation. After a lost mutation reply report [`outcome_unknown`](../PROTOCOL.md#action-validation-and-errors), let the user inspect the window and never replay the move after restart.

## Performance

Proposed targets only. Use the [shared budgets](../PERFORMANCE.md#latency-and-resource-targets) and [benchmark protocol](../PERFORMANCE.md#benchmark-protocol): warm desktop app, 500 catalog entries, two displays at 1× and 2× and a fixed editor window. Reset its bounds between trials. Use an immediate test adapter for subtitle presentation.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Open over the editor on a real desktop | OS shortcut event → first visible input-ready frame, including nonblocking identity capture, independent of inspection | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| Search `Left Half` with target already verified | Final input commit → first presented frame with current row and verified subtitle | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| Activate Left Half or Restore | Core receives `Session::activate` → authorized dispatch to the adapter, excluding desktop work | < 5 ms |
| Report an applied placement, 60 Hz, overlay remains open | Core receives adapter acknowledgement → first presented frame with success feedback | < 35 ms |

Record adapter dispatch to OS acknowledgement and first visible window movement separately on each desktop. Delay target inspection by 250 ms, dismiss and reopen over another window. Opening must retain its budget and the late subtitle must never appear.

## Acceptance cases

Run with a fake adapter and repeat focus, scale and permission checks on [qualified desktops](../PERFORMANCE.md#platform-qualification).

| Scenario | Expected result |
|---|---|
| Close the editor after searching; another editor has the same title | [No other window moves](../PERFORMANCE.md#acceptance-tests). A new invocation captures a fresh target. |
| Grant read only, then try the row and a shortcut | Neither path applies bounds. No shortcut bypasses the denial. |
| Tile on the example display, then move to a differently scaled display | Logical bounds match the example; the destination avoids reserved space. |
| Remove the selected destination before Next Display executes | The move is cancelled. No restore point is replaced. |
| Successfully move, disconnect the old monitor, then reopen and Restore | The saved rectangle fits the remaining usable area on the same window. |
| Revoke placement support while a row is highlighted; lose a reply on a later authorized run | Stale activation fails. The uncertain move is never replayed. |
| Search from CLI and MCP with broad grants | No placement commands, window metadata, results or follow-up actions are exposed. |
