# Architecture and platform support

[Dwight docs](README.md) · [Glossary](domain.md) · [Core data model](CORE-DATA-MODEL.md) · Planned

One resident `dwight-ui` per user embeds `dwight-core`. The [palette](PALETTE.md) calls the core directly. The [CLI](CLI.md) and [MCP adapter](MCP.md) use a scoped [control API](PROTOCOL.md) for work that needs the resident app.

[Plugin communication](#how-plugins-communicate-with-the-core) · [Startup and recovery](#startup-and-recovery) · [Opening the palette](#opening-the-palette) · [OS ownership](#os-ownership) · [Cargo workspace](#cargo-workspace) · [Platform support](#platform-support)

<a name="three-clients-one-daemon"></a>

## Resident desktop and shared core

![The resident app embeds Rune, the core and desktop adapters. CLI and MCP use a control socket. Native plugins run as supervised children.](images/architecture.svg)

`dwight-core` owns one [command registry](CORE-DATA-MODEL.md#command-registration), one local catalog, ranking, policy, scheduling and interactive sessions. Desktop and external searches read the same in-memory snapshots under different caller scopes. Only confirmed successes from eligible desktop selections train ranking. Save [history](SEARCH.md#learning-from-selections) asynchronously in SQLite.

[Root Search](SEARCH.md#routing-a-query) routes each nonempty committed edit once. `term` matches locally without calling plugins, even on a miss. If two installations named Terminal match, the [selected binding](CORE-DATA-MODEL.md#example-launch-during-a-refresh) fixes exactly which can open. `12 +` goes only to [Calculator](plugins/CALCULATOR.md), which supplies guidance. `fs abc` goes only to [File Search](plugins/FILE-SEARCH.md#system-search-providers), which selects the local tools for that platform and can [add late matches](CORE-DATA-MODEL.md#running-a-query) until the user interacts.

**Why start embedded?** The shortcut needs a resident desktop app. Each edit can read warm data through direct Rust calls. The tradeoff is a shared lifetime: quitting or crashing stops catalog updates and interrupts external callers.

### How plugins communicate with the core

Linked built-in modules (`app-launcher`, `file-search`, etc.) are compiled-in first-party modules that consume typed `dwight-os` adapters directly while sharing `dwight-sdk` view, row and action types with future supervised native executables. Modules own feature state, watchers and private indexes. Prefer a [per-plugin directory](CONFIGURATION.md#settings-and-local-data) until shared storage needs atomic operations.

| Exchange | Linked built-in | Native plugin |
|---|---|---|
| [Register commands](PLUGINS.md#root-search-strategies) | The app supplies declarations, sources and handlers at startup. | The host reads `plugin.toml` without starting the executable. |
| Update the [search catalog](SEARCH.md#how-the-core-index-works) | Approved sources such as [App Launcher](plugins/APP-LAUNCHER.md) publish atomic replacements independently of typing. | Only static command metadata enters the catalog. |
| Request work | Call Rust directly and consume typed `dwight-os` adapters; enforce policy at real trust boundaries. | Start or reuse an approved child on explicit use. Begin with one active [stdio request](PLUGINS.md#native-transport-and-example) and an independent cancellation reader. |

Published and queried rows carry declared actions. For `Copy("172.8")`, the [core authorizes the binding](CORE-DATA-MODEL.md#dispatch), calls the clipboard adapter and reports the result directly. Scoped `Open` and internal `LaunchApp` follow the same path. Use `run` for actual plugin work and add native `host.call` when a handler needs a host result to finish. Native code runs unsandboxed.

## Startup and recovery

- **Start:** Launch manually or enable hidden launch at graphical login. Acquire the per-user instance lock and register the shortcut. A second launch or `dwight ui open` uses the OS reopen event to show Root Search on the same desktop. That event carries no destination; a targeted open [launches without arguments, then uses the control API](PROTOCOL.md#opening-a-destination). Only this CLI command may start Dwight. Without an eligible desktop return `ui_unavailable`; never switch desktops or start a second owner.
- **Planned control API:** The lock holder serves fixed, validated methods over `dwight/control.sock`. A missing or unreachable resident returns `service_unavailable`. MCP requires this endpoint. Check one [protocol version](PROTOCOL.md#connection-and-initialization) so an updated client cannot misread an older running app. Defer generic invocation and schemas until an independently declared command needs them, and feature negotiation until feature sets differ.
- **Hide or quit:** Dismissing the palette ends its session. The menu-bar app, catalog and any active control endpoint stay available. Quit stops workers and children, unregisters the shortcut and closes the endpoint.
- **Calculate:** Even over SSH, the CLI always evaluates pure inputs directly without a socket, display, plugins, stored state or network. Conversions requiring cached rates go to the resident; a reachable app without the required rates returns `rates_unavailable`.
- **Recover:** Only the lock holder may remove a stale control socket after checking the [runtime directory](PROTOCOL.md#connection-and-initialization) and confirming no listener is active. On the next launch discard pending focus, paste and confirmation work. Never replay mutations. Defer an automatic safe mode until something other than the user relaunches Dwight after a crash.
- **Qualify:** Verify signed single-instance startup with the [launch matrix](ROADMAP.md#macos-launch-matrix). Qualify peer identity with the control socket and OS permissions [before enabling each protected operation](ROADMAP.md#qualification-by-capability).

### When to extract a service

Revisit a separate owner if indexed SSH or MCP work must survive graphical logout, app crashes or upgrades; multiple desktops need shared writes; or measured contention still breaks [latency targets](PERFORMANCE.md#responsiveness-under-load) after bounding workers. Compare lifetime, memory and input latency against the embedded design. Qualify startup, peer identity and OS consent before moving ownership. Keep palette navigation local.

## Opening the palette

Press `Cmd+Space` and immediately type `term`. The palette must accept all four characters even if a source stalls.

1. **Open synchronously.** Keep the hidden Rune window, fonts and layout ready. `core.open_session()` constructs a fresh Rust [Session](CORE-DATA-MODEL.md#sessions-and-snapshots) over ready memory. Show a focused, empty field on the pointer's display or primary display where supported. Keep that position unless the display disappears. Never wait for disk, plugins or another app. Use a non-activating macOS panel and verify dismissal returns keyboard input without inspecting the previous window.
2. **Handle input locally.** Rune owns per-view presentation and input state (text, IME, caret, focus, highlight, scroll and [layout](PALETTE.md#layout-resolution)). Call [`session.query`](CORE-DATA-MODEL.md#sessions-and-snapshots) with the destination, text and filters on each committed edit. Local catalog matching (within the inline threshold) and pure bounded arithmetic publish synchronously inline; navigate validated views on `Session` immediately and load async destination data in the background. Call `session.activate(selection)` with the opaque handle from the last displayed frame. Early `Enter` requires a fresh press for async routes and unseen frames.
3. **Refresh in the background.** After the first frame, refresh stale indicators and enabled widgets. Publish [whole snapshots](PROTOCOL.md#session-state-and-streaming) including badges. Preserve the caret and any still-valid pin. Skip unchanged redraws; deliver every action settlement.

**Target-dependent features:** Add this with Paste or Window Management. Nothing in the [current objective](ROADMAP.md#current-objective) inspects another app's window. Before taking focus, record the app and window identity only if available without calling into the previous app. After the first frame inspect title, bounds, target display and paste eligibility off the input thread with a 250 ms deadline per inspection. Never reposition the palette from this information. Discard late replies and results for a different opening or target. Withhold actions if identity is uncertain; never substitute the new foreground window.

### Keeping work off the input path

Local catalog matching (within an inline threshold, e.g. ≤ 2,000 rows) and, when Calculator is implemented, the shared, pure [bounded arithmetic evaluator](plugins/CALCULATOR.md#arithmetic) run **synchronous inline by default** on `query`, eliminating the artificial local worker race on `term` + `Enter`. Offload to a bounded worker only above that threshold or if real-Mac [scheduling benchmarks](PERFORMANCE.md#benchmark-protocol) under stress breach [latency or frame targets](PERFORMANCE.md#latency-and-resource-targets) (without truncating input or skipping candidates). Measure higher-level `nucleo` scheduling separately.

Reserve capacity for input, cancellation and actions. Bound [command queries](SEARCH.md#scheduling-a-command), file listings, external requests, previews and [index rebuilds](SEARCH.md#rebuilding-an-index). Keep arbitrary handlers, slow queries, I/O, decoding and blocking [adapter work](PROTOCOL.md#desktop-adapters) asynchronous. An edit never waits for a [target check](CORE-DATA-MODEL.md#commit-at-most-once), even one already in progress. Discard stale replies; count stuck handlers against capacity and mark a plugin at its limit `plugin_unavailable`. While hidden, stop frames and wake for events or deadlines.

## OS ownership

| Responsibility | Executor | Contract |
|---|---|---|
| Global shortcut, foreground window, display, focus restoration | `dwight-ui` | Own the registration and saved target for this desktop session. On Wayland use the desktop portal where available and respect its consent and remapping decisions. |
| Clipboard and paste | `dwight-ui` | Execute approved requests against the originating desktop only. Paste requires a live target whose [identity was recorded on open](#opening-the-palette) and is [verified again](PALETTE.md#focus-recovery-and-accessibility) before input is sent. |
| Clipboard monitoring and window placement | `dwight-ui` | Observe permitted clipboard changes only while capture is enabled. Resolve window handles and apply bounds in the originating graphical session. Never send native handles to plugins. |
| Native calendar | `dwight-ui` | Ask for initial OS consent only in an explicit desktop flow. Scope external reads separately. |
| App discovery and launch, files, remote calendar feeds, GIF sources and decoding, system controls | Bounded workers and local adapters | Check grants and desktop availability. Report launch submission separately from [observed focus](#desktop-integrations). |
| File Search helper processes | `dwight-os` through private `ListNames` and `SearchContents` operations | Enforce roots, exclusions and launch policy, stream results and clean up processes. The plugin keeps the [`fd`, Nucleo and ripgrep integration](plugins/FILE-SEARCH.md#macos-picker). |
| Confirmation | `dwight-ui` | Confirm desktop and MCP actions in the app. [Refuse CLI requests](PROTOCOL.md#action-validation-and-errors) that need confirmation until a method requires terminal approval. |
| Late failures and unknown outcomes | `dwight-ui` menu-bar item | Show a [display-safe notice](CORE-DATA-MODEL.md#outcomes-after-dismissal) once the original view has closed. |

The core concentrates capability and policy enforcement at real trust boundaries—OS/TCC permissions, user-configured roots and exclusions, external CLI/MCP callers over `control.sock`, destructive confirmations and future unsandboxed third-party native plugins—rather than capability-checking trusted first-party Rust modules against themselves. Simple non-destructive effects (`Copy`, `LaunchApp`, `Open`) follow the lean [commit path](CORE-DATA-MODEL.md#commit-at-most-once) (check live `SelectionHandle`, run the off-lock target check and perform the brief zero-I/O `Open -> Committed` transition before calling [desktop adapters](PROTOCOL.md#desktop-adapters)), while genuinely destructive or multi-step mutations use full two-phase reviewed plans, confirmation against the exact target and per-entry permits.

**OS-consent authority:** Only the app holding the grant performs the covered operation. Apply the strongest qualified [mutual peer checks](PROTOCOL.md#local-peer-identity) without downgrade. External access relying on the app's OS grant, including cached results, requires verified peers and [headless consent](CONFIGURATION.md#headless-consent) for the context and data class, off by default. Capability and tool grants still apply.

## Cargo workspace

Proposed layout for the [current objective](ROADMAP.md#workspace). Only `dwight-ui` links Rune.

```text
dwight/
├── Cargo.toml
├── crates/
│   ├── dwight-sdk/                   # Shared types, registrations, rows and handlers
│   ├── dwight-core/                  # Registry, Root Search, ranking, sessions and policy
│   └── dwight-os/                    # Native adapters and policy-bound helper processes
├── apps/
│   └── dwight-ui/                    # Resident Rune app and embedded core
└── plugins/
    ├── app-launcher/                 # Installation discovery and publication
    └── file-search/                  # fd, Nucleo and ripgrep integration, browsing and previews
```

Keep shared types in `dwight-sdk` until a consumer needs a lighter dependency. Add `dwight-runtime` for child supervision with [Hello](plugins/HELLO.md) when hosting custom plugins. Add CLI and MCP crates with their respective clients; keep `dwight-mcp` as a separate signed executable from `dwight` (CLI) so OS-level `verified` peer verification can bind executable and code signature to the `mcp` vs. `cli` role without trusting self-reported `initialize`. Add [other plugins](plugins/README.md) as they ship.

## Platform support

macOS is the first desktop target. Linux is the next portability target, with Wayland and X11 tested separately. Windows remains planned. These are design requirements; desktop support is advertised only after the [platform qualification checks](PERFORMANCE.md#platform-qualification) pass for a named environment.

### Shared code and native adapters

- **Shared Rust code:** The core, CLI and MCP adapter build without Rune. CLI and MCP processes need no display connection. Only pure CLI calculations work independently of the resident.
- **Assembly:** `dwight-ui` links the first-party built-in modules and passes them and target-specific `dwight-os` adapters to `dwight-core` at startup. Built-in modules consume typed `dwight-os` adapters directly while sharing `dwight-sdk` view, row and action types; `dwight-core` depends on shared contracts only. Keep native window handles, events and focus logic in `dwight-ui`. Tests can supply fake adapters.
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

Expose available operation names through `Context` alongside [effective grants](PLUGINS.md#commands-views-and-host-operations). Filter before discovery, matching, dispatch and delivery, including caches. On permission or availability changes withdraw invalid bindings and cancel affected uncommitted actions.

### Desktop integrations

| Area | macOS | Linux | Windows |
|---|---|---|---|
| Launch at login | `Dwight.app` login item ([attribution to be verified](#startup-and-recovery)) | XDG autostart for the app | Per-user startup entry |
| Applications | [Scan and watch app roots](plugins/APP-LAUNCHER.md#macos-catalog); launch by bundle URL | XDG desktop entries and desktop launch services | Start Menu and registered applications |
| [File Search plugin](plugins/FILE-SEARCH.md#system-search-providers) | `fd` + Nucleo for names, ripgrep for contents | GNOME LocalSearch or KDE Baloo | Windows Search |
| Shortcut and focus | `Cmd+Space` after Spotlight reassignment; test full-screen Spaces | Wayland portal or X11 registration as described below | Native hotkey registration; respect foreground activation rules |
| Optional integrations | EventKit and supported system APIs | Probe desktop services individually; support ICS/CalDAV independently of native calendars | Probe native services individually; retain ICS/CalDAV |

**Linux behavior:**

1. **Wayland:** Request the shortcut through the [XDG Global Shortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html). Display the granted binding and follow remapping events. If the portal supplies an activation token, use [XDG activation](https://wayland.app/protocols/xdg-activation-v1) to request focus. The compositor controls placement and activation. Accept a normal focused window when overlay positioning is unavailable.
2. **X11:** Register the shortcut on the active X display. Report conflicts, release the binding on exit and request activation through the window manager. Do not assume an X11 shortcut works globally under Wayland.
3. **Manual invocation:** If a shortcut is unavailable or declined, keep the application launcher entry and `dwight ui open` usable. Show how to assign that command to a desktop or compositor shortcut. Respect a refusal to grant focus; never repeatedly raise the window.
4. **Launch and paste:** Report launch acceptance separately from focus (`focused`, `not_focused` or `unknown`). Never repeat an accepted launch to obtain focus. If the desktop cannot identify and restore a paste target, leave Paste unavailable and offer explicit Copy. `Escape` dismisses even when the compositor handles focus restoration.

For example, a Wayland user without a shortcut portal can bind `dwight ui open`, search installed apps, launch one and copy a calculation. Lack of automatic paste affects only Paste.
