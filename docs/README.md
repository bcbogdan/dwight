# Dwight documentation

**Available today:** [run the Hello plugin tests](../README.md#try-the-sdk) to try the experimental Rust SDK and native plugin protocol v1. The [v2 search strategy type](PLUGINS.md#root-search-strategies) is available separately. The desktop app, built-in commands, CLI, MCP adapter and v2 handlers are planned.

These guides contain the detailed requirements for the [product and technical specification](../spec.md). The [roadmap](ROADMAP.md) covers delivery order and acceptance criteria.

Use the [glossary](domain.md) to distinguish a command from an action or a revision from a generation. The [core data model](CORE-DATA-MODEL.md) shows how those concepts fit together when you search and select a result.

For a step-by-step account of each feature, open the [plugin specifications](plugins/README.md). Each pairs user actions with internal calls and includes [performance targets](PERFORMANCE.md#plugin-budgets).

## Planned features

Start with the [command palette](PALETTE.md) for shortcut setup, [keyboard navigation](PALETTE.md#keyboard-shortcuts) and [layouts](PALETTE.md#layouts).
For visual examples, see the [design system](../design/dwight-ui-design.md) or open the [interactive preview](../design/dwight-ui-preview.html) locally in a browser.

| I want to… | Feature |
|---|---|
| Search across commands and choose which providers receive my query | [Root Search](SEARCH.md#root-search) |
| Launch an app or switch to its window | [App Launcher](SEARCH.md#app-launcher) |
| Find a file, search its contents or browse a folder | [File Search](SEARCH.md#file-search) |
| Calculate a percentage, convert units or compare time zones | [Calculator](SEARCH.md#calculator) |
| Change audio output, adjust brightness or lock the screen | [System Commands](UTILITIES.md#system-commands) |
| Check my schedule or join a meeting | [Calendar](UTILITIES.md#calendar) |
| Find and insert a character | [Emoji and symbols](UTILITIES.md#emoji-and-symbols) |

### Desktop only

These commands and their private data are [excluded from CLI and MCP access](DESKTOP.md).

| I want to… | Feature |
|---|---|
| Mark several files and move them to another folder | [File Manager](DESKTOP.md#file-manager) |
| Search my GIF collection and copy an animation | [GIF Picker](DESKTOP.md#gif-picker) |
| Find text I copied earlier in this session | [Clipboard History](DESKTOP.md#clipboard-history) |
| Tile a window or move it to another display | [Window Management](DESKTOP.md#window-management) |
| Fill in and reuse a text template | [Snippets](DESKTOP.md#snippets) |
| Open a saved URL with a search term | [Quicklinks](DESKTOP.md#quicklinks) |
| Ask a local or remote model a question | [AI Chat](DESKTOP.md#ai-chat) |

## Configuration and automation

- [Configuration](CONFIGURATION.md): set shortcuts, change plugin defaults and separate dotfiles from private data.
- [Command line](CLI.md): invoke a command, get JSON or open the palette from a script.
- [MCP](MCP.md): review default tools, scope access and confirm protected actions.

## Permissions

Each feature lists the capabilities it can request. The core checks only those needed for the current operation. For example, searching filenames needs `fs:index`, reading content needs `fs:read`, renaming needs `fs:write` and trashing needs `fs:trash`. Denying a mutation leaves permitted reads available.

Opening or revealing a resource uses `os:open`. Copying uses `clipboard:write`; [temporary clipboard-based paste](PALETTE.md#focus-recovery-and-accessibility) also requires `clipboard:read` and `os:paste`. Platform operations require [OS support and consent](ARCHITECTURE.md#operation-availability). [MCP policy](MCP.md#authorization-and-confirmation) adds further restrictions.

## Building Dwight

`dwight-core` owns Root Search, the command and item catalog, routing and policy. [App Launcher](plugins/APP-LAUNCHER.md) publishes app rows. [File Search](plugins/FILE-SEARCH.md) owns its filename index. Built-ins and custom plugins share the same [view model](PLUGINS.md#view-model). Built-ins can be disabled individually. A custom plugin can offer an alternative using [public host operations](PLUGINS.md#typed-host-operations); it cannot replace an internal service or inherit a built-in's permissions.

- [Rust plugin SDK](PLUGINS.md): compare the current v1 API with proposed v2 handlers, host operations and native transport.
- [Architecture](ARCHITECTURE.md): see which process owns each operation and how platform support varies.
- [Core data model](CORE-DATA-MODEL.md): trace a result from a catalog snapshot through action dispatch and ranking history.
- [External control and local sessions](PROTOCOL.md): distinguish CLI and MCP requests from interactive view updates.
- [Performance and verification](PERFORMANCE.md): check latency targets, test scenarios and platform qualification.
- [Roadmap](ROADMAP.md): review the six phases and their planning PRs.
