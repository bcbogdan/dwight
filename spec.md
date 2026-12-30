# Dwight — Product & Technical Specification

> **Document Status:** Draft v2.9 (Rust · Client–Server Architecture · `anomalyco/rune` UI · Dwight Plugin SDK)
>
> **Scope:** Core daemon (`dwightd`), Rune command palette (`dwight-ui`), CLI, MCP, Dwight's Rust SDK and first-party modules: Root Search, App Launcher, File Search, Calculator, System Commands, Calendar, Emoji, Contacts, Clipboard History, Window Management, Snippets, Quicklinks and AI Chat.
>
> **Implementation status:** The workspace contains an experimental SDK, native plugin protocol v1 and the Hello example. §6 distinguishes this baseline from the proposed v2 contract. The daemon, clients, built-in modules, configuration and performance targets are planned.

---

## 1. Vision & Design Philosophy

**Dwight** is a native, keyboard-first desktop productivity platform built in Rust. On macOS, **`Cmd+Space`** opens Dwight in place of Spotlight. The CLI (`dwight`) and Model Context Protocol adapter (`dwight-mcp`) share the same daemon and plugins, with access determined by client policy.

Four architectural principles drive the design:

1. **Client–Server Separation:** `dwightd` owns indexing, ranking, plugin execution, policy and configuration. The GUI, CLI and MCP adapter share a local RPC protocol. The daemon authorizes host operations; the process that owns the relevant OS integration executes them (§2.2).
2. **Native Performance with `anomalyco/rune`:** The desktop client uses [Rune](https://github.com/anomalyco/rune) for GPU rendering, text, spring animations at the display's refresh rate, and headless rendering and tree inspection. Alternative clients can use the same daemon protocol.
3. **Plugin-first features:** First-party modules use Dwight's Rust SDK (`dwight-sdk`) in the main workspace. Custom Rust plugins use the same contract without recompiling the daemon. The daemon owns routing, policy and shared state.
4. **Adaptive Multi-Layout Interface:** The command palette dynamically morphs between multiple layout modes—from a minimal Raycast-style command bar (`compact`), to a structured list (`list`), to split-pane preview layouts inspired by **Telescope** (`preview`) and **Yazi** (`miller`), plus a `grid` layout for visual pickers. Plugins declare their default layout upon registration and can transition layouts dynamically when executing actions.

---

## 2. Client–Server Architecture & Monorepo Structure

### 2.1 High-Level System Architecture

![The Rune palette, CLI and MCP adapter share one local daemon. It manages sessions, ranks results, checks grants and connects built-in plugins, custom Rust executables and OS adapters.](docs/images/architecture.svg)

For example, the palette and CLI both send calculations to `dwightd`, which runs the same built-in calculator for each. The CLI can print the result without a desktop session. If the user chooses Copy in the palette, the daemon checks permission and sends the clipboard request back to that desktop client.

### 2.2 Daemon & Transport Specification (`dwightd`)

- **Lifecycle:** When launch at login is enabled, the OS starts `dwightd` and a hidden `dwight-ui` in the user's graphical session. The UI registers the shortcut as soon as it starts. Otherwise launch Dwight manually; CLI and MCP calls can start the daemon alone. `dwight ui open` may start the UI in an active desktop session. Ordinary headless calls never start it.
- **Recovery:** Hold one daemon lock per user and one UI lock per graphical session. A second launch forwards its intent to the existing instance. The login supervisor restarts crashed processes with backoff, stopping after three failures in a minute. Disable automatic restart on intentional quit. On a daemon restart the UI reconnects; on a UI restart discard pending focus, paste and confirmation requests. Never repeat an interrupted mutation.
- **IPC Transport:**
  - macOS: Prefer the OS-provided per-user temporary directory. Linux: prefer `$XDG_RUNTIME_DIR`. Create `dwight/dwightd.sock` beneath it. For the `/tmp/dwight-$UID/dwightd.sock` fallback, create or open the private directory without following symlinks. Verify user ownership and `0700` directory mode, reject symlinks at the socket path and use `0600` for the socket. Fail closed on unsafe paths.
  - Windows: Use `\\.\pipe\dwight-<user-SID>-daemon` with a local-only, user-only ACL.
- **Access:** Restrict IPC to the signed-in user. Fix the client context for the connection during initialization. Individual calls cannot override it. See §3.3 for the limits of same-user identity.
- **Framing:** Client protocol v1 uses JSON-RPC 2.0, one UTF-8 message per frame, prefixed by a four-byte big-endian byte count. Reject frames above 8 MiB before allocating the body. Page large result sets and chunk large previews. The native plugin protocol (§6.3) is versioned independently.
- **Handshake:** `initialize` is the first request. The client offers supported versions and features; the daemon returns the highest common version and agreed features. Only send negotiated event types. On incompatible versions, return `unsupported_version` with supported versions and close. Show an update/restart instruction; never replace a running daemon automatically to satisfy a mismatched client.
- **Requests:** `search`, `command.invoke`, `action.execute`, `preview.fetch`, `plugins.list`. `ui.open` and `ui.focus` are explicit, policy-checked requests. Return `ui_unavailable` when an eligible GUI cannot be reached.

#### OS ownership

| Responsibility | Executor | Contract |
|---|---|---|
| Global shortcut, foreground window, display, focus restoration | `dwight-ui` | Own the registration and saved target for this desktop session. On Wayland use the desktop portal where available and respect its consent and remapping decisions. |
| Clipboard and paste | `dwight-ui` | Execute approved requests against the originating desktop only. Paste requires a live target captured on open (§4.1). |
| Clipboard monitoring and window placement | `dwight-ui` | Observe permitted clipboard changes only while capture is enabled. Resolve window handles and apply bounds in the originating graphical session. Never send native handles to plugins. |
| Native calendar and contacts | `dwight-ui` | The desktop app owns OS consent and calls the native APIs. Ask for initial consent only in an explicit user flow. Headless reads require a running, authorized bridge. |
| App discovery and launch, files, remote calendar feeds, system controls | `dwightd` | Use `dwight-os` under the user's grants. Delegate steps requiring a window or compositor connection to the originating UI. Report launch success separately from observed focus (§2.4). |
| Confirmation | `dwight-ui` or interactive CLI | The daemon creates a single-use request bound to the operation, target, arguments and caller. Only the local CLI may use its own terminal; MCP always needs the desktop confirmation surface. |

`dwightd` checks grants for every operation and routes desktop work over the connected UI's bidirectional RPC channel. A missing bridge returns `ui_unavailable`, missing OS consent returns `permission_denied`, and an unavailable confirmation surface returns `confirmation_required`. No silent fallback to a different process or desktop.

#### Session state and streaming

| Owner | State and responsibilities |
|---|---|
| `dwightd` | Session and navigation stack, committed query per view, resolved layout, ranked items and stable IDs, preview content, plugin work, policy and execution |
| `dwight-ui` | Draft input, IME composition, caret, focus, highlighted item, scroll position, rendering and animation. Moving the highlight never waits for RPC. |

The **revision** identifies which query a response belongs to. The **sequence** orders updates within that revision. In this example, typing the final `m` makes the results for `ter` obsolete. A missing update for `term` requires a fresh snapshot.

![The palette discards a late patch for revision 7. When sequence 2 arrives before sequence 1 for revision 8, it pauses actions and requests a replacement snapshot.](docs/images/search-stream.svg)

1. **Open and navigate.** `session.open` returns a `session_id` and a full active-view snapshot. `session.push`, `session.pop` and `session.set_layout` return a fresh snapshot with a new `view_id` for each activation, including a return to a previous view. Preserve the prior query on the stack. `session.close` or disconnect releases the session and cancels outstanding reads.
2. **Query.** For each committed edit, the client increments `revision` within the active view and sends `session.query` with the full text. The daemon rejects older revisions. The initial response is a snapshot at `sequence: 0`, possibly empty and loading. Only apply responses for the latest `(session_id, view_id, revision)`.
3. **Update.** The daemon merges complete plugin snapshots into the active view. Each `view.patch` carries the same three identifiers, the next consecutive `sequence` and ordered operations: upsert or remove by stable item key, replace display order, or update loading, widget and error state. Keys include plugin, command and item ID. Apply each patch atomically. Ignore duplicates; on a gap, suspend actions and request `session.snapshot`. The replacement snapshot includes the last applied sequence; resume with the next sequence.
4. **Preview.** After a 25 ms dwell on a lazy preview, send `preview.fetch` with the active identifiers and item key. Each `preview.chunk` also carries the originating request ID, a zero-based chunk index and a final flag. Accept only the current selection's request in order. Discard incomplete content on a gap and refetch if still selected. Inline previews render immediately.
5. **Cancel and recover.** Send `$/cancelRequest` with the original JSON-RPC ID for unfinished requests. A newer revision supersedes all work for the previous one, including updates after its initial response. Cancellation is best effort; both ends discard stale output. Keep at most one pending replacement query per view while a sequential plugin is busy. Cap queued outbound data at 16 MiB per connection; coalesce pending patches into a `view.snapshot`, cancel obsolete previews and disconnect peers that cannot drain replies. On reconnect, initialize again, open a fresh session and resubmit only the current safe read. Never replay actions automatically.

`action.execute` includes the session, view, revision, stable item key, item generation and action ID. Increment the generation when the item's action targets or values change, never for a position change alone. Resolve the exact displayed item again and reject stale, changed or undeclared actions before dispatch. Use JSON-RPC errors with a numeric `code`, display-safe `message` and `data` containing `kind` and `retryable` (e.g. `cancelled`, `stale_view`, `permission_denied`, `confirmation_required`, `timeout`, `plugin_unavailable`). If the connection drops during a mutation, report `outcome_unknown` and let the user verify it.

#### Action effects and navigation

- Serialize navigation commits per session. A successful interactive action returns data and an `effect_id` when effects were accepted. Deliver the effects once via `session.effects` with that ID, a consecutive session-wide `event_seq`, source view and revision, ordered effects and, for navigation or refresh, the resulting full snapshot. Send this event before patches for the new view. The client never independently applies the raw plugin outcome.
- Validate the whole effect list before committing. Allow at most one `PushView`, `PopView`, `SetLayout`, `Refresh` or `CloseOverlay`, placed last. A toast may precede it. A refresh issues a new activation. Reject invalid destinations and never apply navigation or close to a superseded source view. Report any already-completed OS operation separately.
- Ignore duplicate events. On a gap, fetch `session.snapshot`, including the current `event_seq`, and restore authoritative state without replaying transient effects. When the client initiates a transition, buffer edits made after dispatch. On success, apply those edits to the destination's initial text and send one full `session.query` with the new `view_id`; on failure, apply them to the original view. For `CloseOverlay`, discard the buffer. Cancel pending activation on any transition.

### 2.3 Monorepo Layout (Rust Cargo Workspace)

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
├── plugins/                          # First-party modules (dogfooded via dwight-sdk)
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
└── docs/
    ├── protocol.md
    └── plugin-authoring.md
```

### 2.4 Platform support

macOS is the first desktop target. Linux is the next portability target, with Wayland and X11 tested separately. Windows remains planned. These are design requirements; desktop support is advertised only after the checks in §8 pass for a named environment.

#### Shared code and native adapters

- **Shared Rust code:** Keep search, ranking, policy, sessions, command IDs, layout definitions and plugin behavior in the shared crates. The daemon, CLI and MCP adapter must build and run without Rune, a display server or an active desktop session. `dwight calc` must work over SSH with no desktop integration installed.
- **Build-time selection:** `dwight-os` defines small interfaces for app catalogs, launch, file operations and system controls. Use target-specific Cargo dependencies and Rust `cfg` attributes in adapter modules and startup code. Inject implementations at startup. Keep native window handles, events and focus logic in the `dwight-ui` desktop bridge. Tests can supply fake implementations of either interface.
- **Runtime selection:** The UI reports the active window backend and available operations when it connects. The daemon combines this with its own adapters per desktop session. On Linux, select Wayland or X11 using the window connection Rune actually opened. Probe portal and compositor support independently; the presence of `DISPLAY` alone is ambiguous under XWayland.

#### Operation availability

The daemon tracks **support**, **authorization** and **current availability** separately. For example, a desktop may support clipboard writes while lacking a way to paste into a verified target. Both actions still require their own grants.

| Condition | User-facing behavior | Direct request |
|---|---|---|
| No implementation for the current OS or desktop | Omit the unavailable action and expose any supported alternative, such as Copy | `unsupported_platform` |
| Policy or OS consent denies the operation | Explain the restriction in settings; offer consent only when permitted | `permission_denied` |
| Operation needs a desktop but no matching UI is connected | Keep headless commands usable and offer to open Dwight locally | `ui_unavailable` |
| A desktop service is temporarily unavailable | Preserve the current view and offer retry for safe reads | `service_unavailable` |

Expose available operation names through the proposed v2 `Context` alongside effective grants (§6.2). Plugins use these names to build actions. `dwightd` filters unavailable actions and MCP tools before discovery and rechecks every request at dispatch. On UI disconnect, permission revocation or service changes, refresh affected views and invalidate pending activations. Never silently substitute one action for another or route desktop work to a different login session.

#### Desktop integrations

| Area | macOS | Linux | Windows |
|---|---|---|---|
| Launch at login | Per-user login item or LaunchAgent | XDG autostart for the UI; optional systemd user service for the daemon, with lazy startup available | Per-user startup registration |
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

---

## 3. Client Contexts (GUI, CLI, MCP)

The daemon applies the caller's policy to discovery, queries, previews and execution. Commands declare which clients they support. Headless callers receive structured data or an explicit error if interaction is required.

### 3.1 Native GUI Client (`dwight-ui` on `anomalyco/rune`)

- **Frameless Overlay Window:** Keep the renderer warm. Use the active desktop and full-screen spaces where the OS permits. Document platform fallbacks in Phase 0. Opening, dismissal and focus rules are defined in §4.1.
- **Headless Verification Mode:** Drive scripted input against a live or mocked daemon, inspect the Rune element tree, and compare PNGs under fixed rendering conditions. Test OS shortcuts, accessibility and focus separately on real desktops.
- **Thin Client Responsibility:** Maps the SDK's `View` data and daemon updates to Rune elements, manages local focus, selection, scrolling and animations, and dispatches actions by ID. Only `dwight-ui` depends on Rune.

### 3.2 CLI Client (`dwight`)

The CLI connects to `dwightd` over the local socket. The canonical command ID is `plugin_id:command` (e.g. `@builtin/contacts:search`); an action adds `:action_id`. Only the CLI expands `contacts:search` to `@builtin/contacts:search`. Custom commands require the full plugin ID. Colons are reserved separators. RPC, policy, logs and stored references always use canonical IDs.

`dwight run` maps arguments to `command.invoke` using the command's declared parameter names. `--args-json` accepts the full input object instead. `--json` writes only the validated result data to stdout. Return nonzero on errors, with diagnostics on stderr. A destructive operation requires a fresh interactive terminal confirmation showing the target and arguments. Piped or unattended calls fail with `confirmation_required`; no blanket `--yes` override.

```bash
# Instant natural-language calculation
dwight calc "32% of 540"                         # -> 172.8
dwight calc "5pm ldn in sf" --json

# Root search & file search from terminal
dwight search "visual studio" --json
dwight files "LayoutEngine" --dir ~/projects --content --limit 20

# Execute permitted commands with headless support
dwight run @builtin/system-commands:audio-output --args-json '{"device":"AirPods Pro"}'
dwight run calendar:next --json
dwight run @builtin/contacts:search --args-json '{"query":"Alex","field":"email"}'

# Manage built-in and custom plugins
dwight plugins list
dwight plugins disable @builtin/contacts
dwight plugins reload com.user.git-branches

# Drive the native GUI overlay remotely (e.g. from tmux, Karabiner, or window manager)
dwight ui open --plugin @builtin/file-search --layout miller --arg ~/projects
```

### 3.3 MCP Server Adapter (`dwight-mcp` / `dwight mcp`)

The adapter runs over `stdio` when explicitly launched. Local Streamable HTTP is disabled by default; enabling it requires loopback binding, authentication and origin validation. Starting `dwightd` alone opens no HTTP listener.

**Trust boundary:** One global `[mcp]` policy applies to all adapter clients and transports in this release. It limits operations available through Dwight's MCP interface. Local IPC identifies the OS user; it cannot establish that a same-user process really is the CLI or adapter. Software with independent shell or configuration access retains the user's privileges outside this policy. Native plugins run with the same limitation (§6.4).

| Surface | Default when MCP is running | Required scope |
|---|---|---|
| `dwight_calculate` | Allowed | Local calculations and cached rates only; no history, copying, paste or network refresh |
| `dwight_apps_list` | Allowed | Installed app names and IDs only |
| `dwight_search` | Allowed | Only providers and fields already available to this caller; no private history or personalized ranking |
| `dwight_file_search`, `dwight_file_preview` | Off | Separate grants and explicit directory roots; content search also requires preview access |
| `dwight_calendar_agenda`, `dwight_contacts_search` | Off | Per-tool opt-in, limited to selected calendars or contact fields |
| `dwight://plugins`, `dwight://apps/running`, `dwight://calendar/today` | Off | Per-resource grant plus permission to read the underlying data |
| `dwight_app_launch`, `dwight_clipboard_copy`, `dwight_ui_open`, `dwight_system_command` | Off | Explicit tool and action grants; UI control also requires `allow_ui_control` |
| Clipboard History, Window Management, Snippets, Quicklinks and AI Chat | Unavailable initially | Desktop-only commands. Exclude their private data, action targets and results from MCP search, resources and follow-up actions. `dwight_clipboard_copy` confers no read access. |
| Third-party commands | Off | Trusted plugin plus an explicit grant for that plugin ID and command |

**Enforcement:** `expose_to_mcp = true` makes an invokable command eligible for publication. Require input and output schemas (§6.2). `dwightd` intersects global MCP grants, enabled plugins, command capabilities, OS permissions and resource scope. Explicit denials win. Missing or unknown grants deny access. Trusting a native binary is separate from granting MCP access. Show the native privilege warning when approving a third-party command.

![Three MCP examples: reject a missing grant without prompting, require fresh desktop confirmation for a permitted protected action, or return only names and IDs for an app listing.](docs/images/mcp-policy.svg)

- Apply policy before provider fan-out, including aliases, fallbacks and widgets. Filter tool listings, returned fields, counts, previews, resources and follow-up actions using the same scope. Resolve paths including symlinks before checking allowed roots. Recheck on each use and invalidate affected cached results and preview tokens on revocation.
- For destructive actions such as power changes, trash operations and shell execution, require both an explicit grant and a fresh user confirmation bound to the exact operation and arguments. If no UI can confirm, return `confirmation_required` without executing. A prompt cannot override a denial.
- Exclude raw queries, paths, preview bodies, contact details, clipboard contents and calendar data from default logs. MCP requests do not update personal search or calculator history. Keep interactive frecency and history local, with controls to disable collection and clear stored data.

---

## 4. Command Palette UX & Multi-Layout Engine

### 4.1 Invocation, Navigation & Keybindings

**macOS default: `Cmd+Space`.** Dwight replaces Spotlight as the launcher. If Spotlight owns the shortcut, onboarding guides the user to **System Settings → Keyboard → Keyboard Shortcuts → Spotlight → Show Spotlight search** to disable or reassign that binding, then retries registration. Spotlight indexing stays enabled for File Search. If registration still fails, show the conflict and offer Retry, Remap or Skip. Keep `dwight ui open` available throughout setup.

The global shortcut is configurable and can be disabled. Windows and Linux retain `Ctrl+Shift+K` as the suggested binding. On Wayland display the binding granted by the portal. Reject conflicting bindings in overlapping contexts and show the active shortcut in live hints. `Mod` means `Cmd` on macOS and `Ctrl` elsewhere.

**Default navigation:** `Ctrl+K` moves the highlight up and `Ctrl+J` moves it down, just like `↑` and `↓`. Use Control on every platform, including macOS. These shortcuts work in search and results under every Vim navigation setting, including Off. They preserve focus, query text and caret position.

**Dispatch order:** The registered global toggle opens or dismisses the overlay. Inside the overlay, the first applicable context handles the key once:

| Context | Keys and behavior |
|---|---|
| Active IME composition | Let the IME handle text, arrows, `Enter` and `Escape`. Send only committed text. Edit by grapheme cluster. |
| Dialog, Action Panel or inline control | Use the control's own navigation and activation. In the Action Panel, `Ctrl+K` / `Ctrl+J` move the action highlight only. Snippet fields, Quicklink prompts and the chat composer own their text input, including plain Vim keys. `Escape` cancels or closes the innermost transient surface and restores its previous focus. |
| Search field | `←` / `→` move the caret. `↑` / `↓` and `Ctrl+K` / `Ctrl+J` move the result highlight. These bindings take precedence over platform editing commands in search. Preserve other editing shortcuts. |
| Results | Arrows navigate rows or grid cells. In Miller columns, `←` ascends and `→` descends or opens a leaf. `Space` toggles Quick Preview where supported. Apply the Vim navigation setting below before routing printable input to search. |
| `Escape` in search or results | In Modal, leave Insert first. Otherwise follow the standard sequence below. |
| Remaining palette keys | `Tab` / `Shift+Tab` move focus. `Mod+.` toggles actions, `Mod+L` cycles supported layouts, `Mod+[` pops a view. `Enter` / `Shift+Enter` invoke the highlighted item's primary / secondary action when available. |

The standard `Escape` sequence clears a nonempty query, otherwise pops a nested view, otherwise dismisses at root. Each press performs one step. Plugins may add shortcuts through the host's binding registry; reserved keys and editing behavior take precedence.

#### Vim navigation

**Settings → Keyboard → Vim navigation** controls `global.vim_navigation` (§7). Show the active bindings beside each option. For example, in **Modal**, type `term`, press `Esc` to keep the query, use `j` to select the next match, then press `Enter` to launch it.

| Option | Behavior |
|---|---|
| Off (`"off"`, default) | Printable text from results goes straight to search. Use the standard `Escape` sequence. |
| Results only (`"results"`) | `Tab` to results to use `h/j/k/l`. Other printable input still starts or resumes search. Keep standard `Escape` behavior. |
| Modal (`"modal"`) | Search focus means **Insert**; results focus means **Normal**. Show the mode in the footer and announce changes to screen readers. |

In **Insert**, type and edit normally, including literal `h`, `j`, `k` and `l`. `Esc` moves focus to results without changing the query, caret or highlight, even with no matches. In **Normal**, `i` or `/` returns to the saved caret without inserting a character. `Esc` follows the standard sequence. Unbound printable keys leave the query untouched. `Tab` and pointer focus changes update the mode too.

| Keys | Navigation with results focused |
|---|---|
| `j` / `k` | Move down / up one row, preserving the column where possible in a grid. |
| `h` / `l` | Move left / right in a grid. In Miller, ascend / enter a folder. `l` also enters Miller from a folder result. Never open a leaf with `l`; use `Enter`. Elsewhere these keys do nothing. |
| `gg` / `G` (Normal only) | Jump to the first / last selectable item already loaded in the active list, column or grid. |

Keep mode local to `dwight-ui`. In Modal, fresh Root Search always focuses search in Insert, overriding layout defaults. Other views start in the mode matching their initial focus. Preserve mode across layout switches and restore it with focus when returning to a view. IME composition, dialogs, inline controls and the Action Panel retain priority. Arrows, modified shortcuts and explicit activation remain available.

Cancel pending `Enter` on mode changes. Discard a pending `g` after 500 ms, on focus or view changes, or before handling a different key. Never send navigation keys as query text.

#### Fast typing and activation

![Pressing Enter before Root Search has results: an eligible local match can run once within 100 ms. A timeout requires another press, and further typing cancels the pending action.](docs/images/pending-enter.svg)

1. A committed edit clears the previous selection pin. Stale rows may remain visible while loading but cannot execute. For the new revision the untouched highlight follows the highest-ranked result until the user navigates, points at a row or presses `Enter`. Then pin its stable key across reordering.
2. With a current result, capture its key and action on keydown. If it disappears or changes before dispatch, cancel activation. Never substitute the next row. If there are no current results **and the query is pending**, retain at most one plain `Enter` for that session, view and revision for **100 ms**. Ignore key repeat. Never queue secondary actions.
3. Queue activation only in Root Search. Wait for `local_complete` (§5.1). Capture the top visible item once and dispatch only if it is a local match with an explicitly eligible primary action (`allow_pending_enter` in §6.4). Never queue destructive, confirmation-required or fallback actions. Cancel on further input, navigation, focus loss, a dialog, revision change, disconnect, an ineligible result, completed empty results or timeout. On timeout, leave results selectable and show “Press Enter to run” when ready. Later providers cannot trigger a second execution.

#### Focus, recovery and accessibility

- **Open:** Save the previously focused app and window when the desktop exposes them. Open fresh Root Search unless an explicit command was requested. Focus search in `compact`, `list` and `preview`; focus the active column in `miller` and tiles in `grid` so arrows work immediately. Printable input routes to search per the table above. Restore focus and selection on pop where possible. Where placement is supported, prefer the active window's display, then the pointer display, then the primary display. Clamp to its usable area and reposition on display removal. Otherwise accept compositor placement.
- **Dismiss:** Close the session and discard transient input. Restore prior focus when possible, except when the user has switched apps or an action has opened another target. Dismiss on external focus loss by default; owned dialogs and OS permission prompts do not count.
- **Paste:** Restore and verify the intended target before sending input. If temporary clipboard use is required, request read/write access, preserve supported formats and restore only if the clipboard is unchanged since Dwight wrote it. On failure or unavailable permissions, offer explicit Copy instead of pasting elsewhere.
- **Updates:** Preserve pinned selection, scroll anchor and caret during streaming. If the pinned item disappears, close its preview and highlight the nearest remaining row without activating it. Clear selection on empty results.
- **Feedback:** Distinguish loading, no matches, partial provider failure, permission denial and disconnection. Keep valid results usable during partial failure. Offer retry for failed reads, a permission settings link when relevant, and a visible reconnect state. Never present an error as an empty result.
- **Accessibility:** Expose names, roles, selection, focus and control values through platform accessibility APIs. Announce result counts and errors without moving focus. Provide visible focus, complete keyboard traversal, scalable text, high contrast and non-color status cues. Honor reduced motion by skipping spring transitions and animated scrolling.

---

### 4.2 Supported Layouts

All layouts share a consistent top input/breadcrumb header and bottom action/status footer. Rune's analytic springs animate window dimensions smoothly while keeping the top search bar vertically anchored (e.g., at 18% viewport height).

#### 1. `compact` — Base Simplified Raycast-Like Style

Minimal chrome, single-line rows, fast visual scanning.

```text
┌────────────────────────────────────────────────────────────────┐
│ 🔍  Search apps, files, commands, or calculate...    [⌘Space]  │
├────────────────────────────────────────────────────────────────┤
│  ┌──────────────────────────────────────────────────────────┐  │
│  │  32% of 540   ────────────────────────▶   172.8          │  │  <-- Optional inline hero/widget slot
│  └──────────────────────────────────────────────────────────┘  │
│  Applications                                                  │
│  ▸ [VS] Visual Studio Code               Application    ↵ Open │
│    [Tm] Terminal                         Application           │
│  System Commands                                               │
│    [🔒] Lock Screen                      System                │
├────────────────────────────────────────────────────────────────┤
│ ↵ Open   ⇧↵ Reveal                               Actions [⌘.] │
└────────────────────────────────────────────────────────────────┘
```

- **Dimensions:** ~680px wide × up to 440px tall (shrinks to fit results).
- **Best For:** Root Search, App Launcher, inline Calculator hero answers, quick System Commands.

#### 2. `list` — Standard Structured List Layout

Expanded vertical list supporting filter chips/dropdowns, collapsible section groups, 2-line rows, status tags, and inline controls (such as volume sliders).

```text
┌────────────────────────────────────────────────────────────────────────┐
│ 🔍  Filter events...                              [Today ▾] [All Cal ▾]│
├────────────────────────────────────────────────────────────────────────┤
│  TODAY — TUESDAY, DEC 29                                               │
│  ▸ 10:30 – 11:00   Weekly Architecture Sync             [Zoom]   In 8m │
│                    Backend Core · 6 attendees                          │
│    14:00 – 14:45   Design Review: Layout Engine         [Meet]         │
│                    Product & Eng · Room 4B                             │
│  TOMORROW                                                              │
│    09:00 – 09:30   1:1 with Alex                        [Zoom]         │
├────────────────────────────────────────────────────────────────────────┤
│ ↵ Join Call   ⇧↵ Copy Link   ⌘L Switch Layout            Actions [⌘.] │
└────────────────────────────────────────────────────────────────────────┘
```

- **Dimensions:** ~760px × 520px.
- **Best For:** Calendar agenda, System Controls / Audio Mixer, Calculator history, Plugin Manager.

#### 3. `preview` — Two-Pane Split Preview Layout (Telescope-Inspired)

Fuzzy search and result list on the left paired with a live, rich preview surface on the right.

```text
┌──────────────────────────────────────────────────────────────────────────────────────┐
│ 🔍  src/layout/                                            [Files ▾] [Content: Off]  │
├────────────────────────────────────┬─────────────────────────────────────────────────┤
│  Results (42)                      │  apps/dwight-ui/src/layout/engine.rs            │
│  ▸ [RS] engine.rs                  │  ─────────────────────────────────────────────  │
│    [RS] preview_pane.rs            │   1 │ #[derive(Debug, Clone, Copy, PartialEq)]  │
│    [RS] miller_columns.rs          │   2 │ pub enum LayoutMode {                     │
│    [MD] README.md                  │   3 │     Compact,                              │
│    [PN] wireframe.png              │   4 │     List,                                 │
│                                    │   5 │     Preview,                              │
│                                    │   6 │     Miller,                               │
│                                    │   7 │     Grid,                                 │
│                                    │   8 │ }                                         │
│                                    │  ─────────────────────────────────────────────  │
│                                    │  4.2 KB · Modified 12m ago · UTF-8              │
├────────────────────────────────────┴─────────────────────────────────────────────────┤
│ ↵ Open   ⇧↵ Reveal in Finder   ⌘L Cycle Layout (Miller)                Actions [⌘.] │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

- **Dimensions:** ~1040px × 620px (responsive cap at 85%×80% viewport), configurable split ratio (default `40% / 60%`).
- **Native Preview Renderers (in `dwight-ui`):** Syntax-highlighted code (Tree-sitter / Syntect), rendered Markdown, GPU-textured images, PDF page previews, structured metadata cards, directory summaries, and archive manifests.
- **Best For:** File Search (filename & grep), Contacts, Calendar event detail, Git/Doc plugins.

#### 4. `miller` — Three-Pane Column Preview Layout (Yazi-Inspired)

Spatial hierarchical navigation showing parent context, current directory/node children, and live preview simultaneously.

```text
┌────────────────────────────────────────────────────────────────────────────────────────┐
│ ~/projects/dwight/apps/dwight-ui/src/layout/                     🔍 Filter current...  │
├──────────────────┬─────────────────────────────┬───────────────────────────────────────┤
│ dwight-ui/src/   │ ▸ [RS] engine.rs            │  #[derive(Debug, Clone, Copy)]        │
│   components/    │   [RS] preview_pane.rs      │  pub enum LayoutMode {                │
│ ▸ layout/        │   [RS] miller_columns.rs    │      Compact,                         │
│   theme/         │   [RS] compact.rs           │      List,                            │
│   main.rs        │   [RS] mod.rs               │      Preview,                         │
│                  │                             │      Miller,                          │
│                  │                             │      Grid,                            │
│                  │                             │  }                                    │
│                  │                             │  4.2 KB · rwxr-xr-x · 12m ago         │
├──────────────────┴─────────────────────────────┴───────────────────────────────────────┤
│ ← Parent   → Enter/Open   ␣ Quick Preview   ⌘L Cycle Layout (Preview)    Actions [⌘.] │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Dimensions:** ~1120px × 640px, default column ratios `20% Parent / 35% Current / 45% Preview`.
- **Navigation:** With results focused, `←` ascends and `→` enters a child or opens a leaf. Typing in search filters the active column. See §4.1 for optional Vim keys.
- **Best For:** Hierarchical File Browsing, nested config/JSON/TOML trees, repository explorers.

#### 5. `grid` — Visual Tile Layout _(Supplementary)_

Responsive multi-column tile grid with 2D keyboard navigation and a footer metadata strip.

- **Best For:** Emoji & Symbol Picker, icon sets, color swatches.

---

### 4.3 Plugin-Controlled Layout Resolution

Plugins specify layouts both **declaratively at registration** and **dynamically on action execution**:

1. **Registration Default (`plugin.toml`):**
   ```toml
   [[commands]]
   name = "search-files"
   title = "File Search"
   kind = "view"
   capabilities = ["fs:index"]
   default_layout = "preview"
   supported_layouts = ["preview", "miller", "list", "compact"]
   split_ratio = [40, 60]
   ```
2. **Action-Time Dynamic Layout Selection:**
   An `ActionOutcome` can request a view change. `dwightd` validates the target command and layout before updating the session. Ratios come from command metadata or client defaults.
   ```rust
   // Example: Selecting a folder in Compact or Preview mode transitions into Yazi-style Miller columns
   ViewEffect::PushView {
       plugin_id: "@builtin/file-search".into(),
       command: "browse-dir".into(),
       args: json!({ "path": entry.path }),
       layout: Some(LayoutMode::Miller),
   }
   ```
   ```rust
   // Example: Mutating layout in place on the active view
   ViewEffect::SetLayout { layout: LayoutMode::Preview }
   ```

**Resolution and transitions:**

1. On entry, use an explicit request (`--layout` or `PushView.layout`), then a saved command override, plugin override, manifest default, or first supported layout, in that order. Intersect `supported_layouts` with client support. Skip unavailable defaults; reject invalid explicit requests or an empty intersection with `unsupported_layout`.
2. Resolve **before** calling `query`. Pass the result in `Query.layout` (§6.2). The experimental v1 `View.layout` is a rendering hint only. In v2 the daemon owns the layout; a returned snapshot cannot switch it.
3. After entry, the latest valid explicit change wins, whether from the user or a `SetLayout` effect for the current activation. Discard effects from older activations. Requery with the new layout and existing text, preserving the selected key when present. For Miller, return the parent column and current rows, using an empty parent only at the hierarchy root.
4. Preserve the layout across edits and restore it on pop. Cycling is temporary. “Save as default” writes a local per-command preference (§7); an explicit command override in `config.toml` takes precedence over that preference.

---

## 5. Core & First-Party Feature Modules

All features below—except the minimal Core Root Search Aggregator inside `dwightd`—are written as **first-party Rust plugins under `plugins/`** in the main repo using the same canonical `Plugin` trait / protocol used by custom plugins. Any built-in module can be disabled, customized, or replaced.

Each module lists the union of capabilities it can request. The daemon checks the subset needed for the current operation. For example, searching filenames needs `fs:index`, reading content needs `fs:read`, renaming needs `fs:write`, and trashing needs `fs:trash`. Denying a mutation leaves permitted reads available. Opening or revealing a resource uses `os:open`; copying uses `clipboard:write`; temporary clipboard-based paste also uses `clipboard:read` and `os:paste`. Platform-specific operations require OS support and consent. MCP adds the restrictions in §3.3.

Clipboard History, Window Management, Snippets, Quicklinks and AI Chat initially require the desktop client. Exclude their commands and private data from CLI and MCP discovery, search and invocation.

### 5.1 Root Search & App Launcher

#### Core Root Search Aggregator (`@core/root-search`)

- **Default Layout:** `compact` (user-overridable to `list` or `preview`).
- **Static discovery:** Index enabled command titles, aliases and keywords from manifests without launching plugins. Selecting a command opens its view or asks for the declared invocation inputs. A search match alone never executes a mutation.
- **Live providers:** A command may declare `[commands.root]` with `mode`, `prefix`, `min_chars`, `limit`, `deadline_ms` and `ranking`. Default `mode = "off"` indexes only metadata. `prefix` mode receives only the text after its trigger. `live` mode may receive unprefixed edits too. Third-party providers require a separate user opt-in per command and mode explaining what text they receive. Installation or MCP publication grants no live access.
- **Routing:** Resolve the longest explicit prefix first (`= ` calculator, `f ` files, `: ` emoji, `> ` system commands). Reject duplicate trigger assignments. A prefix routes exclusively to that permitted provider; a denied or unavailable provider never falls through to another. Apply `min_chars` to the remaining text in grapheme clusters. For regular searches, apply policy before sending text to any live provider. Empty queries run only explicitly enabled widgets.
- **Scheduling:** Call `query` with `scope = "root"`, the active root layout and the remaining budget. Here the provider supplies rows to Root Search; its own `supported_layouts` apply only when opening its dedicated view. Use defaults of two characters, ten items and 50 ms for declared providers unless overridden. Enforce the limit and deadline in the daemon, cancel superseded reads and discard late replies. Publish available results immediately. Mark `local_complete` once the manifest/app index and eligible local calculator have finished or hit their deadlines. External providers do not delay this marker or participate in queued activation.

| `ranking` | Merge rule |
|---|---|
| `host` | Run `nucleo` once over title, aliases and keywords of unfiltered candidates. Apply SQLite frecency only for local clients with history enabled. |
| `provider` | Preserve provider order in its labeled section, without re-filtering or comparing scores across plugins. |
| `answer` | Accept at most one exact answer, including its original expression and value. Place it in the hero slot without fuzzy filtering. `32% of 540` therefore retains `172.8`. |

Show an exact answer first, then host matches, then provider sections in configured order, then fallbacks. Break ties by canonical command and item ID. Give the built-in calculator first priority for competing answers. Only explicitly opted-in live providers can contribute unprefixed results. File Search requires at least two characters; Contacts requires the user's permission before receiving text.

- **Root Widget Slot:** Optional compact cards at the top of Root Search when the input is empty (e.g., Calendar's next meeting countdown).
- **Fallback Commands:** Configurable bottom fallback actions when no strong match exists (e.g., "Search Files for `<query>`", web search templates).

#### App Launcher (`plugins/app-launcher` — `@builtin/app-launcher`)

- **Default Layout:** `compact` (in Root Search); dedicated command supports `list` and `preview` (showing bundle metadata, memory, PID, version).
- **Index:** The daemon watches the app catalog and issues a read-only `query` with `scope = "catalog"` on startup and changes. The launcher obtains the catalog through `ListApps` and returns stable app IDs and searchable metadata for host ranking. Typing searches this cached snapshot locally. No user text is passed to catalog queries.
- **Capabilities:** `os:apps:read`, `os:apps:launch`, `os:process:manage`, `os:open`, `clipboard:write`.
- **Behavior:** Discover apps through the adapters in §2.4. On Linux, resolve `.desktop` entries by desktop file ID in XDG precedence order, honor visibility rules for the active desktop and launch through a desktop-entry-aware API. Show running indicators only when the OS can establish that state.
- **Actions:** Open/Focus (`Enter`), Reveal in file manager (`Shift+Enter`), Quit, Force Quit, Hide, Restart, Copy Path, Copy Bundle/App ID. Offer only operations available for that app and desktop.
- **CLI / MCP:** `dwight run app-launcher:open "Ghostty"` · `dwight_apps_list` / `dwight_app_launch`.

---

### 5.2 File Search (`plugins/file-search` — `@builtin/file-search`)

- **Default Layout:** `preview` (Telescope 2-pane)
- **Supported Layouts:** `preview`, `miller` (Yazi 3-pane), `list`, `compact`
- **Capabilities:** `fs:index`, `fs:read`, `fs:write`, `fs:trash`, `os:open`, `clipboard:write`.
- **Engine:** The portable baseline is an `ignore`-aware walker, `notify` filesystem watchers and `grep-searcher` for optional content search. Reconcile missed events with a rescan. Spotlight `MDQuery` and Windows Search can supplement this index. All sources honor the same allowed roots and exclusions.
- **Modes & Filters:** Filename fuzzy mode (default), Path/Directory traversal mode (triggered by typing `~/`, `/`, or switching to `miller`), Content grep mode; filter chips (`All`, `Folders`, `Code`, `Documents`, `Images`, `Recent`).
- **Root Search Integration:** Contributes top files/folders when query length ≥ 2. With results focused, `→` on a folder opens `miller` rooted at that directory. The same action is available from the Action Panel.
- **Actions:** Open (`Enter`, or descend into folder in `miller`), Reveal in file manager (`Shift+Enter`), Open With…, Open in Terminal/Editor, Copy Path, Copy File, Quick Rename, Move to Trash, Cycle supported layouts (`Mod+L`). If selection in the file manager is unsupported, offer “Open containing folder” by name.
- **CLI / MCP:** `dwight files <query> [--content] [--dir <path>] --json` · `dwight_file_search` / `dwight_file_preview`.

#### Switching files during a lazy preview

When the highlight moves from file A to file B, the palette immediately stops accepting chunks for A. Cancellation saves work, but a chunk may already be in transit. The request ID lets the palette discard it even if B is still loading (§2.2).

![After 25 ms on file B, the palette requests preview 42. A late chunk for file A’s cancelled request 41 is discarded. Only the ordered chunks for B appear in the preview.](docs/images/preview-selection.svg)

---

### 5.3 Natural-Language Calculator (`plugins/calculator` — `@builtin/calculator`)

- **Default Layout:** Inline Root Hero Card in `compact`; dedicated history/breakdown view in `list` or `preview`.
- **Supported Layouts:** `compact`, `list`, `preview`
- **Capabilities:** `clipboard:read`, `clipboard:write`, `os:paste`, `network:rates` (optional background rate refresh).
- **Parser & Evaluator (Pure Rust):**
  - **Arithmetic & Scientific:** Precedence, parentheses, exponents, roots, trig, logs, constants, bitwise & radix conversions (`0xff to dec`, `42 in bin`).
  - **Percentages:** `32% of 540`, `120 + 18%`, `85 is what % of 200`.
  - **Units:** Length, mass, temperature, volume, area, speed, data sizes (`10ft in m`, `72F to C`, `250MB in GiB`).
  - **Currency:** Fiat + optional crypto (`$150 in EUR`, `4500 JPY to USD`) with cached rates and timestamp badge. Offline conversions require a populated cache; show the rate age or return `rates_unavailable` when missing. Other calculations work offline.
  - **Time Zones & Date Math:** `5pm ldn in sf`, `now in tokyo`, `3 weeks from today`, `days until Dec 31`, Unix epoch conversions.
- **Actions:** Copy Result (`Enter`), Paste into Active App (`Shift+Enter`), Copy Full Expression, Copy Raw Value, Open History (`list`).
- **CLI / MCP:** `dwight calc "32% of 540"` · `dwight_calculate`.

---

### 5.4 System Commands (`plugins/system-commands` — `@builtin/system-commands`)

- **Default Layout:** `compact` (inline in Root Search); `list` for interactive hubs (Audio Mixer, Bluetooth Devices, Power Menu).
- **Supported Layouts:** `compact`, `list`, `preview`
- **Capabilities:** `system:power`, `system:audio`, `system:display`, `system:storage`, `system:network`, `fs:trash` (emptying trash).
- **Command Groups:**
  - **Power & Session:** Lock Screen, Sleep, Sleep Display, Screen Saver, Log Out, Restart, Shut Down, Hibernate _(confirmation required for destructive actions)_.
  - **Audio & Media:** Play/Pause, Next/Previous Track, Mute/Unmute, Set Volume (`volume 40`), Switch Audio Output/Input, Per-App Volume Mixer (`list` layout with interactive sliders where OS-supported).
  - **Display & Appearance:** Dark/Light Mode toggle, Do Not Disturb, Display Brightness, Night Shift.
  - **Maintenance & Connectivity:** Empty Trash (confirmed), Toggle Hidden Files, Eject Volumes, Toggle Wi-Fi/Bluetooth, Connect Paired Bluetooth Device.
- **CLI / MCP:** `dwight run system-commands:dark-mode toggle` · opt-in `dwight_system_command` (destructive power commands blocked in MCP by default).

---

### 5.5 Built-in Micro-Utilities

#### A. Calendar / My Schedule (`plugins/calendar` — `@builtin/calendar`)

- **Default Layout:** `list` (agenda grouped by Today / Tomorrow / Upcoming); `preview` shows full event notes, attendees, status, and meeting link.
- **Supported Layouts:** `list`, `preview`, `compact`
- **Capabilities:** `os:calendar:read`, `os:open`, `clipboard:write`, `fs:read` (local ICS), `network:calendar` (remote ICS/CalDAV).
- **Features:** Native OS calendar bridge (EventKit on macOS, ICS/CalDAV cross-platform), automatic conference link extraction (Zoom, Meet, Teams, Webex, custom regex), and optional **Root Search Widget** showing the next upcoming event with one-keystroke join.
- **Actions:** Join Meeting (`Enter`), Open in Calendar, Copy Meeting Link, Copy Summary.
- **CLI / MCP:** `dwight run calendar:today --json` · `dwight_calendar_agenda` + resource `dwight://calendar/today`.

#### B. Emoji & Symbol Picker (`plugins/emoji-picker` — `@builtin/emoji-picker`)

- **Default Layout:** `grid` (category tabs + dense tile matrix + footer inspection bar showing enlarged glyph, Unicode name, codepoint, and shortcode).
- **Supported Layouts:** `grid`, `list`, `compact`
- **Capabilities:** `clipboard:read`, `clipboard:write`, `os:paste`.
- **Features:** Fuzzy search across Unicode names, CLDR keywords, shortcodes (`:rocket:`), math/arrow/currency symbols, skin tone preference, and frequently used pinning.
- **Actions:** Paste into Active App (`Enter`), Copy Character (`Shift+Enter`), Copy Shortcode, Copy Codepoint, Pin Favorite.

#### C. Contacts (`plugins/contacts` — `@builtin/contacts`)

- **Default Layout:** `preview` (left: searchable contact list; right: structured contact card with avatar/initials, organization, phone numbers, emails, addresses, quick actions).
- **Supported Layouts:** `preview`, `list`, `compact`
- **Capabilities:** `os:contacts:read`, `clipboard:write`, `os:open`.
- **Root Search Integration:** Surfaces matching contacts inline in `compact` Root Search; `Enter` opens the contact card in `preview` (or copies primary email if configured).
- **Actions:** Copy Email, Copy Phone, Compose Email (`mailto:`), Call/Message, Open in Native Contacts App.
- **CLI / MCP:** `dwight run contacts:search "Alex" --json` · `dwight_contacts_search`.

### 5.6 Clipboard History (`@builtin/clipboard-history`)

**Find something copied earlier.** Open Clipboard History, filter local entries by text, and inspect the selected entry in `preview`. `Enter` copies it; the Paste action first verifies the original destination (§4.1). Offer Pin, Unpin, Delete, Pause Capture and Clear All. Confirm clearing pinned entries.

- **Capture:** Off by default. Require separate `clipboard:monitor` consent in the desktop app. Observe plain text only, skip Dwight's own temporary writes and entries marked confidential or transient, and honor app exclusions before storing anything. If the desktop cannot enforce an exclusion, suspend capture and explain why. Warn users that some applications leave sensitive text unmarked.
- **Retention:** Keep a per-session memory buffer of up to 100 entries, including pins. Move duplicate text to the front and evict the oldest unpinned item first. If all slots are pinned, skip new entries. Pause preserves existing entries. Disabling capture, revoking consent or ending the desktop session clears the buffer, including pins. Do not write contents to disk, logs or Root Search.
- **Access:** Only the dedicated desktop view can search history. Copy requires `clipboard:write`; Paste requires `os:paste` and the clipboard grants in §4.1. A desktop that cannot monitor the clipboard can still support explicit Copy.

### 5.7 Window Management (`@builtin/window-management`)

**Arrange the window that was active before Dwight opened.** Search for “Left Half”, “Top Right”, “Center”, “Maximize”, “Next Display” or “Restore”. Show the target app, window and display in the action subtitle. Support halves, quarters and moving between displays from the palette or a user-assigned shortcut.

- **Target:** The desktop bridge captures a session-scoped window reference before showing the overlay. Require `os:windows:read` to inspect it and `os:windows:manage` to change it. Revalidate the same window and display at execution. If either disappears, cancel and ask the user to select a target again.
- **Placement:** Compute bounds in logical coordinates within the display's usable area. Respect minimum sizes, scaling, docks and menu bars. Save the previous bounds only after a successful change. Restore applies to that window and clamps the saved bounds to a remaining display.
- **Availability:** On macOS explain Accessibility consent before requesting it. On Linux probe the window manager or compositor; omit unsupported placements. A refusal leaves the target unchanged and the palette usable. Never move Dwight itself.

### 5.8 Snippets (`@builtin/snippets`)

**Insert reusable text.** Create a named snippet with a body and optional keyword. Search names or keywords, then preview the expanded text. For `Hi {name}, thanks for the update!`, prompt for `name` once and substitute every occurrence. Keep field values local to this invocation.

- **Editing:** Support create, edit, duplicate and delete in the dedicated view. Require unique keywords. Treat placeholders as plain text fields; reject malformed templates with a field-level error. Never evaluate code or expand text from global keystrokes.
- **Actions:** `Enter` copies the finished text with `clipboard:write`. Offer Paste with `os:paste` and the clipboard grants in §4.1 only when the target can be verified. Cancelling a prompt leaves the clipboard unchanged.
- **Storage:** Keep definitions in the module's local data directory. Expose only opted-in names and keywords to desktop Root Search. Exclude snippet bodies and field values from ranking history, logs and other clients.

### 5.9 Quicklinks (`@builtin/quicklinks`)

**Open a saved destination with parameters.** Save a title, optional keyword and HTTPS URL template. For example, `issues` can open `https://github.com/bcbogdan/dwight/issues?q={query}`. Select the entry, supply the missing query, inspect the resolved host and URL, then press `Enter` to open it in the default browser. A fixed URL needs no prompt.

- **Resolution:** Validate the template on save. Allow placeholders only in path segments and query values. Encode each supplied value for its position so `a&b` remains one search term. Parse the final URL again and require the original scheme, host and port. Reject embedded credentials, script URLs and shell commands.
- **Actions:** Open requires `os:open`; Copy URL requires `clipboard:write`. Typing, previewing and cancelling never contact the destination. Report browser handoff failures without retrying.
- **Storage:** Keep definitions local. Only opted-in titles and keywords appear in desktop Root Search. Never log resolved URLs or retain prompt values in search history.

### 5.10 AI Chat (`@builtin/ai-chat`)

**Ask a question without leaving the palette.** Open a dedicated conversation view. Show the selected provider and model above the composer. `Enter` sends the message, `Shift+Enter` inserts a newline and Stop cancels the active reply. During composition the IME has priority. Offer Copy Response, Retry and New Chat.

- **Setup and scope:** Off by default. Choose a local or remote model endpoint and grant `network:ai` for that provider. Store credentials in the OS credential store. Before the first remote send, explain that the provider receives the submitted message and prior turns in this conversation. Changing providers starts a fresh conversation.
- **Privacy:** Root Search never sends text to a model. Include only messages submitted in this chat. No automatic clipboard, file, contact or history access. Treat replies as display text; never invoke commands, plugins or MCP tools from model output. Copy requires `clipboard:write`.
- **Streaming:** The daemon starts generation only on explicit Send or Retry. Bind each stream to its conversation and request ID. Render ordered deltas, mark partial responses on interruption and discard late chunks after Stop, dismissal or New Chat. Never silently retry a billable request. Keep turns in memory until the view closes; omit message bodies and credentials from logs.

---

## 6. Dwight Rust SDK

### 6.1 Public API and deployment

Dwight owns the plugin API. Authors depend on `dwight-sdk`, implement its async `Plugin` trait, and build views through `dwight_sdk::ui`. They can use native Rust libraries and OS APIs. The renderer can change independently of the plugin API.

| Crate | Responsibility |
|---|---|
| [`dwight-sdk`](crates/dwight-sdk/src/lib.rs) | Plugin trait, request and outcome types, UI imports and `serve` entrypoint |
| [`dwight-ui-sdk`](crates/dwight-ui-sdk/src/lib.rs) | Typed builders for layouts, rows, previews and actions |
| [`dwight-protocol`](crates/dwight-protocol/src/lib.rs) | Shared serializable types and versioned native plugin calls |

Built-in crates link into `dwightd` and implement `Plugin` directly. Custom plugins ship as native Rust executables per OS and architecture. Their `main` calls `dwight_sdk::serve(plugin).await`. The process boundary carries data and stable IDs; callbacks, renderer handles and Rust ABI types stay inside their owning processes.

Distribute native plugin builds by Rust target triple, including the Linux libc ABI where applicable. Keep the same plugin ID, command IDs and protocol across builds. The installer selects a compatible artifact before launch; if none exists, mark only that plugin unavailable. A matching build still needs local trust approval and protocol negotiation. Optional desktop features are discovered per session (§2.4).

### 6.2 Commands, views and host operations

**Current SDK (v1):** `Context` carries the command, working directory and JSON arguments. `query` returns a `View` for `Query { text }`. Optional `preview` and `execute` handlers resolve a token or an `(item_id, action_id)` pair. The example below uses this API.

```rust
use dwight_sdk::ui::{View, action, preview, row, text};

fn greetings() -> View {
    preview([row("es", "Hola")
        .preview(text("Hola, Dwight!"))
        .action(action("choose", "Choose greeting"))])
}
```

**Proposed SDK (v2):** Commands declare `kind = "view"`, `"invoke"` or `"both"`. `Context` adds a request-scoped host handle, deadline and cancellation token. The daemon supplies the registered command, validated arguments, caller's working directory when allowed, `available_operations` for the current session and effective grants. A plugin cannot supply its own caller identity or grant set.

| Handler | Input | Result |
|---|---|---|
| `query(ctx, query)` | `text`, `scope` (`root`, `command` or `catalog`), resolved `layout`, `limit`, optional `cursor` and `filters` | Read-only `View` snapshot; required for `view` and `both` |
| `preview(ctx, token)` | Opaque token scoped to the source item and revision | Read-only `Preview`; required for lazy previews |
| `execute(ctx, action)` | Host-resolved `item_id`, `action_id` and validated control input, if any | `ActionOutcome`; required for actionable rows |
| `invoke(ctx)` | Structured `ctx.args` without a view or item ID | `ActionOutcome`; required for `invoke` and `both` |

`command.invoke { command_id, args }` dispatches directly to `invoke`. Require JSON Schema `input_schema` and `output_schema` for every invokable command. Validate input before dispatch and `ActionOutcome.data` before delivery. A view-only command returns `not_invokable`. No synthetic query, guessed primary action or UI session is needed. A mutating command must bind to a declared headless action via `invoke_action`; resolve and authorize it before dispatch. Plain invocations are read-only by default.

`ActionOutcome` contains JSON `data` and ordered `ViewEffect`s. Only interactive sessions receive effects (§2.2); CLI and MCP return the validated data and never open a window implicitly. A failed operation returns a typed error instead of success data or a success toast.

#### View model

- **Phase 1:** `View` has optional `hero`, ordered `sections`, `parent` rows for hierarchies and optional `next_cursor`. Each section has a stable ID, optional heading and rows. A flat list maps to one untitled section. The hero is an actionable item with `expression` and `value`. Items have stable IDs, title, optional subtitle and icon, keywords, ordered text/badge accessories, child indicator, optional inline or lazy preview and ordered action references. First and second actions are primary and secondary. Validate IDs across the entire command, including the hero.
- **Phase 3:** Negotiate `filters`, `preview_media` and pagination. A filter has an ID, label, options and selected value; changing it sends a new query revision with validated filter values. Use opaque cursors bound to query, sort order, directory generation and caller scope. Restart paging on invalidation. Image/PDF previews use bounded, typed chunks with a media type and total size; reject unsupported or oversized media before decoding. Default to metadata above 16 MiB. Cache decoded previews in memory by caller scope, item, content version and renderer settings; evict on change, revocation or session end.
- **Later extensions:** Sliders, tabs and widgets require negotiated features, stable control IDs and declared actions. Send committed control changes through `execute`; keep dragging and focus local. Render a labeled row or alternate supported layout when a feature is unavailable. Plugins never send Rune components or callbacks.
- **Text input and chat:** Negotiate text fields for Snippets and Quicklinks and a multiline composer for AI Chat. Render conversations as a `list` of turns with stable IDs. Keep drafts in the UI and pass submitted values through `execute`, outside the search pipeline. The host applies ordered reply events to the active assistant turn through `view.patch`. Require composer support before offering chat.

#### Typed host operations

Both deployment modes use the same async `ctx.host.call(operation)` API. In-process calls enter the daemon's policy dispatcher directly. Native plugins use `host.call` over the existing stdio channel (§6.3). The daemon associates each call with a live parent handler and checks the actual operation, its arguments, capability grants, resource scope and confirmation requirement. Queries and previews have read-only access. Built-ins must use this interface for privileged work; a trusted external binary can independently access the OS (§6.4).

| Operation | Required capability | Success result |
|---|---|---|
| `ListApps` | `os:apps:read` | Scoped catalog of stable app IDs and metadata |
| `LaunchApp { app_id }` | `os:apps:launch` | App ID and focus disposition |
| `Open { target }` | `os:open` plus grants for the resolved target | Opened target and focus disposition |
| `CopyText { text }` | `clipboard:write` | Copy acknowledgement |
| `Paste { text }` | `os:paste` plus clipboard grants when needed | Paste acknowledgement for the UI's verified target |
| `ReadCalendar`, `ReadContacts` | `os:calendar:read` or `os:contacts:read`, respectively | Scoped records |
| `ListClipboardEntries`, `UpdateClipboardEntry` | `clipboard:monitor` and an active Clipboard History view | Session entries or confirmation of a local change; no clipboard write |
| `GetWindowTarget`, `PlaceWindow` | `os:windows:read`; placement also requires `os:windows:manage` | Opaque target reference or applied bounds |
| `StartChat`, `CancelChat` | `network:ai` scoped to the chosen provider for generation; cancellation remains available after revocation | Request ID and ordered reply events, or cancellation acknowledgement |

The host handles confirmations before dispatching a protected operation (§2.2). A plugin cannot assert that the user approved it. Return a typed result or error per call; never apply view effects as a substitute for OS work. Additional filesystem and system operations must define their capabilities, argument checks and result types before the corresponding module ships.

**Phase 1 acceptance examples:**

1. `dwight calc "32% of 540" --json` and `dwight_calculate` map to `@builtin/calculator:calculate` with `{"expression":"32% of 540"}`. `invoke` returns `{"value":172.8}` without touching the clipboard. The GUI's root query renders the same value as a hero. `Enter` invokes its `copy` action, awaits `CopyText`, then dismisses and restores focus. A denied copy keeps the answer visible.
2. Searching `term` selects a catalog item by app ID. `Enter` invokes `@builtin/app-launcher:open:launch`, awaits `LaunchApp` and dismisses without taking focus back from the target. Failure leaves the palette open. The `open` command declares `kind = "both"` and `invoke_action = "launch"`. The action requires `os:apps:launch` and allows headless and pending activation. `dwight run app-launcher:open "Ghostty"` resolves the name to a unique ID or returns an ambiguity error before launching.

### 6.3 Native transport and example

**Current v1:** JSON-RPC 2.0 over stdio, four-byte big-endian length and up to 8 MiB of UTF-8 JSON per frame. Stdout is protocol-only; diagnostics go to stderr. `plugin.version` returns `1`. `plugin.query`, `plugin.preview` and `plugin.execute` run sequentially. Handler errors share `-32000`. See the [Hello implementation](examples/hello/src/lib.rs), [entrypoint](examples/hello/src/main.rs) and [v1 manifest](examples/hello/plugin.toml). `cargo test -p dwight-plugin-hello` exercises both deployment modes.

**Proposed v2:** Keep the framing and replace `plugin.version` with `plugin.initialize`. The plugin protocol evolves independently of client RPC. The v1 example remains a test fixture until ported; the v2 host rejects v1-only manifests with `unsupported_version` and an upgrade instruction. Never silently downgrade or infer support from the package version.

1. **Initialize.** After trust approval, the host offers versions, features, validated plugin settings, plugin data directory and maximum grants. The plugin selects the highest common version and supported feature subset and declares its concurrency limit. Reject incompatible versions or missing required features before dispatch. Grants are ceilings; recheck every operation against current policy.
2. **Multiplex.** Dispatch `plugin.query`, `plugin.preview`, `plugin.execute` and `plugin.invoke` with unique request IDs. Read frames independently of handler execution; serialize frame writes. Replies may arrive out of order. Each `host.call` uses a distinct plugin-originated ID and `parent_request_id`. Resolve replies and cancellations even while handlers await host work. Serial plugins may limit active handlers to one without blocking the reader.
3. **Cancel.** Forward `$/cancelRequest` with the plugin request ID. Signal the handler's cancellation token, drop queued work, reject further child calls and settle once with `cancelled` if no change was committed. Ignore late reads. Prioritize user actions over queued speculative previews. On deadline, stop waiting and allow a bounded grace period before restarting an unresponsive process. Acknowledged cancellation never counts as a crash. Never retry a mutation of unknown outcome.
4. **Evolve.** Use the typed error envelope from §2.2 for handler failures. Ignore unknown optional fields. Negotiate new variants; fall back to metadata or text for unknown presentation content. Reject unsupported operations, required effects or action types with `unsupported_feature` before applying them. Do not lose a whole result list because one optional accessory is unknown.

#### Example: copying text from a native plugin (v2)

The plugin waits for `host.call` (request 31) inside `plugin.execute` (request 10). Its reader must keep processing frames while the handler waits, even with a concurrency limit of one. If the desktop rejects the clipboard write, both calls report failure.

![The daemon sends action 10 to the plugin, checks its child request 31 and asks the palette to copy. The clipboard acknowledgement completes request 31 before the plugin can finish action 10.](docs/images/plugin-host-call.svg)

### 6.4 Host requirements

- **Discovery:** Load `plugin.toml` and the platform-specific executable from the local data directory (§7). Reject duplicate IDs, external claims to `@builtin/` or `@core/` IDs, unsupported protocol versions and invalid schemas.
- **Registration:** A command declares a unique name within its plugin, title, kind and capability requirements. View commands declare layouts and may register a root provider (§5.1). Only an invokable command with valid schemas and `expose_to_mcp = true` is eligible for MCP publication.
- **Action policy:** Declare each action's ID, title, capabilities, `destructive`, `headless` and `allow_pending_enter` flags and, where required, a confirmation description. Rows reference registered actions by ID. Reject undeclared IDs, unauthorized parameters and capabilities outside the plugin's declared permissions. The host can require stronger checks than the manifest. Pending Enter is restricted to the built-in app launcher’s `launch` and calculator’s `copy` actions and is disabled whenever confirmation is required. Display the host-resolved target and arguments in confirmations.
- **Capabilities:** Use the capability names in §5 for built-in operations. Reserve `shell:exec` for explicit process execution and `network` for general network access. Scoped grants such as `network:rates` and `network:calendar` authorize only their named integrations. Reject unknown capability names during registration. No capability is granted merely by declaring it.
- **Trust:** A native binary runs with the user's OS privileges. Bind approval to the plugin ID, executable and manifest contents. Require reapproval on changes to either file, including root triggers, permissions or MCP declarations. Only executable rebuilds in an explicitly enabled local development session may skip repeat prompts; manifest changes always require approval. Revoke active grants and stop the old process when approval expires. An empty permission list does not sandbox a process.
- **Isolation:** Supervise external processes with deadlines, idle shutdown and bounded restarts. Built-ins share the daemon's process and must cooperate with cancellation.
- **Development:** `dwight plugins new <name>` will scaffold a Cargo project and manifest. `dwight plugins dev` will rebuild and restart the selected binary while the palette stays open.

Example v2 manifest excerpt for a numeric calculator. The command can return data without clipboard permission; only its interactive copy action requests that permission.

```toml
id = "@builtin/calculator"
protocol_version = 2
permissions = ["clipboard:write"]

[[commands]]
name = "calculate"
title = "Calculate"
kind = "both"
capabilities = []
default_layout = "compact"
supported_layouts = ["compact", "list", "preview"]
expose_to_mcp = true
input_schema = { type = "object", properties = { expression = { type = "string" } }, required = ["expression"], additionalProperties = false }
output_schema = { type = "object", properties = { value = { type = "number" } }, required = ["value"], additionalProperties = false }

[commands.root]
mode = "live"
prefix = "= "
min_chars = 1
limit = 1
deadline_ms = 10
ranking = "answer"

[[commands.actions]]
id = "copy"
title = "Copy Result"
capabilities = ["clipboard:write"]
destructive = false
headless = false
allow_pending_enter = true
```

---

## 7. Dotfile-Friendly Configuration (`config.toml`)

Settings live in `~/.config/dwight/config.toml` on macOS, `$XDG_CONFIG_HOME/dwight/config.toml` on Linux (default `~/.config/dwight/config.toml`) and `%APPDATA%\dwight\config.toml` on Windows. Validate changes before applying them atomically. On invalid reload, keep the previous valid settings and report the field in error. With no valid initial policy, disable MCP until corrected.

**Local data:** Use `~/Library/Application Support/Dwight` on macOS, `$XDG_DATA_HOME/dwight` (default `~/.local/share/dwight`) on Linux and `%LOCALAPPDATA%\Dwight` on Windows. Install binaries and manifests under `plugins/<plugin-id>/` and give each plugin a separate `data/<plugin-id>/`. Keep approvals, live-query consent, UI-saved layout preferences, indexes and history in local state outside the dotfile. Copying a config file never transfers native plugin trust.

**Private data:** `history_enabled` controls ranking history only. Enabling Clipboard History makes its setup available; capture still requires local consent. Configure AI provider credentials through the desktop settings. Never put tokens, captured text, chat transcripts or snippet bodies in the shared dotfile.

**Plugin settings:** A manifest may declare `settings_schema` and defaults. Merge overrides from `[plugins."<plugin-id>".settings]`, validate against the schema and send only that plugin's settings during initialization. Reject invalid overrides with field-level diagnostics. Reinitialize affected plugins after a valid settings change.

Example with the default macOS shortcut. `Mod` resolves per platform (§4.1). The MCP section shows the default grants for an explicitly launched adapter.

```toml
[global]
hotkey = "Cmd+Space"
action_panel_hotkey = "Mod+."
layout_cycle_hotkey = "Mod+L"
vim_navigation = "off"                  # "off", "results" or "modal"
dismiss_on_focus_loss = true
reduced_motion = "system"
history_enabled = true
root_layout = "compact"
theme = "system"

[mcp]
enabled = true
http_enabled = false
allow_ui_control = false
allowed_tools = ["dwight_calculate", "dwight_apps_list", "dwight_search"]
allowed_resources = []
allowed_actions = []
allowed_plugin_commands = []
file_roots = []
calendar_ids = []
contact_fields = []
denied_capabilities = ["system:power", "fs:trash", "shell:exec"]

[plugins."@builtin/file-search"]
enabled = true
hotkey = "Mod+Shift+F"

[plugins."@builtin/file-search".settings]
exclude = ["node_modules", ".git", "target"]

[plugins."@builtin/file-search".commands.search-files]
default_layout = "preview"
trigger_prefix = "f "

[plugins."@builtin/contacts"]
enabled = false                         # Any built-in plugin can be turned off cleanly

[plugins."@builtin/clipboard-history"]
enabled = false

[plugins."@builtin/ai-chat"]
enabled = false
```

For compatibility with the earlier Vim setting, accept `false` as `"off"` and `true` as `"results"`. Changing the setting preserves the query and focus. When enabling Modal, derive the mode from current focus (§4.1).

For example, to allow filename searches only in `~/projects`, add `dwight_file_search` to `allowed_tools` and set `file_roots = ["~/projects"]`. Preview and content search remain off. Empty scope lists grant no access. Identify plugin commands as `plugin_id:command` and actions as `plugin_id:command:action_id`; a tool grant alone cannot authorize an action. A capability in `denied_capabilities` must be removed from that list before an explicit action grant and confirmation can take effect.

---

## 8. Performance Budgets & Non-Functional Targets

These are initial engineering targets. Phase 0 establishes reference measurements; record any target changes with the workload and rationale.

| Metric | Initial target | Measurement |
|---|---|---|
| Warm overlay open | P95 < 30 ms | OS shortcut event to first visible, input-ready frame with warm daemon and UI |
| Root search: submission | P95 < 12 ms | Committed input to GPU submission of the first frame containing current matches, excluding loading placeholders |
| Root search: presentation | P95 < 35 ms at 60 Hz; < 25 ms at 120 Hz | Same input event to actual presentation of that frame, including compositor and refresh delay |
| Scrolling and layout changes | Native display refresh rate | Report missed frames and P95 frame time at 60 Hz and 120 Hz where supported (16.7 ms and 8.3 ms frame intervals) |
| Lazy text/code preview | P95 < 75 ms | Stable selection to first readable frame, including the 25 ms dwell, RPC, decoding and drawing |
| `dwight calc "32% of 540"` | P95 < 20 ms | Launch a fresh CLI process against a warm daemon; measure through result output and process exit |
| Idle footprint | Establish baseline before setting limits | Report daemon, UI and plugin RSS separately, plus GPU memory, idle CPU and wakeups after 60 seconds idle |

**Benchmark protocol:** Use release builds on a named reference machine. Record CPU, GPU, RAM, OS, display refresh rate, scale, Rune revision, enabled plugins and index sizes. Run at least 100 measured iterations per latency case after warm-up; report P50, P95 and failures separately per platform and refresh rate. Use a fixed query set against 500 app/command entries, then repeat with 100,000 indexed paths when file search ships. Use 64 KiB local UTF-8 files for previews. Measure cold daemon startup, initial indexing, uncached reads and simultaneous provider load separately.

Measure both search intervals from the same monotonic timestamp using queries with known local matches. Record time to complete results separately. If presentation timing is unavailable, report it as unmeasured; a frame submission timestamp cannot stand in for presentation.

**Verification:** Pin fonts, locale, scale, fixture data and animation clock for headless tree and image comparisons. On real desktops, verify shortcut registration, focus restoration, IME input, screen-reader announcements and reduced motion. Include these cases in automated acceptance tests:

| Scenario | Expected result |
|---|---|
| Type `term` then `Enter` before local results arrive | Launch the eligible top local match once within the pending window. Further typing, expiry or a destructive match cancels it. |
| Place the caret inside `term`, then press `Ctrl+J` and `Ctrl+K` with search or results focused under each Vim setting | Move down one result and back up. Preserve focus, text and caret. Issue no new query. |
| Type `j` with results focused under each setting | Off inserts `j` in search. Results only and Modal move down without issuing a query. |
| In Modal, type `hjkl`, press `Esc`, `j`, `gg`, `G`, then `/` | Keep `hjkl` intact, move through the loaded results and return to the saved caret in Insert. |
| Press `Esc` during IME composition or in the Action Panel | Only the active surface handles the key. Preserve the underlying mode and query. |
| Press `l` on a folder, then on a leaf in Normal | Enter the folder once. The leaf stays selected without executing an action. |
| `32% of 540` yields a hero while a plugin returns late | Keep the exact answer; copying requires an acknowledged host operation. Headless calculation makes no clipboard call. |
| An unapproved provider registers a trigger or updates its manifest | No query text or execution until approval. Revocation also invalidates outstanding grants and tokens. |
| Cancel a slow preview during a concurrent invocation | The invocation and its host reply complete. Late preview content cannot replace the selection. |
| Switch to Miller, type during the transition and receive a duplicate effect | Requery the new activation with parent data and buffered input exactly once. Recover a missing event by snapshot. |
| Lose the UI during confirmation or the connection after a mutation | Fail closed before approval; report an unknown outcome after uncertain execution. Never replay a mutation. |
| Run the CLI on Linux without a display or session bus | Local calculation and permitted file reads work. A desktop-only request returns `ui_unavailable`. |
| Start Wayland without a shortcut portal, or revoke the binding | Manual launch still works. The UI shows the actual binding or setup instructions. |
| Lose paste support while a result is highlighted | Invalidate pending activation. Copy remains available when authorized and requires explicit selection. |
| Copy excluded text, pause capture, then revoke access | Excluded and paused writes never appear. Revocation clears all entries and pins. |
| Close the target window before choosing Left Half | No other window moves. A new invocation captures a fresh target. |
| Cancel a snippet prompt, then reuse the snippet | Clipboard stays untouched. The new prompt starts empty. |
| Supply `a&b` to the example Quicklink | Preview shows `q=a%26b` on the saved host. Only Open launches a browser. |
| Stop a chat stream, start a new chat and receive an old chunk | Discard the chunk. No automatic retry or previous messages reach the new chat. |

**Platform qualification:** Run shared Rust and SDK tests on macOS and Linux from Phase 0. Exercise the same host-operation contracts with fake adapters for success, missing support, revoked consent and service loss. Before declaring Linux desktop support, test GNOME Wayland, KDE Plasma Wayland and an X11 session separately. Record distribution, architecture, desktop/compositor and portal versions. Publish each capability as supported, limited, unsupported or untested, including manual alternatives. A successful headless build alone does not qualify a desktop.

---

## 9. Phased Implementation Roadmap

**Release order:** Deliver the first end-to-end launcher on macOS. Keep the shared code building on Linux from Phase 0 and test each new headless workflow there as it lands. Qualify Linux desktop support next. Windows remains a separate future target (§2.4).

### Phase 0 — Rune and platform feasibility

Pin a Rune revision. Test onboarding with Spotlight bound to `Cmd+Space`, then verify that the same shortcut toggles Dwight after reassignment. Exercise `Cmd+Space` → query → launch or copy → focus handoff on macOS using a fixture catalog and calculator. Check full-screen Spaces, multi-monitor positioning, resizing, accessibility, virtualized lists and headless rendering. Benchmark local RPC and run the Hello plugin through both existing SDK paths. Check the Wayland portal, X11 registration and Windows foreground activation for feasibility.

**Exit:** Document tested OS versions, untested cases and fallback behavior. Capture preliminary §8 measurements, verify correct focus after launch and copy, and record a workaround or blocking decision for any missing Rune capability.

### Phase 1 — First usable launcher

Build `dwightd`, local RPC, configuration, permission checks, root search, `nucleo` ranking and SQLite frecency on the primary OS. Implement the in-process v2 contract for invocation, typed host calls, sections, hero items, accessories and action metadata. Deliver `compact` in Rune, the Action Panel, CLI, app launcher and local calculator. Include all three Vim navigation settings, accessibility and recovery behavior from §4.1. Test layout-specific motions as each layout ships.

**Exit:** Open → search → select → execute works for launching an app and copying a calculation. The CLI returns equivalent search and calculation data. Verify stale-result rejection, focus restoration and warm latency on the reference machine.

### Phase 2 — Native plugin hosting and SDK validation

Implement `dwight-runtime`, manifest validation, trust approval, negotiated v2 stdio, concurrent calls, cancellation, typed errors, deadlines, restart limits, idle shutdown and `list` rendering. Port Hello to v2 and add `dwight plugins new`, `dev` and `inspect`. Keep the SDK experimental.

**Exit:** Install, query, update and restart a trusted native plugin without recompiling the daemon. A failed or incompatible plugin leaves other providers available. Verify parity for invocation, errors, host calls and cancellation across both deployment modes, including a manifest change that requires reapproval.

### Phase 3 — File navigation and previews

Add indexed file search, content search, `preview` and `miller`, layout switching, lazy previews, native renderers, paging and an interactive file-type filter. Exercise the negotiated extensions in §6.2 through both deployment modes.

**Exit:** Navigate and search the §8 file fixture, change selection mid-preview and recover from a missing file or denied directory. Verify that late results never replace the active selection's content. Review SDK stability only after Phase 3 and after at least one interactive control works end to end in an independently built plugin. Keep untested extensions experimental.

### Phase 4 — MCP and system integrations

Implement the stdio MCP adapter, policy settings, scoped resources, consent flow, system commands and Window Management. Gate optional local HTTP on the transport requirements in §3.3. Test placement and restore across displays independently of MCP.

**Exit:** Verify default grants, opt-in and revocation across direct calls, root search, previews and resources. A denied operation or unavailable confirmation UI must never execute a mutation.

### Phase 5 — Utilities and platform expansion

Add Calendar and its root widget, Contacts, Emoji Picker and `grid`. Deliver Clipboard History, Snippets, Quicklinks and AI Chat independently, with the data handling checks in §8. Qualify the Linux desktop launcher, indexing, clipboard and manual invocation paths using §2.4. Track Windows qualification independently so it does not block Linux.

**Exit:** Verify each integration with and without OS permissions, including its MCP defaults. Repeat §8 measurements and desktop checks before declaring support for each additional OS.
