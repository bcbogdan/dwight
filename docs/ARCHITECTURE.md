# Architecture and platform support

[Dwight docs](README.md) · [Glossary](domain.md) · [Core data model](CORE-DATA-MODEL.md) · Planned

One resident `dwight-ui` per user embeds `dwight-core`. The [palette](PALETTE.md) calls the core directly. The [CLI](CLI.md) and [MCP adapter](MCP.md) use a scoped [control API](PROTOCOL.md) for work that needs the resident app.

[Plugin communication](#how-plugins-communicate-with-the-core) · [Startup and recovery](#startup-and-recovery) · [Opening the palette](#opening-the-palette) · [OS ownership](#os-ownership) · [Cargo workspace](#cargo-workspace) · [Platform support](#platform-support)

<a name="three-clients-one-daemon"></a>

## Resident desktop and shared core

![The resident app embeds Rune, the core and desktop adapters. CLI and MCP use a control socket. Native plugins run as supervised children.](images/architecture.svg)

`dwight-core` orchestrates plugins independently of Rune. It owns the command registry, local catalog, ranking, policy, scheduling and interactive sessions. Desktop and external searches read the same in-memory generations under different caller scopes. Only eligible desktop selections train ranking; persist [history](SEARCH.md#learning-from-selections) asynchronously in SQLite.

[Root Search](SEARCH.md#routing-a-query) matches prefixes from [command registrations](CORE-DATA-MODEL.md#command-registration). Literal shortcuts such as `fs ` take precedence over variable prefixes such as a number followed by an arithmetic operator. If neither matches, the core searches the local catalog. A command's [search strategy](PLUGINS.md#root-search-strategies) determines what it supplies beyond local discovery:

- **Catalog:** [App Launcher](plugins/APP-LAUNCHER.md) watches installations and publishes items. The core matches `term` locally and routes the selected action back to App Launcher.
- **Triggered:** `12 +` selects [Calculator](plugins/CALCULATOR.md) as soon as the operator appears. The plugin parses the input and supplies guidance or an answer. `fs abc` selects only [File Search](plugins/FILE-SEARCH.md), which owns storage, watchers and backend choice. The command's page is the entire result of that edit.

Typing `search file` finds the registered commands. Selecting **Search File Contents** opens a separate search. Pausing, highlighting a command or getting zero catalog hits cannot start it.

For example, `term` may match two installations named Terminal. The [core data model](CORE-DATA-MODEL.md) shows how the selected item stays bound to one installation as rows move, and when a successful launch can update ranking history.

**Why start embedded?** The shortcut already needs a resident desktop app. Keeping the core there lets each edit read a warm index without encoding a request, synchronizing two copies of a view or waiting for another process to start. The tradeoff is a shared lifetime: a desktop crash also stops indexing and interrupts external callers. [Phase 0 measures the embedded design](PERFORMANCE.md#benchmark-protocol).

### How plugins communicate with the core

The [SDK](PLUGINS.md#commands-views-and-host-operations) defines one set of handlers. `dwight-ui` links the built-ins and registers them with the core. For custom plugins, `dwight-runtime` supervises a child process and translates between those handlers and [JSON-RPC over stdio](PLUGINS.md#native-transport-and-example).

| Exchange | Linked built-in | Custom plugin |
|---|---|---|
| Register commands | The app supplies declarations and Rust handlers at startup. | The host reads `plugin.toml` without starting the executable. |
| Update the [search catalog](SEARCH.md#how-the-core-index-works) | Approved sources can publish replacement snapshots independently of typing. | Only command metadata enters the catalog. A private index stays in the plugin. |
| Request work | The core calls a Rust handler directly. | On explicit use, the host starts or reuses the approved child and sends a request. |
| Request a host operation | The SDK calls the core's policy dispatcher directly. | The SDK sends `host.call` on the same stdio channel, tied to the active request. |

For example, Calculator returns `172.8` from a read-only `query`. Pressing `Enter` starts a separate `execute` for the displayed value. Calculator requests `CopyText`; the core checks the binding and permission before calling the desktop clipboard adapter. The plugin receives the acknowledgement and the core reports the outcome to the palette.

## Startup and recovery

- **Start (1a):** Launch manually or enable hidden launch at graphical login. Acquire the per-user instance lock and register the shortcut. A second launch or `dwight ui open` uses the OS reopen event to show Root Search on the same desktop. Only this CLI command may start Dwight. Without an eligible desktop return `ui_unavailable`; never switch desktops or start a second owner.
- **Control (1b):** The lock holder serves `dwight/control.sock` for scoped requests. A missing or unreachable resident returns `service_unavailable`. MCP requires this endpoint from Phase 4.
- **Hide or quit:** Dismissing the palette ends its session. The menu-bar app, catalog and any active control endpoint stay available. Quit stops workers and children, unregisters the shortcut and closes the endpoint.
- **Calculate:** Even over SSH, the CLI always evaluates pure inputs directly without a socket, display, plugins, stored state or network. From Phase 1b, conversions requiring cached rates go to the resident; a reachable app without the required rates returns `rates_unavailable`.
- **Recover:** Only the lock holder may remove a stale control socket after checking the [runtime directory](PROTOCOL.md#connection-and-initialization) and confirming no listener is active. On the next launch discard pending focus, paste and confirmation work. Never replay mutations. Intentional quit clears the run marker. Three abnormal exits in a minute trigger safe mode (status only; no shortcut, indexing or plugins) until explicit retry.
- **Qualify:** Verify signed single-instance startup in [Phase 0](ROADMAP.md#macos-launch-matrix). Qualify peer identity with the control socket and OS permissions [before enabling each protected operation](ROADMAP.md#checks-before-enabling-later-integrations).

### When to extract a service

Revisit a separate owner if indexed SSH or MCP work must survive graphical logout, app crashes or upgrades; multiple desktops need shared writes; or measured contention still breaks [latency targets](PERFORMANCE.md#responsiveness-under-load) after bounding workers. Compare lifetime, memory and input latency against the embedded design. Qualify startup, peer identity and OS consent before moving ownership. Keep palette navigation local.

## Opening the palette

Press `Cmd+Space` and immediately type `term`. The palette must accept all four characters even while the core opens a session or refreshes the catalog.

1. **Show the first frame.** Keep the hidden Rune window, fonts and layout ready. On the shortcut, use the pointer's display or the primary display where placement is supported. Keep that position for the session unless the display disappears. Draw a fresh, focused field and start `session.open` in parallel. Never wait for disk, plugins, another application or session setup. Never show previous results. In 1a use a non-activating macOS panel and verify dismissal returns keyboard input without inspecting the previous window.
2. **Capture a target only for features that need it (1b onward).** Before taking focus, record the app and window identity only if available without calling into the previous app. After the first frame inspect title, bounds, target display and paste eligibility off the input thread with a 250 ms deadline per inspection. This information never repositions the palette. Discard late replies and results for a different opening or target. Withhold target-dependent actions if identity is missing or uncertain; never substitute the new foreground window.
3. **Route the edit.** Rune owns input and selection. Once the session is ready, submit the [current draft](PROTOCOL.md#session-state-and-streaming) to the core. Check permissions for the chosen command or catalog lookup. Only results for the active view and revision can be selected for execution.
4. **Refresh in the background.** After the first frame, refresh stale sources such as running-app indicators and enabled widgets. Compare source versions or visible fields before sending patches. An unchanged refresh should produce no redraw. A change must preserve the caret and pinned selection.

### Keeping work off the input path

The core serializes updates to each session. Workers return versioned results; only the session owner can merge them and publish a new snapshot. Check the active revision and grants again when work completes. Never hold a session lock across a plugin call, filesystem scan or SQLite write.

Reserve capacity for input, cancellation and explicit actions. Bound [command queries](SEARCH.md#scheduling-a-command), external requests, previews and [index rebuilds](SEARCH.md#rebuilding-an-index). Default to a bounded compute pool for matching and built-ins. [Compare inline catalog matching](PERFORMANCE.md#benchmark-protocol) in Phase 0. Keep I/O, plugin execution, decoding and blocking [adapter work](PROTOCOL.md#desktop-adapters) off the input thread in either case. On timeout discard late results; uncooperative code still occupies a worker. Mark a plugin at its stuck-handler limit `plugin_unavailable`. While hidden, stop frames and wake for events or scheduled deadlines.

## OS ownership

| Responsibility | Executor | Contract |
|---|---|---|
| Global shortcut, foreground window, display, focus restoration | `dwight-ui` | Own the registration and saved target for this desktop session. On Wayland use the desktop portal where available and respect its consent and remapping decisions. |
| Clipboard and paste | `dwight-ui` | Execute approved requests against the originating desktop only. Paste requires a live target whose [identity was recorded on open](#opening-the-palette) and is [verified again](PALETTE.md#focus-recovery-and-accessibility) before input is sent. |
| Clipboard monitoring and window placement | `dwight-ui` | Observe permitted clipboard changes only while capture is enabled. Resolve window handles and apply bounds in the originating graphical session. Never send native handles to plugins. |
| Native calendar | `dwight-ui` | Ask for initial OS consent only in an explicit desktop flow. Scope external reads separately. |
| App discovery and launch, files, remote calendar feeds, GIF sources and decoding, system controls | Core workers and local adapters | Check grants and desktop availability. Report launch success separately from [observed focus](#desktop-integrations). |
| Confirmation | `dwight-ui` or interactive CLI | Confirm desktop and MCP actions in the app. Only the CLI can receive a [`confirmation_challenge`](PROTOCOL.md#action-validation-and-errors) for its own invocation. |

The core checks each operation in one [policy dispatcher](PLUGINS.md#typed-host-operations) and calls [desktop adapters](PROTOCOL.md#desktop-adapters) in process. Phase 1a uses a static allowlist for app discovery, launch and calculator Copy. No action requires confirmation.

**OS-consent authority:** Only the app holding the grant performs the covered operation. External access relying on that grant, including cached results, requires mutually [verified peers](PROTOCOL.md#local-peer-identity) and a [headless consent grant](CONFIGURATION.md#headless-consent) for the context and data class, off by default. Capability and tool grants still apply.

## Cargo workspace

This is the proposed workspace layout for [Phase 0 onward](ROADMAP.md#phase-0-rune-and-platform-feasibility). Custom plugins use the [public host operations](PLUGINS.md#typed-host-operations). Linked modules can also use internal services through the same policy dispatcher. All share the declarative `View` and action model.

```text
dwight/
├── Cargo.toml                        # Workspace manifest (pins anomalyco/rune commit)
├── crates/
│   ├── dwight-protocol/              # Shared request, view, action and preview data
│   ├── dwight-sdk/                   # Plugin trait, UI builders and stdio adapter
│   ├── dwight-core/                  # Registry, Root Search, ranking, sessions and policy
│   ├── dwight-os/                    # Platform-specific native adapters
│   └── dwight-runtime/               # Native Rust plugin child supervisor
├── examples/hello/                   # One plugin exercised in-process and over stdio
├── apps/
│   ├── dwight-ui/                    # Resident Rune app, embedded core and control endpoint
│   ├── dwight-cli/                   # CLI client binary (`dwight`)
│   └── dwight-mcp/                   # MCP server adapter (`dwight-mcp` / `dwight mcp`)
├── plugins/                          # First-party modules (same declarative View/action model)
│   ├── app-launcher/                 # Installation catalog and launch actions
│   ├── file-search/                  # Private filename index, watchers and search backends
│   ├── file-manager/
│   ├── calculator/
│   ├── system-commands/
│   ├── calendar/
│   ├── emoji-picker/
│   ├── gif-picker/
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

- **Shared Rust code:** The core, CLI and MCP adapter build without Rune. CLI and MCP processes need no display connection. Only pure CLI calculations work independently of the resident.
- **Assembly:** `dwight-ui` links the built-ins and passes them and target-specific `dwight-os` adapters to `dwight-core` at startup. The core depends on shared contracts only. Linked modules can use private service interfaces defined by the core. Keep native window handles, events and focus logic in `dwight-ui`. Tests can supply fake adapters.
- **Repeatable scenarios:** Run the same command and ranking code with real adapters, a demo catalog with simulated effects, or deterministic test adapters with a controlled clock. Test adapters can delay, reorder or fail replies. Demo and test runs use isolated data directories and never execute real desktop actions.
- **Runtime selection:** Derive available operations from the active adapters. On Linux, select Wayland or X11 using the window connection Rune actually opened. Probe portal and compositor support independently; the presence of `DISPLAY` alone is ambiguous under XWayland.

### Operation availability

The core tracks **support**, **authorization** and **current availability** separately. For example, a desktop may support clipboard writes while lacking a way to paste into a verified target. Both actions still require their own grants.

| Condition | User-facing behavior | Direct request |
|---|---|---|
| No implementation for the current OS or desktop | Omit the unavailable action and expose any supported alternative, such as Copy | `unsupported_platform` |
| Policy or OS consent denies the operation | Explain the restriction in settings; offer consent only when permitted | `permission_denied` |
| No eligible desktop for a desktop operation | Keep non-desktop operations available; never redirect to another login | `ui_unavailable` |
| Resident required but unreachable | Explain how to start Dwight locally | `service_unavailable` |

Expose available operation names through `Context` alongside [effective grants](PLUGINS.md#commands-views-and-host-operations). The core filters actions and MCP tools before discovery and rechecks every request at dispatch. On permission or availability changes refresh affected views and invalidate pending activations.

### Desktop integrations

| Area | macOS | Linux | Windows |
|---|---|---|---|
| Launch at login | `Dwight.app` login item ([attribution to be verified](#startup-and-recovery)) | XDG autostart for the app | Per-user startup entry |
| Applications | [Scan and watch app roots](plugins/APP-LAUNCHER.md#macos-catalog); launch by bundle URL | XDG desktop entries and desktop launch services | Start Menu and registered applications |
| Filename search | Portable index; optional Spotlight `MDQuery` | Portable index; optional LocalSearch (Tracker) or Baloo | Portable index; optional Windows Search |
| Shortcut and focus | `Cmd+Space` after Spotlight reassignment; test full-screen Spaces | Wayland portal or X11 registration as described below | Native hotkey registration; respect foreground activation rules |
| Optional integrations | EventKit and supported system APIs | Probe desktop services individually; support ICS/CalDAV independently of native calendars | Probe native services individually; retain ICS/CalDAV |

**Linux behavior:**

1. **Wayland:** Request the shortcut through the [XDG Global Shortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html). Display the granted binding and follow remapping events. If the portal supplies an activation token, use [XDG activation](https://wayland.app/protocols/xdg-activation-v1) to request focus. The compositor controls placement and activation. Accept a normal focused window when overlay positioning is unavailable.
2. **X11:** Register the shortcut on the active X display. Report conflicts, release the binding on exit and request activation through the window manager. Do not assume an X11 shortcut works globally under Wayland.
3. **Manual invocation:** If a shortcut is unavailable or declined, keep the application launcher entry and `dwight ui open` usable. Show how to assign that command to a desktop or compositor shortcut. Respect a refusal to grant focus; never repeatedly raise the window.
4. **Launch and paste:** Report launch acceptance separately from focus (`focused`, `not_focused` or `unknown`). Never repeat an accepted launch to obtain focus. If the desktop cannot identify and restore a paste target, leave Paste unavailable and offer explicit Copy. `Escape` dismisses even when the compositor handles focus restoration.

For example, a Wayland user without a shortcut portal can bind `dwight ui open`, search installed apps, launch one and copy a calculation. Lack of automatic paste affects only Paste.
