# Dwight — Product & Technical Specification

**Draft** · [Documentation by task](docs/README.md) · [Glossary](docs/domain.md) · [Feature overview](#5-core--first-party-feature-modules) · [Roadmap](docs/ROADMAP.md)

**Design review.** The app, integrations and [Rust SDK](docs/PLUGINS.md) are planned.

## 1. Vision & Design Philosophy

Dwight is a keyboard-first desktop command palette in Rust. On macOS, press **⌘ Space** in place of Spotlight, type a few characters and launch an app, preview a file or copy a calculation. The [CLI](docs/CLI.md) and [MCP adapter](docs/MCP.md) will share the same commands where policy permits.

One resident desktop app embeds `dwight-core` for search, sessions and policy. Only `dwight-ui` depends on [Rune](https://github.com/anomalyco/rune).

<a name="2-clientserver-architecture--monorepo-structure"></a>

## 2. Resident desktop architecture and workspace

### 2.1 High-Level System Architecture

![The Rune palette calls the embedded core directly. CLI and MCP clients use a control socket for live state. Native plugins run as child processes.](docs/images/architecture.svg)

The [resident app](docs/ARCHITECTURE.md#resident-desktop-and-shared-core) keeps the app and command catalog warm, including [during rebuilds](docs/SEARCH.md#rebuilding-an-index). Quitting stops Dwight's queries and child processes. Pure CLI arithmetic still works over SSH.

<a name="22-daemon--transport-specification-dwightd"></a>

### 2.2 Local sessions and external control

[Startup and recovery](docs/ARCHITECTURE.md#startup-and-recovery) · [Control API](docs/PROTOCOL.md) · [Action validation and errors](docs/PROTOCOL.md#action-validation-and-errors)

[Opening](docs/ARCHITECTURE.md#opening-the-palette) calls `open_session` synchronously over ready memory. The Rust `Session` accepts queries immediately. Paging and previews have separate read identities. `activate` takes only the displayed action's opaque handle; the core retains its immutable binding privately.

The [current desktop scope](docs/ROADMAP.md#current-objective) uses native reopen. The planned CLI and MCP adapter require fixed, validated control methods for resident operations. [Qualify OS grants](docs/ROADMAP.md#macos-launch-matrix) per integration.

- <a name="os-ownership"></a>[OS ownership](docs/ARCHITECTURE.md#os-ownership): which process handles each operation.
- [Core data model](docs/CORE-DATA-MODEL.md): [committing the selected action at most once](docs/CORE-DATA-MODEL.md#commit-at-most-once).
- <a name="session-state-and-streaming"></a>[Local snapshots](docs/PROTOCOL.md#session-state-and-streaming): how the core discards stale results.
- <a name="action-effects-and-navigation"></a>[Action effects and navigation](docs/PROTOCOL.md#action-effects-and-navigation): how a view changes after an action.

### 2.3 Monorepo Layout (Rust Cargo Workspace)

[Explore the planned crates, applications and plugins.](docs/ARCHITECTURE.md#cargo-workspace)

### 2.4 Platform support

[Platform requirements](docs/ARCHITECTURE.md#platform-support) cover macOS first, Linux next and Windows separately.

- <a name="shared-code-and-native-adapters"></a>[Shared code and native adapters](docs/ARCHITECTURE.md#shared-code-and-native-adapters)
- <a name="operation-availability"></a>[Operation availability](docs/ARCHITECTURE.md#operation-availability)
- <a name="desktop-integrations"></a>[Desktop integrations and fallbacks](docs/ARCHITECTURE.md#desktop-integrations)

## 3. Client Contexts (GUI, CLI, MCP)

### 3.1 Native GUI Client (`dwight-ui` on `anomalyco/rune`)

[Desktop rendering and focus](docs/PALETTE.md#native-desktop-client) stay local to the graphical session.

### 3.2 CLI Client (`dwight`)

[Run commands and request JSON](docs/CLI.md) from a terminal or script.

<a name="33-mcp-server-adapter-dwight-mcp--dwight-mcp"></a>

### 3.3 MCP Server Adapter (`dwight-mcp`)

The adapter is `dwight-mcp`, packaged as a separate signed executable from `dwight` (CLI) so OS-level `verified` peer verification can bind executable and code signature to the `mcp` vs. `cli` role without trusting a self-reported `initialize`.

[Review tool defaults, grants and confirmation](docs/MCP.md) before exposing commands to an agent.

## 4. Command Palette UX & Multi-Layout Engine

### 4.1 Invocation, Navigation & Keybindings

[Set up the global shortcut](docs/PALETTE.md#opening-the-palette) and [navigate the palette](docs/PALETTE.md#keyboard-shortcuts). `Ctrl+K` moves up and `Ctrl+J` moves down. `Mod+.` opens the Action Panel.

- <a name="vim-navigation"></a>[Vim navigation](docs/PALETTE.md#vim-navigation)
- <a name="fast-typing-and-activation"></a>[Fast typing and activation](docs/PALETTE.md#fast-typing-and-activation)
- <a name="focus-recovery-and-accessibility"></a>[Focus, recovery and accessibility](docs/PALETTE.md#focus-recovery-and-accessibility)

### 4.2 Supported Layouts

[Compare the five layouts](docs/PALETTE.md#layouts) and their keyboard behavior.

#### [1. `compact` — Base Simplified Raycast-Like Style](docs/PALETTE.md#compact)

#### [2. `list` — Standard Structured List Layout](docs/PALETTE.md#list)

#### [3. `preview` — Two-Pane Split Preview Layout (Telescope-Inspired)](docs/PALETTE.md#preview)

#### [4. `miller` — Three-Pane Column Preview Layout (Yazi-Inspired)](docs/PALETTE.md#miller)

#### [5. `grid` — Visual Tile Layout _(Supplementary)_](docs/PALETTE.md#grid)

<a name="43-plugin-controlled-layout-resolution"></a>

### 4.3 Layout resolution

The [UI chooses layouts](docs/PALETTE.md#layout-resolution) locally, preserving text and selection. Entering a folder is explicit navigation. Cycling layouts never starts a search or directory traversal.

## 5. Core & First-Party Feature Modules

[Browse all features by task](docs/README.md#planned-features), follow [individual plugin flows](docs/plugins/README.md) or review [how permissions work](docs/README.md#permissions).

### 5.1 Root Search & App Launcher

<a name="core-root-search-aggregator-coreroot-search"></a>[Root Search](docs/SEARCH.md#root-search) [routes each committed edit](docs/SEARCH.md#routing-a-query) through one [registry](docs/CORE-DATA-MODEL.md#command-registration). `term` searches the local catalog with zero plugin queries. <a name="app-launcher-pluginsapp-launcher--builtinapp-launcher"></a>[App Launcher](docs/plugins/APP-LAUNCHER.md) publishes installations; the host launches the selected copy. Inspect ranking with [`dwight explain ter`](docs/CLI.md#explain-a-search-result).

### 5.2 File Search (`plugins/file-search` — `@builtin/file-search`)

[Search filenames and contents](docs/SEARCH.md#file-search), browse directories and <a name="switching-files-during-a-lazy-preview"></a>[switch previews](docs/SEARCH.md#switching-files-during-a-lazy-preview).

`fs abc` asks the File Search plugin to match names with [platform-specific tools](docs/plugins/FILE-SEARCH.md#system-search-providers). On macOS, `fd` lists files and folders once per search view, Nucleo matches subsequent edits and ripgrep handles explicit content queries. Show initial feedback within 50 ms. Late hits appear automatically until the user navigates the results.

### 5.3 Natural-Language Calculator (`plugins/calculator` — `@builtin/calculator`)

[Calculate percentages, convert units and compare time zones.](docs/SEARCH.md#calculator)

### 5.4 System Commands (`plugins/system-commands` — `@builtin/system-commands`)

[Control audio, displays, power and connectivity.](docs/UTILITIES.md#system-commands)

### 5.5 Built-in Micro-Utilities

- <a name="a-calendar--my-schedule-pluginscalendar--builtincalendar"></a>[Calendar](docs/UTILITIES.md#calendar): inspect an event or join the next meeting.
- <a name="b-emoji--symbol-picker-pluginsemoji-picker--builtinemoji-picker"></a>[Emoji and symbols](docs/UTILITIES.md#emoji-and-symbols): find a character by name or shortcode.

**Desktop access:** The following features initially require the [desktop client](docs/DESKTOP.md). The CLI and MCP adapter cannot discover or invoke them.

### 5.6 Clipboard History (`@builtin/clipboard-history`)

[Find, pin and reuse copied text](docs/DESKTOP.md#clipboard-history) in an opt-in, in-memory history that clears when the desktop session ends.

### 5.7 Window Management (`@builtin/window-management`)

[Resize, move or restore the previously active window](docs/DESKTOP.md#window-management), even across displays.

### 5.8 Snippets (`@builtin/snippets`)

[Fill in a reusable text template](docs/DESKTOP.md#snippets), preview the result and copy or paste it.

### 5.9 Quicklinks (`@builtin/quicklinks`)

[Open a saved HTTPS destination](docs/DESKTOP.md#quicklinks) after filling in parameters and checking the resolved URL.

### 5.10 AI Chat (`@builtin/ai-chat`)

[Chat with a chosen local or remote model](docs/DESKTOP.md#ai-chat) in a dedicated view. Root Search never sends text to a model.

### 5.11 File Manager (`@builtin/file-manager`)

[Browse folders in three columns](docs/DESKTOP.md#file-manager), mark files, then copy or move them between tabs. Review conflicts before changing files.

### 5.12 GIF Picker (`@builtin/gif-picker`)

[Find a GIF](docs/DESKTOP.md#gif-picker) in a local collection and copy it. Online search requires a separate opt-in inside the picker.

## 6. Dwight Rust SDK

### 6.1 Public API and deployment

`dwight-sdk` initially owns shared types for [linked plugins and supervised native executables](docs/PLUGINS.md#public-api-and-deployment).

### 6.2 Commands, views and host operations

[Register commands](docs/PLUGINS.md#root-search-strategies) once. Published and queried items share `Row`. Each <a name="view-model"></a>[snapshot](docs/PLUGINS.md#view-model) contains exactly one of ordered `Rows`, an `Answer` or a non-actionable `Message`. Offer an `Answer` action only when available and granted. A valid calculation remains visible even when Copy is denied.

The host handles `Copy(text)`, scoped `Open(target)` and internal `LaunchApp(app_id, version)`. Reserve [`run`](docs/PLUGINS.md#commands-views-and-host-operations) for plugin work. Plugins own feature state and use injected <a name="typed-host-operations"></a>[typed services](docs/PLUGINS.md#typed-host-operations).

### 6.3 Native transport and example

[Native plugin protocol](docs/PLUGINS.md#native-transport-and-example) · [Copying text from a native plugin](docs/PLUGINS.md#copying-text-from-a-native-plugin)

### 6.4 Host requirements

[Review discovery, trust and action policy](docs/PLUGINS.md#host-requirements) and the [manifest example](docs/PLUGINS.md#example-manifest).

## 7. Dotfile-Friendly Configuration (`config.toml`)

[Configure shortcuts, plugins and MCP grants](docs/CONFIGURATION.md#example-configuration) while keeping [private state local](docs/CONFIGURATION.md#settings-and-local-data).

## 8. Performance Budgets & Non-Functional Targets

Target a warm, input-ready palette at P95 under 35 ms at 60 Hz and 25 ms at 120 Hz. Measure local search while [providers are slow and the app catalog refreshes](docs/PERFORMANCE.md#responsiveness-under-load).

[Latency targets](docs/PERFORMANCE.md#latency-and-resource-targets) · [Plugin budgets](docs/PERFORMANCE.md#plugin-budgets) · [Benchmark protocol](docs/PERFORMANCE.md#benchmark-protocol) · [Acceptance tests](docs/PERFORMANCE.md#acceptance-tests) · [Platform qualification](docs/PERFORMANCE.md#platform-qualification)

## 9. Implementation focus

The [current objective](docs/ROADMAP.md#current-objective) covers the [UI](docs/implementation/ui-tasks.md), [core logic](docs/implementation/engine-tasks.md#core), [App Launcher](docs/implementation/engine-tasks.md#app-launcher) and [File Search](docs/implementation/engine-tasks.md#file-search). Each task names its prerequisites and acceptance checks. The remaining feature specifications describe future options.
