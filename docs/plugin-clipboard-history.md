# Clipboard History

[Dwight docs](README.md) · [Plugin SDK](plugins.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Planned · `@builtin/clipboard-history`

Clipboard History finds plain text you copied earlier in the current desktop login, so you can inspect it and copy or paste it again. This doc covers what is captured, how long it is kept and what you can do with an entry.

**Recover a tracking number.** You copied it, then copied a delivery address over it.
With capture already on, open **Clipboard History**, type part of the number and inspect the match.
Press `Enter` to copy the whole number again. Pin it if you’ll need it later in this desktop session.

| At a glance | |
|---|---|
| Layout | `preview` by default: results beside the selected text |
| Entry actions | Copy (`Enter`), Paste, Pin, Unpin, Delete |
| View actions | Pause Capture, Clear All |
| Capture | Off by default. Plain text only. Needs separate `clipboard:monitor` consent in the desktop app. |
| Other capabilities | `clipboard:write` for Copy; `os:paste` for Paste, plus `clipboard:read` and `clipboard:write` when it uses the clipboard temporarily |
| Retention | In memory, per graphical session. Never written to disk. |
| Access | Dedicated desktop view only. A [desktop-only command](protocol.md#desktop-only-commands). |

## What survives closing the palette?

Keep up to **100 plain-text entries per graphical session**, including pins, capped at **256 KiB per entry** and **4 MiB total** in UTF-8. Closing the palette releases the search and preview. Capture can continue while the palette is hidden. Pinning protects an entry from eviction until you unpin it; all pins expire with the buffer.

This is a desktop feature. The proposed division of work is:

| Owner | Responsibility |
|---|---|
| `dwight-ui` | Observe permitted OS changes through the originating desktop adapter. Own the original focus target, clipboard, filter draft, layout, highlight and rendering. |
| `dwight-core` | Own the session, private action bindings, permission checks and confirmations. Dispatch approved operations through the [local desktop adapter](core.md#desktop-adapters). |
| Linked Rust plugin | Subscribe to permitted changes via an [injected service](plugins.md#typed-host-operations). Own each desktop's in-memory buffer, deduplication, eviction, pinning, filtering and preview data. |

Desktop Root Search can find the enabled command. Keep entries, previews and filter text out of the root catalog, ranking history, logs and disk.

Exclude the command and its data from [CLI](cli.md) and [MCP](mcp.md#default-access) discovery, search, resources and invocation. Even an authorized `dwight_clipboard_copy` grants no history access.

## Start, pause and stop capture

1. **Enable the plugin in desktop settings.** This makes setup available. Capture starts off. Explain that some apps leave sensitive text unmarked. Let the user exclude apps and request separate local `clipboard:monitor` consent. Copying [configuration](configuration.md#settings-and-local-data) to another machine transfers no approval.
2. **Copy in another app.** The [desktop adapter](architecture.md#os-ownership) checks capture state and exclusions before passing eligible plain text to the plugin's in-memory buffer. Skip confidential or transient entries and Dwight’s temporary clipboard writes. If an exclusion cannot be enforced, suspend capture and explain which protection is unavailable.
3. **Copy the same text again.** Move the existing entry to the front, preserving its identity and pin. For new text, check whether it can fit within both limits while keeping all pins. If it can, evict the oldest unpinned entries as needed. Otherwise skip it without changing the buffer.
4. **Choose Pause Capture.** Stop adding entries; keep existing ones searchable. On resume, recheck consent and exclusions and accept only subsequent changes. Never import text copied during the pause.
5. **Disable capture, revoke consent or end the desktop session.** Stop observation and clear all entries, including pins. Invalidate affected rows, previews and pending actions. Discard late reads. These privacy controls must work even with the palette closed. [Clear Ranking History](configuration.md#settings-and-local-data) is independent.

![The desktop skips ineligible text. The plugin promotes duplicates and evicts only unpinned entries when the buffer is full.](images/plugin-capture.svg)

## Find and inspect an entry

1. **Open Clipboard History.** Record the original focus identity only when [available without blocking](ui.md#focus-recovery-and-accessibility). Enter the view immediately, using `preview` by default.
2. **Type part of the text.** Call `Session::query` with the full committed filter. Require `clipboard:monitor` and an active Clipboard History view. Filter in memory off the input thread. Return ordered `Rows` with short excerpts as bounded labels, metadata, stable keys, pin badges and permitted actions. Expose full entries only for preview, Copy or Paste. Distinguish an empty buffer, no matches, paused capture and a failed read.
3. **Move with `↑` / `↓`.** Highlight locally. Show the selected plain text alongside the results. At [narrow widths](../design/dwight-ui-design.md#52-responsive-collapse), focus results and press `Space` for Quick Preview. Request missing text once the selection has settled for the [preview dwell](ui.md#preview). Accept one bounded preview only for the current request, selection, version and grants.
4. **Keep browsing as entries change.** Refresh the active query with a fresh `RequestStamp` when the buffer changes. Publish [whole snapshots](core.md#sessions-and-snapshots) and bindings together, preserving selection by key across reordering. If the selected entry disappears, clear its preview and highlight the nearest remaining row without running it.

On dismissal, cancel unfinished reads and drop transient copies. The next opening starts with a [fresh first frame](architecture.md#opening-the-palette), even if the buffer still contains entries.

## Manage the list

Open Actions with `Mod+.`. `Session::activate` selects an entry action by identity. **Clear All** and **Pause Capture** apply to the view, even with no matches. The core [revalidates the binding](core.md#action-validation-and-errors) before the plugin's `run` changes history. Never queue `Enter` or substitute a new row for a stale selection.

| Choice | Result after host approval |
|---|---|
| Pin / Unpin | Change eviction protection for the selected entry. Show the new state after acknowledgement. |
| Delete | Remove the selected entry only. Close its preview. The system clipboard stays unchanged. |
| Clear All | Clear the entire buffer, including entries hidden by the filter. If any are pinned, require desktop confirmation before dispatch, with **Cancel** focused. Show the total and pinned counts. `Escape` leaves everything intact. Capture can continue. |

History changes require `clipboard:monitor` and the active dedicated view. They confer no clipboard write permission.

Keep destructive choices last, with [no default accelerator](ui.md#keyboard-shortcuts). Recheck the affected entries at commit; a changed target needs fresh approval.

Bind Clear All to the whole buffer's version, independent of the filter. Serialize new copies, pin changes and revocation with the plugin's final version check and [commit permit](core.md#commit-at-most-once) immediately before clearing. A changed buffer invalidates pending approval. Background observation stays with the desktop adapter.

## Copy or paste

Bind the exact text privately by immutable, versioned reference to the entry in this desktop's buffer. Avoid duplicating large entries in bindings. Recheck `clipboard:monitor` and reject a missing or changed entry with `stale_view` before writing.

- **`Enter` → Copy.** Bind `Copy(text)` directly to the full text, even when the label is truncated. Require `clipboard:write`. Wait for the originating UI’s acknowledgement before reporting success or dismissing the current palette. A denied write keeps the entry visible while history access remains valid.
- **Actions → Paste.** Require `os:paste`. The UI must [restore and verify the window captured on open](ui.md#focus-recovery-and-accessibility) before sending the selected text. Temporary clipboard use also requires `clipboard:read` and `clipboard:write`. Preserve supported formats and restore only if nothing has replaced Dwight’s write. Never paste elsewhere or automatically copy on failure.
- **Unavailable desktop support.** Check [operations independently](core.md#operation-availability). A desktop without monitoring may still support explicit Copy in Dwight. If the compositor cannot restore the target, omit Paste and offer authorized Copy. Qualify macOS first, then Wayland and X11 separately; Windows is planned.
- **Interruption.** Offer retry for safe reads. If the desktop is lost before dispatch, report `ui_unavailable`. If a mutation may already have run, report `outcome_unknown` and ask the user to verify. Never replay a write, paste or deletion.

## Glossary

**Capture**:
Opt-in monitoring of eligible plain text copied on this desktop, even while the palette is closed. Enabling the plugin alone leaves capture off.

**App exclusion**:
A choice to omit copies from a particular application. Capture is suspended if Dwight cannot enforce that exclusion.

**Entry**:
One retained piece of plain text. Copying identical text again brings the same entry to the front, preserving its pin.

**History buffer**:
The temporary collection of entries for one graphical login, separate from the current system clipboard. Closing the palette keeps it; disabling capture, withdrawing consent or ending the desktop session clears it.

**Entry pin**:
Protection against removal to make room for a newer entry, set with Pin and cleared with Unpin. Entry pins expire with the buffer. This differs from the UI's [highlight pin](ui.md#glossary), which only keeps the highlight on a chosen row while results reorder. In this doc, “pin” means an entry pin.

**Pause Capture**:
A break in collection that leaves existing entries searchable. Copies made during the pause stay out of history after capture resumes.

**Clear All**:
Removal of the entire history buffer, including entries hidden by the current filter and, after confirmation, pins. The system clipboard stays unchanged and capture can continue.

Also used here:

- [Session](core.md#glossary): one opening of the palette. A *graphical* or *desktop* session is the whole login, which is how long the history buffer can last.
- [Action binding, stale selection, commit, confirmation, capability and unknown outcome](core.md#glossary): a binding here holds a versioned reference to one entry, or to the whole buffer for Clear All.
- [Highlight, preview and paste target](ui.md#glossary), and [desktop-only command](protocol.md#glossary).

## Performance

These are proposed, unmeasured targets. Follow the [benchmark protocol](performance.md#benchmark-protocol).
Use a warm desktop app, isolated fixture data and a fixed clock for entry ordering.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Filter 100 distinct 1 KiB entries; ten contain `parcel` | Plugin receives filter → bounded matching rows ready for display, excluding drawing | < 5 ms |
| Same filter in the active view | UI commits `parcel` to first presented frame with current matches | Meets the [presentation target](ui.md#performance) |
| Reopen after inspecting a full buffer | Shortcut event to first visible, input-ready frame without prior content | Meets the [warm open target](ui.md#performance) |
| Select a 64 KiB lazy text entry | Stable selection to first readable frame, including dwell, fetch and draw | Meets the [lazy text preview target](ui.md#performance) |

During rapid copies, move selection every 15 ms, then stop. Only the final stable selection should fetch a lazy preview.

Measure OS notification delay and Copy/Paste acknowledgement separately from filtering and presentation; a fast dispatch does not establish success.

On macOS, compare idle wakeups with capture off, active and paused. If polling is needed, record its interval, missed changes and privacy prompts on each supported OS. Stop polling on pause, revocation and session end. Keep capture unavailable if background reads would repeatedly request consent.

## Testing

Run with [test adapters and real desktops](core.md#testing).

- **Consent and eligibility.** Enable setup without consent, then grant it and copy excluded, confidential, transient and ordinary text. Only the ordinary text appears. Lose source identification with exclusions active: capture suspends visibly.
- **Eviction.** Pin the oldest entry, fill the buffer and copy new text. The second oldest disappears. Pin all 100, copy a new value and then a duplicate. Only the order changes.
- **Clear All.** Filter out a pin and cancel Clear All. All entries remain. Copy new text during a second prompt and verify the stale approval clears nothing. Confirm a fresh request and verify that the buffer is empty and the OS clipboard unchanged.
- **Pause and revoke.** Copy excluded text, pause, copy again, resume and revoke while a preview is pending. Excluded and paused text never appears. Revocation clears all entries and pins, and no late preview survives. A second graphical session cannot read the first session’s entries.
- **Private first frame.** Reopen the palette after viewing Clipboard History, leaving all live sources unchanged. The first frame contains no prior private content. An unchanged refresh schedules no extra frame.
- **Paste target.** Close the original window before Paste. No window receives input. During a separate temporary paste, replace the clipboard externally; Dwight leaves the newer contents intact.
