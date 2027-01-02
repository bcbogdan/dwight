# Architecture

[Dwight docs](README.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Planned

Start here for the overall shape of Dwight: which components exist, which process each runs in, how a request moves through them and how desktop support differs by platform. Each section links to the doc that owns the details.

[Components](#resident-desktop-and-shared-core) · [Main flows](#main-flows) · [Startup and recovery](#startup-and-recovery) · [Opening the palette](#opening-the-palette) · [OS ownership](#os-ownership) · [Cargo workspace](#cargo-workspace) · [Platform support](#platform-support)

## Resident desktop and shared core

One resident `dwight-ui` per user embeds `dwight-core`. The palette calls the core directly. The CLI and MCP adapter use a scoped [control API](protocol.md) for work that needs the resident app.

![The resident app embeds Rune, the core and desktop adapters. CLI and MCP use a control socket. Native plugins run as supervised children.](images/architecture.svg)

| Component | Responsibility | Runs in | Details |
|---|---|---|---|
| `dwight-ui` | Rune overlay, input, focus, layouts, menu-bar item and confirmation. Assembles the app at startup. | The resident app | [UI](ui.md) |
| `dwight-core` | One [command registry](core.md#command-registration), one local catalog, ranking, policy, scheduling and interactive sessions | Inside `dwight-ui` | [Core](core.md), [Search](search.md) |
| `dwight-sdk` | Shared types, registrations, rows, actions and handlers | Linked into the core and every plugin | [Plugins](plugins.md) |
| `dwight-os` | Native adapters and policy-bound helper processes | Inside `dwight-ui`, which injects it into the core and linked plugins | [OS ownership](#os-ownership), [Desktop adapters](core.md#desktop-adapters) |
| Linked plugins | Feature state, watchers and private indexes, such as App Launcher's installations | Inside `dwight-ui` | [Plugin list](README.md#plugins) |
| Native plugins | Custom commands, once [hosting is qualified](plugins.md#host-requirements) | Supervised child processes over stdio | [Native transport](plugins.md#native-transport-and-example) |
| CLI (`dwight`) | Terminal and script requests. Evaluates pure calculations itself. | Its own short-lived process | [CLI](cli.md) |
| MCP adapter (`dwight-mcp`) | Approved tools for agents | Its own process over stdio | [MCP](mcp.md) |

Desktop and external searches read the same in-memory snapshots under different caller scopes. Only confirmed successes from eligible desktop selections [train ranking](search.md#learning-from-selections). The core saves that history asynchronously in SQLite.

**Why start embedded?** The shortcut needs a resident desktop app. Each edit can read warm data through direct Rust calls. The tradeoff is a shared lifetime: quitting or crashing stops catalog updates and interrupts external callers.

## Main flows

[Root Search](search.md#routing-a-query) routes each nonempty committed edit once. Plugins take part in different ways, described in [How plugins communicate with the core](plugins.md#how-plugins-communicate-with-the-core).

### Launch an app with `term`

1. App Launcher has already [published its installations](plugin-app-launcher.md#catalog-publication) to the local catalog, independently of typing.
2. The core matches `term` locally without calling any plugin, even on a miss, and ranks Terminal.
3. `Enter` passes the handle of the displayed row to the core. If two installations named Terminal match, the [selected binding](core.md#example-launch-during-a-refresh) fixes exactly which can open.
4. The adapter verifies that installation on disk, the core [commits once](core.md#commit-at-most-once) and the OS receives one launch. The palette closes on [submission](plugin-app-launcher.md#launch-handoff), without waiting for the app to start.

### Find a file with `fs readme`

1. The literal prefix `fs ` selects [File Search](plugin-file-search.md). It alone receives `readme`.
2. File Search picks the [local tools for the platform](plugin-file-search.md#system-search-providers) and returns verified names in provider order.
3. The core can [add late matches](core.md#running-a-query) until the user interacts. The displayed order then stays fixed.
4. `Enter` opens the exact entry behind the displayed row after access and identity are checked again.

### Copy a calculation

1. `12 +` goes only to [Calculator](plugin-calculator.md), which supplies guidance. Completing it as `12 + 3` returns the answer `15`.
2. The core keeps a private binding to copy exactly `15`.
3. `Enter` sends that binding to the clipboard adapter. The palette closes once the write is acknowledged. A failed write leaves the answer visible.

### Serve a CLI or MCP request

1. `dwight run app-launcher:open "Terminal"` connects to the [control socket](protocol.md#connection-and-initialization). Both ends check the peer and protocol version.
2. The resident maps the request to one fixed method, here `launch`, and applies the caller's scope and grants.
3. The core resolves one permitted installation and uses the same commit checks as the palette. The CLI receives data or a typed error, never control of a palette session.

MCP tools follow the same path through `dwight-mcp`. Pure arithmetic such as `dwight calc "120 + 18%"` skips it: the [CLI evaluates directly](cli.md), even with Dwight stopped.

## Startup and recovery

- **Start:** Launch manually or enable hidden launch at graphical login. Acquire the per-user instance lock and register the shortcut. A second launch or `dwight ui open` uses the OS reopen event to show Root Search on the same desktop. That event carries no destination; a targeted open [launches without arguments, then uses the control API](protocol.md#opening-a-destination). Only this CLI command may start Dwight. Without an eligible desktop return `ui_unavailable`; never switch desktops or start a second owner.
- **Planned control API:** The lock holder serves fixed, validated methods over `dwight/control.sock`. A missing or unreachable resident returns `service_unavailable`. MCP requires this endpoint. Check one [protocol version](protocol.md#connection-and-initialization) so an updated client cannot misread an older running app. Defer generic invocation and schemas until an independently declared command needs them, and feature negotiation until feature sets differ.
- **Hide or quit:** Dismissing the palette ends its session. The menu-bar app, catalog and any active control endpoint stay available. Quit stops workers and children, unregisters the shortcut and closes the endpoint.
- **Calculate:** Even over SSH, the CLI always evaluates pure inputs directly without a socket, display, plugins, stored state or network. Conversions requiring cached rates go to the resident; a reachable app without the required rates returns `rates_unavailable`.
- **Recover:** Only the lock holder may remove a stale control socket after checking the [runtime directory](protocol.md#connection-and-initialization) and confirming no listener is active. On the next launch discard pending focus, paste and confirmation work. Never replay mutations. Defer an automatic safe mode until something other than the user relaunches Dwight after a crash.
- **Qualify:** Verify signed single-instance startup with the [launch matrix](roadmap.md#macos-launch-matrix). Qualify peer identity with the control socket and OS permissions [before enabling each protected operation](roadmap.md#qualification-by-capability).

### When to extract a service

Revisit a separate owner if indexed SSH or MCP work must survive graphical logout, app crashes or upgrades; multiple desktops need shared writes; or measured contention still breaks latency targets [under load](performance.md#responsiveness-under-load) after bounding workers. Compare lifetime, memory and input latency against the embedded design. Qualify startup, peer identity and OS consent before moving ownership. Keep palette navigation local.

## Opening the palette

Press `Cmd+Space` and immediately type `term`. The palette must accept all four characters even if a source stalls.

1. **Open synchronously.** Keep the hidden Rune window, fonts and layout ready. `core.open_session()` constructs a fresh Rust [Session](core.md#sessions-and-snapshots) over ready memory. Show a focused, empty field on the pointer's display or primary display where supported. Keep that [position](ui.md#focus-recovery-and-accessibility) unless the display disappears. Never wait for disk, plugins or another app. Use a non-activating macOS panel and verify dismissal returns keyboard input without inspecting the previous window.
2. **Handle input locally.** Rune owns per-view presentation and input state: text, IME, caret, focus, highlight, scroll and [layout](ui.md#layout-resolution). Call [`session.query`](core.md#sessions-and-snapshots) with the destination, text and filters on each committed edit. The core answers local matches and pure arithmetic [inline](core.md#keeping-work-off-the-input-path). Navigate validated views on `Session` immediately and load async destination data in the background. Call `session.activate(selection)` with the opaque handle from the last displayed frame. [Early `Enter`](ui.md#fast-typing-and-activation) requires a fresh press for async routes and unseen frames.
3. **Refresh in the background.** After the first frame, refresh stale indicators and enabled widgets. Publish [whole snapshots](core.md#sessions-and-snapshots) including badges. Preserve the caret and any still-valid highlight pin. Skip unchanged redraws; deliver every action settlement.

**Target-dependent features:** Add this with Paste or Window Management. Nothing in the [current objective](roadmap.md#current-objective) inspects another app's window.

- Before taking focus, record the app and window identity only if available without calling into the previous app.
- After the first frame inspect title, bounds, target display and paste eligibility off the input thread with a 250 ms deadline per inspection. Never reposition the palette from this information.
- Discard late replies and results for a different opening or target. Withhold actions if identity is uncertain; never substitute the new foreground window.

## OS ownership

| Responsibility | Executor | Contract |
|---|---|---|
| Global shortcut, foreground window, display, focus restoration | `dwight-ui` | Own the registration and saved target for this desktop session. On Wayland use the desktop portal where available and respect its consent and remapping decisions. |
| Clipboard and paste | `dwight-ui` | Execute approved requests against the originating desktop only. Paste requires a live target whose [identity was recorded on open](#opening-the-palette) and is [verified again](ui.md#focus-recovery-and-accessibility) before input is sent. |
| Clipboard monitoring and window placement | `dwight-ui` | Observe permitted clipboard changes only while capture is enabled. Resolve window handles and apply bounds in the originating graphical session. Never send native handles to plugins. |
| Native calendar | `dwight-ui` | Ask for initial OS consent only in an explicit desktop flow. Scope external reads separately. |
| App discovery and launch, files, remote calendar feeds, GIF sources and decoding, system controls | Bounded workers and local adapters | Check grants and desktop availability. Report launch submission separately from [observed focus](#desktop-integrations). |
| File Search helper processes | `dwight-os` through private `ListNames` and `SearchContents` operations | Enforce roots, exclusions and launch policy, stream results and clean up processes. The plugin keeps the [`fd`, Nucleo and ripgrep integration](plugin-file-search.md#macos-picker). |
| Confirmation | `dwight-ui` | Confirm desktop and MCP actions in the app. [Refuse CLI requests](core.md#action-validation-and-errors) that need confirmation until a method requires terminal approval. |
| Late failures and unknown outcomes | `dwight-ui` menu-bar item | Show a [display-safe notice](core.md#outcomes-after-dismissal) once the original view has closed. |

The core enforces capabilities and policy at [real trust boundaries](core.md#real-trust-boundaries) rather than checking trusted first-party modules against themselves. Every effect follows the [commit path](core.md#commit-at-most-once), which is lean for simple effects and fuller for destructive ones, before reaching a [desktop adapter](core.md#desktop-adapters).

**OS-consent authority:** Only the app holding the grant performs the covered operation. Apply the strongest qualified [mutual peer checks](protocol.md#local-peer-identity) without downgrade. External access relying on the app's OS grant, including cached results, requires verified peers and [headless consent](configuration.md#headless-consent) for the context and data class, off by default. Capability and tool grants still apply.

## Cargo workspace

Planned layout for the [current objective](roadmap.md#workspace). `dwight-sdk`, `dwight-core` and `dwight-ui` exist; each other crate arrives with its first code. Only `dwight-ui` links Rune. In CI, `scripts/check-boundaries.sh` fails if the core or SDK resolves to Rune, `dwight-os` or a plugin, or if any crate except `dwight-ui` resolves to Rune.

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

Keep shared types in `dwight-sdk` until a consumer needs a lighter dependency. Add `dwight-runtime` for child supervision with [Hello](plugin-hello.md) when hosting custom plugins. Add CLI and MCP crates with their respective clients; keep `dwight-mcp` as a separate signed executable from `dwight` (CLI) so OS-level `verified` peer verification can bind executable and code signature to the `mcp` vs. `cli` role without trusting self-reported `initialize`. Add [other plugins](README.md#plugins) as they ship.

## Platform support

macOS is the first desktop target. Linux is the next portability target, with Wayland and X11 tested separately. Windows remains planned. These are design requirements; desktop support is advertised only after the [platform qualification checks](performance.md#platform-qualification) pass for a named environment.

The core tracks whether an operation is supported, authorized and currently available, and tells callers which one failed. See [Operation availability](core.md#operation-availability).

### Shared code and native adapters

- **Shared Rust code:** The core, CLI and MCP adapter build without Rune. CLI and MCP processes need no display connection. Only pure CLI calculations work independently of the resident.
- **Assembly:** `dwight-ui` links the first-party built-in modules and passes them and target-specific `dwight-os` adapters to `dwight-core` at startup. Built-in modules consume typed `dwight-os` adapters directly while sharing `dwight-sdk` view, row and action types; `dwight-core` depends on shared contracts only. Keep native window handles, events and focus logic in `dwight-ui`. Tests can supply fake adapters.
- **Repeatable scenarios:** Run the same command and ranking code with real adapters, a demo catalog with simulated effects, or deterministic test adapters with a controlled clock. Test adapters can delay, reorder or fail replies. Demo and test runs use isolated data directories and never execute real desktop actions.
- **Runtime selection:** Derive available operations from the active adapters. On Linux, select Wayland or X11 using the window connection Rune actually opened. Probe portal and compositor support independently; the presence of `DISPLAY` alone is ambiguous under XWayland.

### Desktop integrations

| Area | macOS | Linux | Windows |
|---|---|---|---|
| Launch at login | `Dwight.app` login item ([attribution to be verified](#startup-and-recovery)) | XDG autostart for the app | Per-user startup entry |
| Applications | [Scan and watch app roots](plugin-app-launcher.md#macos-catalog); launch by bundle URL | XDG desktop entries and desktop launch services | Start Menu and registered applications |
| [File Search plugin](plugin-file-search.md#system-search-providers) | `fd` + Nucleo for names, ripgrep for contents | GNOME LocalSearch or KDE Baloo | Windows Search |
| Shortcut and focus | `Cmd+Space` after Spotlight reassignment; test full-screen Spaces | Wayland portal or X11 registration as described below | Native hotkey registration; respect foreground activation rules |
| Optional integrations | EventKit and supported system APIs | Probe desktop services individually; support ICS/CalDAV independently of native calendars | Probe native services individually; retain ICS/CalDAV |

### Linux behavior

1. **Wayland:** Request the shortcut through the [XDG Global Shortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html). Display the granted binding and follow remapping events. If the portal supplies an activation token, use [XDG activation](https://wayland.app/protocols/xdg-activation-v1) to request focus. The compositor controls placement and activation. Accept a normal focused window when overlay positioning is unavailable.
2. **X11:** Register the shortcut on the active X display. Report conflicts, release the binding on exit and request activation through the window manager. Do not assume an X11 shortcut works globally under Wayland.
3. **Manual invocation:** If a shortcut is unavailable or declined, keep the application launcher entry and `dwight ui open` usable. Show how to assign that command to a desktop or compositor shortcut. Respect a refusal to grant focus; never repeatedly raise the window.
4. **Launch and paste:** Report launch acceptance separately from focus (`focused`, `not_focused` or `unknown`). Never repeat an accepted launch to obtain focus. If the desktop cannot identify and restore a paste target, leave Paste unavailable and offer explicit Copy. `Escape` dismisses even when the compositor handles focus restoration.

For example, a Wayland user without a shortcut portal can bind `dwight ui open`, search installed apps, launch one and copy a calculation. Lack of automatic paste affects only Paste.

## Glossary

**Resident app**:
The desktop app that keeps running when the palette closes. Its **core** coordinates search, sessions and permissions.
_Avoid_: Daemon

**Host**:
Dwight in its role of running plugins and authorizing services such as clipboard access.

Also used here:

- [Plugin, linked plugin and native plugin](plugins.md#glossary)
- [Session, snapshot, action binding, commit, submission and OS consent](core.md#glossary)
- [Root Search and trigger prefix](search.md#glossary)
- [Highlight pin and paste target](ui.md#glossary)
- [Caller scope](protocol.md#glossary)
- [Headless consent](configuration.md#glossary)

## Performance

Architecture owns no numeric latency target. It sets these system-wide requirements, and the linked docs own the numbers:

| Requirement | Measured in |
|---|---|
| Opening never waits for disk, plugins or another app. | [Warm open](ui.md#performance), also [with a stalled source and an unresponsive foreground app](performance.md#responsiveness-under-load) |
| Ordinary typing reaches the local catalog only, with no plugin queries or child starts. | [Many registered commands under load](performance.md#responsiveness-under-load), [local ranking](search.md#performance) |
| One accepted action produces at most one dispatch. Slow startup of another app never delays dismissal. | [Launch dismissal](ui.md#performance), [activation to dispatch](core.md#performance) |
| A hidden palette draws nothing and wakes only for events or deadlines. | [Hidden palette](ui.md#performance) |
| External clients never use [capacity reserved for the desktop](core.md#keeping-work-off-the-input-path). | [Control API](protocol.md#performance) |

If [extracting a service](#when-to-extract-a-service) is considered, compare lifetime, memory and input latency with the embedded design using the [extraction measurements](performance.md#additional-measurements).

## Testing

These cases cross component boundaries. Each component's own cases live in its doc. Cases involving the CLI, MCP, Calculator or Paste apply when those consumers are implemented.

| Scenario | Expected result |
|---|---|
| Disable the control listener in a test build, then type `term` and copy a calculation | Both interactive flows work. No edit, preview, confirmation or clipboard request needs a control connection. |
| Launch Dwight a second time, or run argument-free `dwight ui open` while it is running | The running app shows Root Search on the same desktop. One process owns the instance lock and the shortcut. |
| Run `dwight ui open` without an eligible desktop | Return `ui_unavailable`. No desktop switch and no second owner. |
| Dismiss the palette, then quit Dwight | After dismissal the menu-bar app, catalog and any active control endpoint stay available. After quit, workers and children have stopped, the shortcut is unregistered and the endpoint is closed. |
| Kill Dwight with focus, paste, confirmation or a mutation pending, then relaunch | Discard the pending work. Replay no mutation. |
| Relaunch with a stale control socket, then repeat with an active listener | The lock holder removes the socket only after checking the runtime directory and finding no listener. It never removes an active one. |
| Build the core, CLI and MCP adapter without Rune and run them without a display | The builds succeed. Core tests and pure CLI calculations run with no display connection. |
| Run a demo catalog and a deterministic test run beside real user data | Both use isolated data directories. No real desktop action runs. |
| Stall target inspection, dismiss, then reopen over another window | Opening and typing are unaffected. The late reply is discarded and no action targets the new foreground window. |
| Start under XWayland with `DISPLAY` set | Select the backend from the window connection Rune opened. Probe portal and compositor support separately. |

Verify signed startup, login launch, crash and restart on a real Mac with the [launch matrix](roadmap.md#macos-launch-matrix).
