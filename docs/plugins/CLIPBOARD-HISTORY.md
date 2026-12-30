# Clipboard History

[Plugin specs](README.md) · Planned · `@builtin/clipboard-history` · [Product summary](../DESKTOP.md#clipboard-history)

**Recover a tracking number.** You copied it, then copied a delivery address over it.
With capture already on, open **Clipboard History**, type part of the number and inspect the match.
Press `Enter` to copy the whole number again. Pin it if you’ll need it later in this desktop session.

## What survives closing the palette?

History is a list of up to **100 plain-text entries per graphical session**, including pins, capped at **256 KiB per entry** and **4 MiB total per session** so clipboard state stays well within the 8 MiB `MAX_FRAME_BYTES` IPC frame limit. Closing the palette releases the search and preview. Capture can continue while the palette is hidden. Pinning protects an entry from eviction until you unpin it; all pins expire with the buffer.

This is a [Phase 5](../ROADMAP.md#phase-5-utilities-and-platform-expansion) desktop feature. The proposed division of work is:

| Owner | Responsibility |
|---|---|
| `dwight-ui` | Observe permitted OS changes, keep the authoritative buffer in memory and apply updates to it. Own the original focus target, clipboard, filter draft, highlight and rendering. |
| `dwightd` | Bind the active view to the originating desktop. Own the committed filter, current results, preview, permission checks and confirmations. Route approved operations back to that UI over bidirectional [client RPC v1](../PROTOCOL.md). |
| Rust built-in | Implement `Plugin` directly inside `dwightd` using the [proposed SDK v2](../PLUGINS.md#commands-views-and-host-operations). Filter entries, build `preview` rows and handle actions. Call `ctx.host.call` for privileged work. There is no plugin subprocess or experimental SDK v1 host bridge. |

Desktop Root Search can find the enabled command. Keep entries, previews and filter text out of the root catalog, ranking history, logs and disk.
Exclude the command and its data from [CLI](../CLI.md) and [MCP](../MCP.md#default-access) discovery, search, resources and invocation. Even an authorized `dwight_clipboard_copy` grants no history access.

## Start, pause and stop capture

1. **Enable the plugin in desktop settings.** This makes setup available. Capture starts off. Explain that some apps leave sensitive text unmarked. Let the user exclude apps and request separate local `clipboard:monitor` consent. Copying [configuration](../CONFIGURATION.md#settings-and-local-data) to another machine transfers no approval.
2. **Copy in another app.** The [desktop bridge](../ARCHITECTURE.md#os-ownership) checks capture state and exclusions before retaining anything. Accept only the plain-text representation. Skip confidential or transient entries and Dwight’s temporary clipboard writes. If an exclusion cannot be enforced, suspend capture and explain which protection is unavailable.
3. **Copy the same text again.** Move the existing entry to the front, preserving its identity and pin. For new text at capacity, evict the oldest unpinned entry first. If all 100 are pinned, skip new text. A duplicate can still move to the front.
4. **Choose Pause Capture.** Stop adding entries; keep existing ones searchable. On resume, recheck consent and exclusions and accept only subsequent changes. Never import text copied during the pause.
5. **Disable capture, revoke consent or end the desktop session.** Stop observation and clear all entries, including pins. Invalidate affected rows, previews and pending actions. Discard late reads. These privacy controls must work even with the palette closed. [Clear Ranking History](../CONFIGURATION.md#settings-and-local-data) is independent.

![The desktop skips ineligible text and promotes duplicates. New entries can replace only unpinned entries when the buffer is full.](../images/plugin-capture.svg)

## Find and inspect an entry

1. **Open Clipboard History.** The UI saves the original focus target on palette open. After `initialize` and `session.open`, entering the command activates a new view. The daemon resolves `preview` and calls the built-in’s read-only `query` with `scope = "command"`.
2. **Type part of the text.** Each committed edit sends the full filter in `session.query` with a new revision. `ListClipboardEntries` (over reverse RPC `ui.clipboard_query`) requires both `clipboard:monitor` and an active Clipboard History view. Rather than transferring the entire buffer on every keystroke, `dwightd` pushes the filter query down to the originating desktop bridge, which filters in memory and returns bounded metadata/snippet rows; full entry text is fetched only on lazy preview or Copy/Paste. The plugin builds stable keys, short row labels, pin status and available actions. Distinguish an empty buffer, no matches, paused capture and a failed read.
3. **Move with `↑` / `↓`.** Highlight locally. Show the selected plain text alongside the results. At [narrow widths](../../design/dwight-ui-design.md#52-responsive-collapse), focus results and press `Space` for Quick Preview. For lazy previews, `preview.fetch` after 25 ms invokes `preview` with an item- and revision-bound token. Accept only ordered chunks for the current selection.
4. **Keep browsing as entries change.** Refresh the active query when the buffer changes. Apply [ordered patches](../PROTOCOL.md#session-state-and-streaming) by key, preserving the user’s selection across reordering. On a gap, suspend actions and fetch `session.snapshot`. If the selected entry disappears, clear its preview and highlight the nearest remaining row without running it.

On dismissal, cancel unfinished reads and drop transient copies. The next opening starts with a [fresh first frame](../ARCHITECTURE.md#opening-the-palette), even if the buffer still contains entries.

## Manage the list

Open Actions with `Mod+.`. For item actions (`Pin` / `Unpin`, `Delete`, `Copy`, `Paste`), `action.execute` identifies the session, view, revision, stable item key, item generation and declared action; for view-wide and empty-view actions (`Clear All`, `Pause Capture`), `action.execute` uses a view-level target (`view_generation`). `dwightd` [revalidates the target](../PROTOCOL.md#action-validation-and-errors) before calling `execute`. Never queue `Enter` for this plugin or substitute a new row for a stale selection.

| Choice | Result after host approval |
|---|---|
| Pin / Unpin | `UpdateClipboardEntry` changes eviction protection for the selected entry. Show the new state after acknowledgement. |
| Delete | Remove the selected entry only. Close its preview. The system clipboard stays unchanged. |
| Clear All | Clear the entire buffer, including entries hidden by the filter. If any are pinned, require a fresh host confirmation naming the consequence, with **Cancel** focused. `Escape` leaves everything intact. Capture can continue. |

History changes require `clipboard:monitor` and the active dedicated view. They confer no clipboard write permission.
Keep destructive choices last, with [no default accelerator](../PALETTE.md#keyboard-shortcuts). Recheck the affected entries at commit; a changed target needs fresh approval.

**Open contract:** [Host operations](../PLUGINS.md#typed-host-operations) name the query and update calls. The exact update arguments, whole-buffer confirmation scope and bridge notifications for capture state and buffer changes still need definition. Background observation belongs to the UI; it cannot use a plugin call outside a live handler.

## Copy or paste

- **`Enter` → Copy.** Resolve the selected full text, even when the row is truncated. `execute` requests `CopyText { text }` with `clipboard:write`. Wait for the originating UI’s acknowledgement before reporting success or dismissing. A denied write keeps the entry visible while history access remains valid.
- **Actions → Paste.** Require `os:paste`. For `Paste { text }`, the UI must [restore and verify the window captured on open](../PALETTE.md#focus-recovery-and-accessibility) before sending input. Temporary clipboard use also requires `clipboard:read` and `clipboard:write`. Preserve supported formats and restore only if nothing has replaced Dwight’s write. Never paste elsewhere or automatically copy on failure.
- **Unavailable desktop support.** Check [operations independently](../ARCHITECTURE.md#operation-availability). A desktop without monitoring may still support explicit Copy in Dwight. If the compositor cannot restore the target, omit Paste and offer authorized Copy. Qualify macOS first, then Wayland and X11 separately; Windows is planned.
- **Interruption.** Offer retry for safe reads. If the bridge disappears before dispatch, report `ui_unavailable`. If a mutation may already have run, report `outcome_unknown` and ask the user to verify. Reconnect with a fresh session; never replay a write, paste or deletion.

## Performance

Proposed targets using the [shared budgets](../PERFORMANCE.md#latency-and-resource-targets) and [benchmark protocol](../PERFORMANCE.md#benchmark-protocol).
Run each case at least 100 times with a warm UI and daemon, isolated fixture data and a fixed clock for entry ordering.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Reopen after inspecting a full buffer | Shortcut event to first visible, input-ready frame without prior content | < 30 ms |
| Filter 100 distinct 1 KiB entries; ten contain `parcel` | Daemon receives decoded list from test bridge → filtered snapshot ready for serialization, excluding bridge and rendering time | < 5 ms |
| Same filter in the active view, warm local bridge | UI commits `parcel` to first presented frame with current matches, including RPC | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| Select a 64 KiB lazy text entry | Stable selection to first readable frame, including dwell, fetch and draw | < 75 ms |

During rapid copies, move selection every 15 ms, then stop. Only the final stable selection should fetch a lazy preview. Measure OS notification delay and Copy/Paste acknowledgement separately from filtering and presentation; a fast dispatch does not establish success.

## Acceptance cases

Run with [test adapters and real desktops](../PERFORMANCE.md#acceptance-tests).

- Enable setup without consent, then grant it and copy excluded, confidential, transient and ordinary text. Only the ordinary text appears. Lose source identification with exclusions active: capture suspends visibly.
- Pin the oldest entry, fill the buffer and copy new text. The second oldest disappears. Pin all 100, copy a new value and then a duplicate. Only the order changes.
- Filter out a pin and cancel Clear All. All entries remain. Confirm a fresh request and verify that the buffer is empty and the OS clipboard unchanged.
- Pause, copy, resume and revoke while a preview is pending. No paused text, late preview or pin survives. A second graphical session cannot read the first session’s entries.
- Close the original window before Paste. No window receives input. During a separate temporary paste, replace the clipboard externally; Dwight leaves the newer contents intact.
