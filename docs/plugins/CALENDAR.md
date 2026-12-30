# Calendar

[Plugin specs](README.md) · Planned · `@builtin/calendar` · [Product summary](../UTILITIES.md#calendar)

Your design review starts in eight minutes. Open the palette, check the countdown and press `Enter` on the meeting to join. If you need the room number instead, open **My Schedule** and inspect the invitation.

## Where events come from

The agenda, event detail and optional Root Search widget are views of the same permitted events. The calendar service owns invitations and changes. Dwight reads them; opening an event hands editing back to a calendar app.

- `plugins/calendar` is a planned [Phase 5](../ROADMAP.md#phase-5-utilities-and-platform-expansion) Rust built-in linked into `dwightd`. The daemon calls its proposed [SDK v2 `Plugin` handlers](../PLUGINS.md#commands-views-and-host-operations) directly. The experimental v1 stdio example is a separate deployment path.
- `dwightd` owns grants, source access, committed queries, layout, navigation, item identities and preview data. The plugin groups scoped records, extracts links and returns declarative `View` snapshots. Privileged work goes through `ctx.host.call` under the live request's grants, deadline and cancellation token.
- `dwight-ui` renders those snapshots in Rune and owns draft text, focus, highlight and scroll. It also executes authorized native calendar and clipboard requests over its bidirectional connection. [Client RPC v1](../PROTOCOL.md#connection-and-initialization) is versioned independently of the SDK.

## Choose what Dwight can read

Enable the desired sources and grant access to each. Show initial OS consent only during an explicit user flow. Opening an empty palette, refreshing a widget or invoking a command from a script must never trigger that prompt.

![Native calendar, local ICS and remote feeds require separate permissions. Only permitted events contribute to the agenda, widget or headless result.](../images/plugin-calendar.svg)

| Source | Read path and limits |
|---|---|
| Native calendars | `ReadCalendar` requires `os:calendar:read`. The daemon asks the authorized `dwight-ui` bridge for scoped records. Use EventKit on macOS; probe native services separately on Linux and Windows. |
| Local ICS | `dwightd` uses `dwight-os` with `fs:read` for the permitted file. Resolve the actual path before applying scope. A file grant confers no remote access. |
| Remote ICS or CalDAV | `dwightd` handles the configured integration with `network:calendar`. Keep feeds usable independently of native calendar support. A feed grant cannot open a meeting or fetch arbitrary URLs from notes. |

**Open contract:** The [host operation table](../PLUGINS.md#typed-host-operations) defines `ReadCalendar` with the OS grant. It does not specify typed local and remote feed calls, arguments, credentials, refresh policy or result limits. Define those before shipping feed support. Keep credentials out of [shared configuration](../CONFIGURATION.md#settings-and-local-data).

## Browse My Schedule

1. **Open My Schedule.** From an initialized palette session, `session.push` activates the command. `dwightd` resolves the layout and calls read-only `query` with `scope = "command"`. Return a `list` by default, grouped into Today, Tomorrow and Upcoming. Show time, title and available context such as room, calendar and meeting service.
2. **Narrow the agenda.** Type `review`. Each committed edit sends the full text in `session.query` with a new revision. If date and calendar filters are negotiated, changing one also starts a revision. Apply filters within the permitted sources. Preserve usable rows if another source fails; show which read needs attention.
3. **Inspect an occurrence.** Use `Ctrl+J` / `Ctrl+K` to move and `Mod+L` to cycle `list`, `preview` and `compact`. `session.set_layout` requeries with the same text and preserves the selected key when possible. In `preview`, show notes, attendees, status and meeting link alongside the list.
4. **Move to a different event.** Inline details render immediately. For lazy detail, after 25 ms the UI sends `preview.fetch`; the daemon calls `preview` with an item- and revision-scoped token. Cancel the previous read and accept ordered chunks only for the current selection and request. `Mod+[` returns to the previous view.

Use stable keys that distinguish occurrences, even for two meetings with the same title. A reorder keeps the key; changing the meeting target or copy value increments the item generation.

**Open contract:** Agree on time zones and day boundaries, recurrence exceptions, all-day events and eligibility for “next” across the agenda, widget and headless reads.

## Join or copy from the agenda

Recognize Zoom, Meet, Teams, Webex and configured linear-time regular expressions (Rust `regex`, preventing ReDoS) in the invitation. Restrict extracted conference links to an explicit URL scheme allowlist (`https:` by default; reject `file:`, `javascript:`, `ssh:` and other unapproved schemes) and display the resolved host and URL before opening. Treat matches as candidate links. Reading or highlighting an event never follows a link. **Proposed:** If multiple distinct links match, require an explicit choice before joining or copying. With no usable link, omit both link actions.

Select an event and press `Enter` for **Join Meeting** when offered, or `Mod+.` for the [Action Panel](../PALETTE.md#keyboard-shortcuts). `action.execute` identifies the session, view, revision, item key, generation and declared action. `dwightd` rechecks the displayed target, grants and availability before calling `execute`.

| Choice | Host work after validation |
|---|---|
| Join Meeting | `Open { target }` on the selected conference link requires `os:open` and permission for that target. Report handoff separately from focus. Dwight cannot verify attendance. |
| Open in Calendar | Use `Open` with the same grant checks for an event the calendar app can address. Omit the action if the source lacks a supported target. |
| Copy Meeting Link | `CopyText { text }` writes the selected link through the originating UI with `clipboard:write`. The [agenda example](../PALETTE.md#list) shows `Shift+Enter` when this is the secondary action. |
| Copy Summary | Use `CopyText` for the selected event's permitted summary. The exact text format remains open. No clipboard read or paste is needed. |

Wait for acknowledgement before reporting success. `dwightd` validates any `ActionOutcome` effects and delivers them once via `session.effects`. Keep the agenda usable on failure. After opening another target, [dismiss without reclaiming focus](../PALETTE.md#focus-recovery-and-accessibility).

## Join from Root Search

1. **Enable the widget.** On empty [Root Search](../SEARCH.md#ranking-and-fallback-actions), draw a fresh first frame without prior event data. Refresh the next upcoming event after that frame under current grants. Widget support requires negotiation; use a labeled row where supported or offer My Schedule. The widget request shape remains open.
2. **Check the countdown.** `dwightd` merges the result into the active view and sends widget changes via `view.patch`. An unchanged refresh must not redraw. Typing supersedes the empty query; discard late widget replies. Enabling this card gives Calendar no stream of typed root queries.
3. **Press `Enter` on the current joinable event.** Use the same validated Join path. Never queue [pending Enter](../PALETTE.md#fast-typing-and-activation) for Calendar. If the event changes under the highlight, cancel activation and require a fresh selection.

## Read from a terminal or agent

- **CLI:** `dwight run calendar:today --json` requests today's agenda; `dwight run calendar:next --json` requests the next event. Only the [CLI](../CLI.md#command-and-action-ids) expands these to `@builtin/calendar:today` and `@builtin/calendar:next`.
- **MCP:** `dwight_calendar_agenda` and `dwight://calendar/today` are off by default. Grant the tool and resource independently, with underlying read access and selected `[mcp]` `calendar_ids`. An empty list grants none. Apply [MCP policy](../MCP.md#authorization-and-confirmation) before fan-out and to search, widgets, counts, details and follow-up actions.
- **Dispatch:** Invokable commands use `command.invoke` → `invoke` with validated input and `ActionOutcome.data`. MCP command publication also requires `expose_to_mcp = true`. The agenda tool's exact command mapping and response schemas remain open. No interactive session, implicit UI launch, join or clipboard write. CLI errors go to stderr with nonzero exit.

## Failure and recovery

- Distinguish an empty agenda from [missing support, permission, bridge or service](../ARCHITECTURE.md#operation-availability). A native read without a connected bridge returns `ui_unavailable`; missing consent returns `permission_denied`. Offer settings or retry for safe reads. Never switch desktops or substitute a different calendar.
- On revocation, remove affected events and widget content, invalidate preview tokens and cancel pending work. Recheck scope on completion. Exclude event data, paths, query text and previews from default logs and personal ranking history.
- Follow [session recovery](../PROTOCOL.md#session-state-and-streaming): pause actions on a sequence gap and fetch `session.snapshot`. On disconnect, reopen and repeat only the current safe read. An interrupted handoff or copy with uncertain completion returns `outcome_unknown`; never replay it.

## Performance

Proposed targets, unmeasured. Use the [shared benchmark protocol](../PERFORMANCE.md#benchmark-protocol) and [latency targets](../PERFORMANCE.md#latency-and-resource-targets). Run 100 warm iterations per case on a named release build and 60 Hz desktop. Fix the clock at 10:22 local time. Use an in-process fixture with 1,000 occurrences across four authorized calendars, 20 matching `review` and the next meeting at 10:30.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Filter the agenda to `review` | Daemon receives `session.query` → first filtered snapshot containing matches ready to serialize, including queueing and a fixture read | < 15 ms |
| Show the next meeting on empty Root Search | UI receives `session.open` snapshot with widget pending → first presented frame with the current countdown | < 75 ms |
| Inspect 64 KiB of lazy text notes | Stable highlight → first readable presented frame of notes, including 25 ms dwell, RPC and drawing | < 75 ms |

Record real EventKit access, ICS parsing, network sync, OS handoff and cold reads separately. [Delay the widget by 500 ms](../PERFORMANCE.md#responsiveness-under-load) and type `term`: warm open must still meet P95 < 30 ms, local matches must present within the shared P95 targets (< 35 ms at 60 Hz, < 25 ms at 120 Hz), and the late event must stay hidden.

## Acceptance cases

Use [controlled adapters](../ARCHITECTURE.md#shared-code-and-native-adapters) alongside the [shared checks](../PERFORMANCE.md#acceptance-tests).

- Give two occurrences the same title and different links. Change the selected link between keydown and dispatch. Reject the old generation; observe zero `Open` calls.
- Deny `os:open` with copying allowed. Copy the meeting link once, then inspect an event without a link. No browser opens and neither link action appears on the second event.
- Disconnect the native bridge during an agenda read with local ICS enabled. Keep permitted file results and show the native failure. A native-only CLI request fails without starting the UI.
- Grant only the MCP resource for one calendar. Verify the tool stays unavailable and other calendars contribute no counts or details. Revoke during a refresh; no late event reaches the caller.
