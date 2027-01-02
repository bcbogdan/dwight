# Dwight documentation

**In development.** The docs describe the intended design, most of which is not built yet. Nothing has shipped. The [PR stack](implementation/core-ui-app-launcher.md#stack-overview) lists what is being built and in which order.

New here? Read [Architecture](architecture.md), then follow the component you care about. Every component and plugin doc ends with its own glossary, performance targets and tests.

## Components

| Doc | Read it to find out |
|---|---|
| [Architecture](architecture.md) | Which parts exist, where they run and how the main flows cross them |
| [Core](core.md) | How sessions, snapshots, actions, permissions and ranking history work |
| [Search](search.md) | How a keystroke is routed, matched and ranked |
| [UI](ui.md) | What each key does, how focus moves and how the five [layouts](ui.md#layouts) behave |
| [Plugins](plugins.md) | How a plugin registers commands and talks to the core, UI and operating system |

## External access and settings

| Doc | Read it to find out |
|---|---|
| [Control protocol](protocol.md) | How processes outside the app connect, identify themselves and stay within scope |
| [Command line](cli.md) | How to calculate, search and open Dwight from a terminal or script |
| [MCP](mcp.md) | Which tools an agent gets by default and how protected actions are confirmed |
| [Configuration](configuration.md) | Where settings and private data live, and how to grant headless consent |

## Plugins

| I want to… | Plugin | CLI and MCP access |
|---|---|---|
| Launch an app or switch to its window | [App Launcher](plugin-app-launcher.md) | [Search, launch and list](plugin-app-launcher.md#terminal-and-mcp) |
| Find a file, search its contents or browse a folder | [File Search](plugin-file-search.md) | [Scoped reads](plugin-file-search.md#terminal-and-mcp) |
| Calculate a percentage, convert units or compare time zones | [Calculator](plugin-calculator.md) | [Evaluate](plugin-calculator.md#terminal-and-mcp) |
| Change audio output, adjust brightness or lock the screen | [System Commands](plugin-system-commands.md) | [Authorized commands](plugin-system-commands.md#terminal-and-agent-access) |
| Check my schedule or join a meeting | [Calendar](plugin-calendar.md) | [Read the agenda](plugin-calendar.md#read-from-a-terminal-or-agent) |
| Find and insert a character | [Emoji and symbols](plugin-emoji-picker.md) | [No dedicated command specified](plugin-emoji-picker.md#availability-and-recovery) |
| Mark several files and move them to another folder | [File Manager](plugin-file-manager.md) | Desktop only |
| Search my GIF collection and copy an animation | [GIF Picker](plugin-gif-picker.md) | Desktop only |
| Find text I copied earlier in this session | [Clipboard History](plugin-clipboard-history.md) | Desktop only |
| Tile a window or move it to another display | [Window Management](plugin-window-management.md) | Desktop only |
| Fill in and reuse a text template | [Snippets](plugin-snippets.md) | Desktop only |
| Open a saved URL with a search term | [Quicklinks](plugin-quicklinks.md) | Desktop only |
| Ask a local or remote model a question | [AI Chat](plugin-ai-chat.md) | Desktop only |
| Learn the SDK from a small example | [Hello](plugin-hello.md) | None |

Desktop-only commands and their private data are [excluded from CLI and MCP access](protocol.md#desktop-only-commands). Built-ins can be disabled individually. The [current objective](roadmap.md#current-objective) covers only some of these plugins; the other docs are design references.

## Building Dwight

- [Roadmap](roadmap.md): the current objective and the checks that gate each capability.
- [Core, macOS UI and App Launcher](implementation/core-ui-app-launcher.md): ordered PRs, dependencies, verification steps and required evidence.
- [Deviations from the plan](implementation/deviations.md): what was built differently from these specs, and why.
- [Performance method](performance.md): how to benchmark, load test and qualify a platform, and where each target lives.
- [Design system](../design/dwight-ui-design.md) and [interactive preview](../design/dwight-ui-preview.html): colors, type, sizes and states. Open the preview locally; it illustrates appearance and is not a product contract.

## Where each rule lives

Each rule, term and target has one owner. Change it there and link to it from elsewhere.

- **Terms** belong to the glossary of the doc that owns the concept. Other glossaries link to it.
- **Targets** belong to the doc that owns the end of the measured interval. For example, [UI](ui.md#performance) owns time to a presented frame and [Search](search.md#performance) owns time to ranked results.
- **Tests** belong to the doc that makes the guarantee.

## Former paths

| Former path | Now |
|---|---|
| `ARCHITECTURE.md`, `SEARCH.md`, `PLUGINS.md`, `CLI.md`, `MCP.md`, `CONFIGURATION.md`, `ROADMAP.md` | Same name in lowercase |
| `CORE-DATA-MODEL.md` | [core.md](core.md) |
| `PALETTE.md` | [ui.md](ui.md) |
| `PROTOCOL.md` | [protocol.md](protocol.md) for external access; [core.md](core.md#sessions-and-snapshots) for local sessions, [adapters](core.md#desktop-adapters), [confirmation and errors](core.md#action-validation-and-errors) and [navigation](core.md#action-effects-and-navigation) |
| `PERFORMANCE.md` | [performance.md](performance.md) for method; [targets](performance.md#where-targets-live) and acceptance cases in the doc that owns them |
| `plugins/<NAME>.md` and `plugins/<name>/domain.md` | `plugin-<name>.md` |
| `DESKTOP.md`, `UTILITIES.md`, `plugins/README.md` | The matching [plugin doc](#plugins) |
| `domain.md` | The glossary of the doc that owns each term |
| `../spec.md` | [architecture.md](architecture.md) and the docs above |
