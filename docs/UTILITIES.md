# System commands and everyday utilities

[Dwight docs](README.md) · Planned

Change a setting, join a meeting, insert a symbol or find a contact from the palette. The daemon checks the [permissions needed for each action](README.md#permissions). See [MCP access](MCP.md#default-access) for agent restrictions.

## System Commands

Type `volume 40` to change the volume or use `> ` to search only system commands.

`plugins/system-commands` — `@builtin/system-commands` · [Plugin spec](plugins/SYSTEM-COMMANDS.md)

- **Default Layout:** `compact` (inline in Root Search); `list` for interactive hubs (Audio Mixer, Bluetooth Devices, Power Menu).
- **Supported Layouts:** `compact`, `list`, `preview`
- **Capabilities:** `system:power`, `system:audio`, `system:display`, `system:storage`, `system:network`, `fs:trash` (emptying trash).
- **Command Groups:**
  - **Power & Session:** Lock Screen, Sleep, Sleep Display, Screen Saver, Log Out, Restart, Shut Down, Hibernate _(confirmation required for destructive actions)_.
  - **Audio & Media:** Play/Pause, Next/Previous Track, Mute/Unmute, Set Volume (`volume 40`), Switch Audio Output/Input, Per-App Volume Mixer (`list` layout with interactive sliders where OS-supported).
  - **Display & Appearance:** Dark/Light Mode toggle, Do Not Disturb, Display Brightness, Night Shift.
  - **Maintenance & Connectivity:** Empty Trash (confirmed), Toggle Hidden Files, Eject Volumes, Toggle Wi-Fi/Bluetooth, Connect Paired Bluetooth Device.
- **CLI / MCP:** `dwight run system-commands:dark-mode toggle` · opt-in `dwight_system_command` (destructive power commands blocked in MCP by default).

## Calendar

Open My Schedule or join the next meeting from a [Root Search widget](SEARCH.md#ranking-and-fallback-actions).

`plugins/calendar` — `@builtin/calendar` · [Plugin spec](plugins/CALENDAR.md)

- **Default Layout:** `list` (agenda grouped by Today / Tomorrow / Upcoming); `preview` shows full event notes, attendees, status, and meeting link.
- **Supported Layouts:** `list`, `preview`, `compact`
- **Capabilities:** `os:calendar:read`, `os:open`, `clipboard:write`, `fs:read` (local ICS), `network:calendar` (remote ICS/CalDAV).
- **Features:** Native OS calendar bridge (EventKit on macOS, ICS/CalDAV cross-platform), automatic conference link extraction (Zoom, Meet, Teams, Webex, custom regex), and optional **Root Search Widget** showing the next upcoming event with one-keystroke join.
- **Actions:** Join Meeting (`Enter`), Open in Calendar, Copy Meeting Link, Copy Summary.
- **CLI / MCP:** `dwight run calendar:today --json` · `dwight_calendar_agenda` + resource `dwight://calendar/today`.

## Emoji and symbols

Find a character by name or shortcode and [paste it into the original window](PALETTE.md#focus-recovery-and-accessibility).

`plugins/emoji-picker` — `@builtin/emoji-picker` · [Plugin spec](plugins/EMOJI-PICKER.md)

- **Default Layout:** `grid` (category tabs + dense tile matrix + footer inspection bar showing enlarged glyph, Unicode name, codepoint, and shortcode).
- **Supported Layouts:** `grid`, `list`, `compact`
- **Capabilities:** `clipboard:read`, `clipboard:write`, `os:paste`.
- **Features:** Fuzzy search across Unicode names, CLDR keywords, shortcodes (`:rocket:`), math/arrow/currency symbols, skin tone preference, and frequently used pinning.
- **Actions:** Paste into Active App (`Enter`), Copy Character (`Shift+Enter`), Copy Shortcode, Copy Codepoint, Pin Favorite.

## Contacts

Search for a person and choose which field to copy. [Live Root Search](SEARCH.md#root-search) requires permission before sending text to Contacts.

`plugins/contacts` — `@builtin/contacts` · [Plugin spec](plugins/CONTACTS.md)

- **Default Layout:** `preview` (left: searchable contact list; right: structured contact card with avatar/initials, organization, phone numbers, emails, addresses, quick actions).
- **Supported Layouts:** `preview`, `list`, `compact`
- **Capabilities:** `os:contacts:read`, `clipboard:write`, `os:open`.
- **Root Search Integration:** Surfaces matching contacts inline in `compact` Root Search; `Enter` opens the contact card in `preview` (or copies primary email if configured).
- **Actions:** Copy Email, Copy Phone, Compose Email (`mailto:`), Call/Message, Open in Native Contacts App.
- **CLI / MCP:** `dwight run contacts:search "Alex" --json` · `dwight_contacts_search`.
