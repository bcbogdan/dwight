# Architecture and platform support

[Dwight docs](README.md) · Planned

The [palette](PALETTE.md), [CLI](CLI.md) and [MCP adapter](MCP.md) share one local daemon. `dwightd` owns indexing, ranking, plugin execution, policy and configuration. It authorizes each operation, then routes it to the process that owns the OS integration.

[Startup and recovery](#startup-and-recovery) · [Opening the palette](#opening-the-palette) · [OS ownership](#os-ownership) · [Cargo workspace](#cargo-workspace) · [Platform support](#platform-support)

## Three clients, one daemon

![The Rune palette, CLI and MCP adapter share one local daemon. It manages sessions, ranks results, checks grants and connects built-in plugins, custom Rust executables and OS adapters.](images/architecture.svg)

For example, the palette and CLI both send calculations to `dwightd`, which runs the same built-in calculator for each. The CLI can print the result without a desktop session. If the user chooses Copy in the palette, the daemon checks permission and sends the clipboard request back to that desktop client.

The daemon applies the caller's policy to discovery, queries, previews and execution. Commands declare which clients they support. Headless callers receive structured data or an explicit error if interaction is required.

The clients use the same [local RPC protocol](PROTOCOL.md). Alternative clients can use it too.

## Startup and recovery

- **Lifecycle:** When launch at login is enabled, the OS starts `dwightd` and a hidden `dwight-ui` in the user's graphical session. The UI registers the shortcut as soon as it starts. Otherwise launch Dwight manually; CLI and MCP calls can start the daemon alone. `dwight ui open` may start the UI in an active desktop session. Ordinary headless calls never start it.
- **macOS packaging and TCC attribution:** Bundle `dwightd` inside `Dwight.app` and launch it via `SMAppService` or a registered LaunchAgent so macOS attributes TCC prompts (`~/Desktop`, `~/Documents`, `~/Downloads`, iCloud Drive, Accessibility, Calendar, Contacts) consistently to `Dwight.app`. Headless CLI lazy startup must activate the registered user service rather than `fork`/`exec`-ing `dwightd` directly from a terminal (which would inherit the terminal's TCC responsible-process identity).
- **Recovery:** Hold one daemon lock per user and one UI lock per graphical session. A second launch forwards its intent to the existing instance. The login supervisor restarts crashed processes with backoff, stopping after three failures in a minute. Disable automatic restart on intentional quit. On a daemon restart the UI reconnects; on a UI restart discard pending focus, paste and confirmation requests. Never repeat an interrupted mutation.

## Opening the palette

Press `Cmd+Space` and immediately type `term`. The palette must accept the four characters even if the app catalog is refreshing. The UI can draw and edit locally while the daemon establishes the session.

1. **Show the first frame.** Keep the hidden Rune window, fonts and layout ready. On the shortcut, capture the focus target, request focus and draw a fresh search field. Start `session.open` in parallel. Never wait for RPC, disk, plugins or a network response to draw. Reuse presentation resources only; never show the previous session's rows, previews or private widgets.
2. **Search the current snapshot.** `dwight-ui` owns input and selection. Once the session is ready, send the [current draft](PROTOCOL.md#session-state-and-streaming). `dwightd` searches the published in-memory catalog with the caller's current permissions. Only results for the active view and revision can be selected for execution.
3. **Refresh in the background.** After the first frame, refresh stale sources such as running-app indicators and enabled widgets. Compare source versions or visible fields before sending patches. An unchanged refresh should produce no redraw. A change must preserve the caret and pinned selection.

### Keeping work off the input path

`dwightd` serializes updates to each session. Workers return versioned results; only the session owner can merge them and assign outgoing sequence numbers. Check the active revision and grants again when work completes. Never hold a session lock across a plugin call, filesystem scan or SQLite write.

Reserve capacity for input, cancellation and explicit actions. Bound background concurrency for [live providers](SEARCH.md#scheduling-live-providers), previews and [index rebuilds](SEARCH.md#rebuilding-an-index). When the UI is hidden, stop frame production and wake for OS events or the next scheduled deadline. See [measurements under load](PERFORMANCE.md#responsiveness-under-load).

## OS ownership

| Responsibility | Executor | Contract |
|---|---|---|
| Global shortcut, foreground window, display, focus restoration | `dwight-ui` | Own the registration and saved target for this desktop session. On Wayland use the desktop portal where available and respect its consent and remapping decisions. |
| Clipboard and paste | `dwight-ui` | Execute approved requests against the originating desktop only. Paste requires a live target [captured on open](PALETTE.md#focus-recovery-and-accessibility). |
| Clipboard monitoring and window placement | `dwight-ui` | Observe permitted clipboard changes only while capture is enabled. Resolve window handles and apply bounds in the originating graphical session. Never send native handles to plugins. |
| Native calendar and contacts | `dwight-ui` | The desktop app owns OS consent and calls the native APIs. Ask for initial consent only in an explicit user flow. Headless reads require a running, authorized bridge. |
| App discovery and launch, files, remote calendar feeds, system controls | `dwightd` | Use `dwight-os` under the user's grants. Delegate steps requiring a window or compositor connection to the originating UI. Report launch success separately from [observed focus](#desktop-integrations). |
| Confirmation | `dwight-ui` or interactive CLI | The daemon creates a single-use request bound to the operation, target, arguments and caller. Only the local CLI may use its own terminal; MCP always needs the desktop confirmation surface. |

`dwightd` checks grants for every operation and routes desktop work over the connected UI's [bidirectional RPC bridge](PROTOCOL.md#desktop-bridge-reverse-rpc) using graphical-session affinity. A missing bridge returns `ui_unavailable`, multiple matching bridges without disambiguating session affinity return `ambiguous_ui_session`, missing OS consent returns `permission_denied`, and an unavailable confirmation surface returns `confirmation_required`. No silent fallback to a different process or desktop.

## Cargo workspace

This is the target layout. The [SDK crates and Hello example](PLUGINS.md#public-api-and-deployment) exist today. The applications, first-party plugins and Rune integration are planned. Third-party plugins target the lean public `dwight-sdk` and general host operations, while tightly coupled stateful first-party modules (such as the 100k-path File Search index, AI Chat engine, Clipboard History buffer, Window Management and System Mixer) may use internal daemon and bridge services while emitting the exact same declarative `View` and action model.

```text
dwight/
├── Cargo.toml                        # Workspace manifest (pins anomalyco/rune commit)
├── crates/
│   ├── dwight-protocol/              # Shared request, view, action and preview data
│   ├── dwight-sdk/                   # Public Plugin trait, UI API and stdio adapter
│   ├── dwight-ui-sdk/                # Declarative layout and item builders
│   ├── dwight-core/                  # Root search aggregator, nucleo fuzzy/frecency, permissions, config
│   ├── dwight-os/                    # Platform-specific native OS bridges (macOS/Windows/Linux)
│   └── dwight-runtime/               # Daemon-side native Rust plugin supervisor
├── examples/hello/                   # One plugin exercised in-process and over stdio
├── apps/
│   ├── dwightd/                      # Background core daemon server
│   ├── dwight-ui/                    # Native GPU client built on anomalyco/rune
│   ├── dwight-cli/                   # CLI client binary (`dwight`)
│   └── dwight-mcp/                   # MCP server adapter (`dwight-mcp` / `dwight mcp`)
├── plugins/                          # First-party modules (same declarative View/action model)
│   ├── app-launcher/
│   ├── file-search/
│   ├── calculator/
│   ├── system-commands/
│   ├── calendar/
│   ├── emoji-picker/
│   ├── contacts/
│   ├── clipboard-history/
│   ├── window-management/
│   ├── snippets/
│   ├── quicklinks/
│   └── ai-chat/
└── docs/                             # Product and technical guides; start at README.md
```

## Platform support

macOS is the first desktop target. Linux is the next portability target, with Wayland and X11 tested separately. Windows remains planned. These are design requirements; desktop support is advertised only after the [platform qualification checks](PERFORMANCE.md#platform-qualification) pass for a named environment.

### Shared code and native adapters

- **Shared Rust code:** Keep search, ranking, policy, sessions, command IDs, layout definitions and plugin behavior in the shared crates. The daemon, CLI and MCP adapter must build and run without Rune, a display server or an active desktop session. `dwight calc` must work over SSH with no desktop integration installed.
- **Build-time selection:** `dwight-os` defines small interfaces for app catalogs, launch, file operations and system controls. Use target-specific Cargo dependencies and Rust `cfg` attributes in adapter modules and startup code. Inject implementations at startup. Keep native window handles, events and focus logic in the `dwight-ui` desktop bridge. Tests can supply fake implementations of either interface.
- **Repeatable scenarios:** Run the same command and ranking code with real adapters, a demo catalog with simulated effects, or deterministic test adapters with a controlled clock. Test adapters can delay, reorder or fail replies. Demo and test runs use isolated data directories and never execute real desktop actions.
- **Runtime selection:** The UI reports the active window backend and available operations when it connects. The daemon combines this with its own adapters per desktop session. On Linux, select Wayland or X11 using the window connection Rune actually opened. Probe portal and compositor support independently; the presence of `DISPLAY` alone is ambiguous under XWayland.

### Operation availability

The daemon tracks **support**, **authorization** and **current availability** separately. For example, a desktop may support clipboard writes while lacking a way to paste into a verified target. Both actions still require their own grants.

| Condition | User-facing behavior | Direct request |
|---|---|---|
| No implementation for the current OS or desktop | Omit the unavailable action and expose any supported alternative, such as Copy | `unsupported_platform` |
| Policy or OS consent denies the operation | Explain the restriction in settings; offer consent only when permitted | `permission_denied` |
| Operation needs a desktop but no matching UI is connected | Keep headless commands usable and offer to open Dwight locally | `ui_unavailable` |
| Multiple desktop UI bridges match with no disambiguating session affinity | Keep headless commands usable; require an explicit session context | `ambiguous_ui_session` |
| A desktop service is temporarily unavailable | Preserve the current view and offer retry for safe reads | `service_unavailable` |

Expose available operation names through the proposed v2 `Context` alongside [effective grants](PLUGINS.md#commands-views-and-host-operations). Plugins use these names to build actions. `dwightd` filters unavailable actions and MCP tools before discovery and rechecks every request at dispatch. On UI disconnect, permission revocation or service changes, refresh affected views and invalidate pending activations. Never silently substitute one action for another or route desktop work to a different login session.

### Desktop integrations

| Area | macOS | Linux | Windows |
|---|---|---|---|
| Launch at login | `Dwight.app` bundle with `SMAppService` / LaunchAgent (preserves TCC attribution) | XDG autostart for the UI; optional systemd user service for the daemon, with lazy startup available | Per-user startup registration |
| Applications | LaunchServices and app bundles | XDG desktop entries and desktop launch services | Start Menu and registered applications |
| Filename search | Spotlight metadata plus the shared walker | Shared walker and filesystem notifications; no desktop indexer required | Windows Search plus the shared walker |
| Shortcut and focus | `Cmd+Space` after Spotlight reassignment; test full-screen Spaces | Wayland portal or X11 registration as described below | Native hotkey registration; respect foreground activation rules |
| Optional integrations | EventKit, Contacts and supported system APIs | Probe desktop services individually; support ICS/CalDAV independently of native calendars | Probe native services individually; retain ICS/CalDAV |

**Linux behavior:**

1. **Wayland:** Request the shortcut through the [XDG Global Shortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html). Display the granted binding and follow remapping events. If the portal supplies an activation token, use [XDG activation](https://wayland.app/protocols/xdg-activation-v1) to request focus. The compositor controls placement and activation. Accept a normal focused window when overlay positioning is unavailable.
2. **X11:** Register the shortcut on the active X display. Report conflicts, release the binding on exit and request activation through the window manager. Do not assume an X11 shortcut works globally under Wayland.
3. **Manual invocation:** If a shortcut is unavailable or declined, keep the application launcher entry and `dwight ui open` usable. Show how to assign that command to a desktop or compositor shortcut. Respect a refusal to grant focus; never repeatedly raise the window.
4. **Launch and paste:** Report launch acceptance separately from focus (`focused`, `not_focused` or `unknown`). Never repeat an accepted launch to obtain focus. If the desktop cannot identify and restore a paste target, leave Paste unavailable and offer explicit Copy. `Escape` dismisses even when the compositor handles focus restoration.

For example, a Wayland user without a shortcut portal can bind `dwight ui open`, search installed apps, launch one and copy a calculation. Lack of automatic paste affects only Paste.
