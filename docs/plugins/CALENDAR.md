# Calendar

[Plugin specs](README.md) · [Plugin terms](calendar/domain.md) · Planned · `@builtin/calendar` · [Product summary](../UTILITIES.md#calendar)

Your design review starts in eight minutes. Open the palette, check the countdown and press `Enter` on the meeting to join. If you need the room number instead, open **My Schedule** and inspect the invitation.

## Where events come from

The agenda, event detail and optional Root Search widget are views of the same permitted events. The calendar service owns invitations and changes. Dwight reads them; opening an event hands editing back to a calendar app.

- `plugins/calendar` is a planned [Phase 5](../ROADMAP.md#phase-5-utilities-and-platform-expansion) Rust built-in registered with `dwight-core`. It owns source refresh, feed parsing, event grouping, link extraction and preview data. It returns ordered `Rows` using the shared [view and action model](../PLUGINS.md#commands-views-and-host-operations).
- `dwight-core` owns the session, grants and private action bindings. It injects scoped services and checks each source read, cached result, Open and Copy under the live request's grants, deadline and cancellation token.
- `dwight-ui` renders snapshots in Rune and owns layout, draft text, focus, highlight and scroll. Its [local adapters](../ARCHITECTURE.md#os-ownership) handle approved calendar and clipboard requests.

## Choose what Dwight can read

Enable the desired sources and grant access to each. Show initial OS consent only during an explicit user flow. Opening an empty palette, refreshing a widget or invoking a command from a script must never trigger that prompt.

![Native calendar, local ICS and remote feeds require separate permissions. Only permitted events contribute to the agenda, widget or headless result.](../images/plugin-calendar.svg)

| Source | Read path and limits |
|---|---|
| Native calendars | `ReadCalendar` requires `os:calendar:read`. The core asks the authorized `dwight-ui` adapter for scoped records. Use EventKit on macOS; probe native services separately on Linux and Windows. |
| Local ICS | Use the scoped file service backed by `dwight-os` with `fs:read` for the permitted file. Resolve the actual path before applying scope. A file grant confers no remote access. |
| Remote ICS or CalDAV | Use the configured feed service with `network:calendar`. Keep feeds usable independently of native calendar support. A feed grant cannot open a meeting or fetch arbitrary URLs from notes. |

**Open contract:** The [internal service](../PLUGINS.md#typed-host-operations) checks the OS grant for `ReadCalendar`. Define separate local and remote feed requests, credentials, refresh policy and result limits before shipping feed support. Keep credentials out of [shared configuration](../CONFIGURATION.md#settings-and-local-data).

## Browse My Schedule

1. **Open My Schedule.** Enter the view immediately and load the agenda asynchronously. Default to `list`, grouped into Today, Tomorrow and Upcoming. Show time, title and available context such as room, calendar and meeting service.
2. **Narrow the agenda.** Type `review`. Call `Session::query` with the full text and validated date and calendar filters on each committed change. Apply filters within the permitted sources. Preserve usable rows if another source fails; show which read needs attention.
3. **Inspect an occurrence.** Use `Ctrl+J` / `Ctrl+K` to move and `Mod+L` to cycle `list`, `preview` and `compact` locally, preserving text and selection. In `preview`, show notes, attendees, status and meeting link alongside the list.
4. **Move to a different event.** Inline details render immediately. For missing details, request `preview` after 25 ms. Cancel the previous read and accept one bounded preview only for the current request, occurrence and version. `Mod+[` returns to the previous view.

Use stable keys that distinguish occurrences, even for two meetings with the same title. A reorder keeps the key; changing the meeting target or copy value invalidates the old binding.

**Open contract:** Agree on time zones and day boundaries, recurrence exceptions, all-day events and eligibility for “next” across the agenda, widget and headless reads.

## Join or copy from the agenda

Recognize Zoom, Meet, Teams, Webex and configured linear-time regular expressions (Rust `regex`, preventing ReDoS) in the invitation. Restrict extracted conference links to an explicit URL scheme allowlist (`https:` by default; reject `file:`, `javascript:`, `ssh:` and other unapproved schemes) and display the resolved host and URL before opening. Treat matches as candidate links. Reading or highlighting an event never follows a link. **Proposed:** If multiple distinct links match, require an explicit choice before joining or copying. With no usable link, omit both link actions.

Select an event and press `Enter` for **Join Meeting** when offered, or `Mod+.` for the [Action Panel](../PALETTE.md#keyboard-shortcuts). `Session::activate` selects the exact displayed action by identity. The core rechecks the bound occurrence, target, grants and availability at commit and performs the effect directly.

| Choice | Host work after validation |
|---|---|
| Join Meeting | `Open(target)` on the selected conference link requires `os:open` and permission for that target. Report handoff separately from focus. Dwight cannot verify attendance. |
| Open in Calendar | Use `Open(target)` with the same grant checks for an event the calendar app can address. Omit the action if the source lacks a supported target. |
| Copy Meeting Link | `Copy(text)` writes the selected link through the originating UI with `clipboard:write`. The [agenda example](../PALETTE.md#list) shows `Shift+Enter` when this is the secondary action. |
| Copy Summary | Bind `Copy(text)` to the displayed, permitted summary with `clipboard:write`. The exact text format remains open. No clipboard read or paste is needed. |

Wait for acknowledgement before reporting success. Keep the agenda usable on failure. After opening another target, [dismiss only the current palette without reclaiming focus](../PALETTE.md#focus-recovery-and-accessibility).

## Join from Root Search

1. **Enable the widget.** On empty [Root Search](../SEARCH.md#ranking-and-fallback-actions), draw a fresh first frame without prior event data. Refresh the next upcoming event after that frame under current grants. Use a labeled row where supported or offer My Schedule.
2. **Check the countdown.** Give each new event read attempt a fresh `RequestStamp`. Publish the current event and binding together in a whole snapshot. Countdown-only updates keep the same stamp and binding. Skip redraws when nothing changes. Typing supersedes the empty state; discard late widget replies. Calendar receives no typed root queries.
3. **Press `Enter` on the current joinable event.** Use the same validated Join path. Require a [fresh press](../PALETTE.md#fast-typing-and-activation) once the event appears. If the event changes under the highlight, cancel activation and require a fresh selection.

## Read from a terminal or agent

Require mutually verified peers for all protected data. For native records covered by Dwight's OS consent, also require [headless consent](../CONFIGURATION.md#headless-consent) for `calendar` in the requesting context. Check `protected_files` separately for local feeds in protected folders.

- **CLI:** `dwight run calendar:today --json` requests today's agenda; `dwight run calendar:next --json` requests the next event. Only the [CLI](../CLI.md#command-and-action-ids) expands these to `@builtin/calendar:today` and `@builtin/calendar:next`.
- **MCP:** `dwight_calendar_agenda` and `dwight://calendar/today` are off by default. Grant the tool and resource independently, with underlying read access and selected `[mcp]` `calendar_ids`. An empty list grants none. Apply [MCP policy](../MCP.md#authorization-and-confirmation) before reading sources and returning counts, details or follow-up actions. `dwight_search` never queries calendars.
- **Dispatch:** Map these reads to fixed resident methods with validated inputs and bounded results. Expose only explicitly approved reads to MCP. No interactive session, implicit UI launch, join or clipboard write. CLI errors go to stderr with nonzero exit.

## Failure and recovery

- Distinguish an empty agenda from [missing support, permission, adapter or service](../ARCHITECTURE.md#operation-availability). A native read without an eligible desktop returns `ui_unavailable`; missing consent returns `permission_denied`. Offer settings or retry for safe reads. Never switch desktops or substitute a different calendar.
- On revocation, remove affected events and widget content, invalidate preview tokens and cancel pending work. Recheck scope on completion. Exclude event data, paths, query text and previews from default logs and personal ranking history.
- After switching views, reject [stale results](../PROTOCOL.md#session-state-and-streaming). An interrupted handoff or copy with uncertain completion returns `outcome_unknown`; never replay it.

## Performance

Proposed targets, unmeasured. Use the [shared benchmark protocol](../PERFORMANCE.md#benchmark-protocol) and [latency targets](../PERFORMANCE.md#latency-and-resource-targets) on a 60 Hz desktop. Fix the clock at 10:22 local time. Use an in-process fixture with 1,000 occurrences across four authorized calendars, 20 matching `review` and the next meeting at 10:30.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Filter the agenda to `review` | Core receives `Session::query` → first filtered snapshot containing matches ready for display, including queueing and a fixture read | < 15 ms |
| Show the next meeting on empty Root Search | `open_session` returns the fresh empty session → first presented frame with the current countdown | < 75 ms |
| Inspect 64 KiB of lazy text notes | Stable highlight → first readable presented frame of notes, including 25 ms dwell, loading and drawing | < 75 ms |

Record real EventKit access, ICS parsing, network sync, OS handoff and cold reads separately. [Delay the widget by 500 ms](../PERFORMANCE.md#responsiveness-under-load) and type `term`: warm open and local matches must each meet the shared P95 targets (< 35 ms at 60 Hz, < 25 ms at 120 Hz). The late event must stay hidden.

## Acceptance cases

Use [controlled adapters](../ARCHITECTURE.md#shared-code-and-native-adapters) alongside the [shared checks](../PERFORMANCE.md#acceptance-tests).

- Give two occurrences the same title and different links. Change the selected link between keydown and dispatch. Reject the old binding; observe zero `Open` calls.
- Deny `os:open` with copying allowed. Copy the meeting link once, then inspect an event without a link. No browser opens and neither link action appears on the second event.
- Stop the native calendar service during an agenda read with local ICS enabled. Keep permitted file results and show the native failure. A native-only CLI request fails without starting the UI.
- Grant only the MCP resource for one calendar. Verify the tool stays unavailable and other calendars contribute no counts or details. Revoke during a refresh; no late event reaches the caller.
