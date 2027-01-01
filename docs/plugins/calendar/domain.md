# Calendar

The [Calendar spec](../CALENDAR.md) covers reading a schedule and opening a meeting. See [Dwight terminology](../../domain.md) for how access differs between the desktop, CLI and MCP.

## Language

**Calendar source**:
An approved place to read events, such as a native calendar, a local calendar file or a remote feed. Approval for one source does not extend to the others.

**Occurrence**:
One scheduled instance of an event. This week's design review and next week's can have identical titles and different meeting links.

**Agenda**:
The list of permitted occurrences in My Schedule, grouped by Today, Tomorrow and Upcoming. The event details can include a room, attendees and invitation notes.

**Root Search widget**:
An optional countdown to an upcoming event when the search field is empty. Enabling it gives Calendar no access to the text the user types afterward.

**Meeting link**:
A conference address recognized in an invitation and permitted for use. An event with a room but no usable link can still appear in the agenda.

**Join Meeting**:
A request to open the selected conference link, separate from opening the event in a calendar app. A successful handoff says nothing about whether the user attended.
