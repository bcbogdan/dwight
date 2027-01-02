# Dwight documentation

**Design review.** Commands, manifests and APIs are proposals.

[Product and technical specification](../spec.md) · [Glossary](domain.md) · [Plugin walkthroughs](plugins/README.md) · [Performance targets](PERFORMANCE.md#plugin-budgets)

## Planned features

Start with the [command palette](PALETTE.md) for shortcut setup, [keyboard navigation](PALETTE.md#keyboard-shortcuts) and [layouts](PALETTE.md#layouts).
For visual examples, see the [design system](../design/dwight-ui-design.md) or open the [interactive preview](../design/dwight-ui-preview.html) locally. Its sample searches predate the [current routing rules](SEARCH.md#routing-a-query).

| I want to… | Feature |
|---|---|
| Find commands locally or trigger one plugin directly | [Root Search](SEARCH.md#root-search) |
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
- [Command line](CLI.md): calculate locally, open the palette or request scoped operations from the resident app.
- [MCP](MCP.md): review default tools, scope access and confirm protected actions.

## Permissions

Check caller scope before discovery, matching, dispatch and delivery, including caches. `fs:index` permits scoped name discovery, including enumeration by `fd` and local ignore rules. Searching or previewing contents needs `fs:read`, renaming needs `fs:write` and trashing needs `fs:trash`. Denying a mutation leaves permitted reads available.

Opening or revealing a resource uses `os:open`. Copying uses `clipboard:write`; [temporary clipboard-based paste](PALETTE.md#focus-recovery-and-accessibility) also requires `clipboard:read` and `os:paste`. Platform operations require [OS support and consent](ARCHITECTURE.md#operation-availability). [MCP policy](MCP.md#authorization-and-confirmation) adds further restrictions.

## Building Dwight

`dwight-core` owns one command registry, one local catalog and [query routing](SEARCH.md#routing-a-query). [App Launcher](plugins/APP-LAUNCHER.md) publishes rows. [File Search](plugins/FILE-SEARCH.md#system-search-providers) selects platform-specific tools. For [desktop-only metadata](SEARCH.md#how-the-core-index-works), the host limits `PublishCatalog` to opted-in IDs, titles and keywords, withdrawing them immediately on opt-out.

Built-ins can be disabled individually. Custom plugins share the [view model](PLUGINS.md#view-model) and need their own grants for [public operations](PLUGINS.md#typed-host-operations).

- [Rust plugin SDK](PLUGINS.md): review [registration](PLUGINS.md#root-search-strategies), handlers and native transport.
- [Architecture](ARCHITECTURE.md): see which process owns each operation and how platform support varies.
- [Core data model](CORE-DATA-MODEL.md): trace a selection through [commit](CORE-DATA-MODEL.md#commit-exactly-once) and ranking history.
- [External control and local sessions](PROTOCOL.md): distinguish CLI and MCP requests from interactive view updates.
- [Performance and verification](PERFORMANCE.md): check latency targets, test scenarios and platform qualification.
- [Current objective](ROADMAP.md): pick a [UI task](implementation/ui-tasks.md) or a [core, App Launcher or File Search task](implementation/engine-tasks.md).
