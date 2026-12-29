# Phase 5: Add utilities and qualify more desktops

**Prerequisites:** The negotiated UI and host interfaces from Phases 2–3 and MCP controls from Phase 4. Use the [utility definitions](../../spec.md#55-built-in-micro-utilities) and [desktop test requirements](../../spec.md#8-performance-budgets--non-functional-targets).

## Deliver utilities independently

| Module | Keyboard flow | OS and policy boundary |
|---|---|---|
| Calendar | Open agenda, inspect an event, join its meeting or copy a link. An optional empty-query widget shows the next event. | The UI owns native consent. Local ICS and remote calendars require separate grants. Restrict results to approved calendars. |
| Contacts | Search by name, open a card, choose an address or copy a field. | Ask for OS consent explicitly. Require separate approval for live root queries. Filter fields before returning data. |
| Emoji and symbols | Open the grid, move between cells, type to filter, paste or copy. | Keep selection local. Restore and verify the original target before paste; offer Copy when the target is unavailable. |

1. Add negotiated grid, tab and widget support with accessible labels, logical traversal and reduced motion. Provide a usable list when the client lacks an optional feature.
2. Build each module against the public SDK. Give each a disable switch. Use synthetic fixtures for recurring events, time zones, missing links, duplicate names, multi-codepoint emoji and changing focus.
3. Exercise each integration with consent granted, denied and revoked while visible. Clear stale data on revocation. Verify that enabling a module alone exposes no new MCP tools or resources.

## Desktop qualification

Start with Phase 0 observations. Keep the primary macOS behavior as a reference and test each additional platform independently.

- **Windows:** Verify per-user pipe access, single launch, shortcut registration, DPI changes, foreground activation and clipboard restoration.
- **Linux:** Record compositor and desktop versions. Test Wayland portal consent, remapping and unsupported behavior separately from X11. Keep manual launch available.
- **Every platform:** Repeat the warm and cold measurements, keyboard-only navigation, screen-reader checks, multi-monitor positioning and focus handoff. Verify that declining an OS grant never disables unrelated commands.

Record each OS/version, capability, reproduction steps and result as supported, limited, unsupported or untested. Publish limitations before declaring platform support.
