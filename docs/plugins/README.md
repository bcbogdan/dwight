# Plugin specifications

[Dwight docs](../README.md) · [Glossary](../domain.md) · [Rust SDK](../PLUGINS.md) · [Performance](../PERFORMANCE.md#plugin-budgets)

Each spec follows a task from the user's first input to the result, including where state lives, which process performs an operation and how a failure reaches the user. Open **Plugin terms** at the top of a spec for its vocabulary.

**SDK example:** [Hello](HELLO.md) compares linked and native handlers. See [command registration](../PLUGINS.md#root-search-strategies) and [Root Search routing](../SEARCH.md#routing-a-query). The built-ins below are planned.

## Find a plugin

| Plugin | Follow a desktop task | Planned CLI / MCP access | First delivery |
|---|---|---|---|
| [App Launcher](APP-LAUNCHER.md) | Find an app or focus a running instance | [CLI search and launch in 1b; MCP in Phase 4](APP-LAUNCHER.md#terminal-and-mcp) | Phase 1a |
| [Calculator](CALCULATOR.md) | Evaluate an expression, inspect the answer and copy it | [Evaluate](CALCULATOR.md#terminal-and-mcp) | Phase 1a |
| [File Search](FILE-SEARCH.md) | Search a directory, change previews and act on a file | [Scoped reads](FILE-SEARCH.md#terminal-and-mcp) | Phase 3 |
| [File Manager](FILE-MANAGER.md) | Mark files, switch tabs and resolve move conflicts | None | Phase 3 |
| [System Commands](SYSTEM-COMMANDS.md) | Adjust audio or confirm a power action | [Authorized commands](SYSTEM-COMMANDS.md#terminal-and-agent-access) | Phase 4 |
| [Window Management](WINDOW-MANAGEMENT.md) | Move a window between displays and restore it | None | Phase 4 |
| [Calendar](CALENDAR.md) | Read an agenda and join the right meeting | [Read agenda](CALENDAR.md#read-from-a-terminal-or-agent) | Phase 5 |
| [Emoji and symbols](EMOJI-PICKER.md) | Choose a character or variant and insert it | [No dedicated command specified](EMOJI-PICKER.md#availability-and-recovery) | Phase 5 |
| [GIF Picker](GIF-PICKER.md) | Find a local favorite or search an approved provider and copy a GIF | None | Phase 5 |
| [Clipboard History](CLIPBOARD-HISTORY.md) | Capture eligible text, pin an entry and reuse it | None | Phase 5 |
| [Snippets](SNIPPETS.md) | Save a template, supply fields and check the expansion | None | Phase 5 |
| [Quicklinks](QUICKLINKS.md) | Turn a keyword and search term into a verified HTTPS URL | None | Phase 5 |
| [AI Chat](AI-CHAT.md) | Choose a model, send a message and stop a streaming reply | None | Phase 5 |

The [roadmap](../ROADMAP.md) stages support for additional layouts, clients and platforms. A plugin's first release may cover only part of its spec. The [desktop-only plugins](../DESKTOP.md) are excluded from CLI and MCP discovery and execution. For other plugins, check the explicitly listed commands and [MCP grants](../MCP.md#default-access).

## How a built-in communicates with Dwight

Take the [Calculator](CALCULATOR.md). Typing `120 +` asks for a view with guidance. Completing `120 + 18%` produces `141.6`. Pressing `Enter` requests Copy for that exact result. Running `dwight calc "120 + 18%"` from a terminal asks for the value directly.

![The palette queries Calculator. The host copies a bound answer on selection. Pure CLI calculation calls the evaluator directly.](../images/plugin-dispatch.svg)

1. **Query.** The palette sends each committed edit to its [local session](../PROTOCOL.md#session-state-and-streaming). The core checks access and calls Calculator's `query` directly. Only the current `Message` or `Answer` appears.
2. **Copy.** `activate` identifies the displayed action. The core checks the [binding](../CORE-DATA-MODEL.md#dispatch), `clipboard:write` and the originating desktop, then writes `141.6`. Only acknowledgement dismisses the current palette. A failed write leaves the answer visible.
3. **Calculate from a terminal.** The CLI calls the pure evaluator directly. Resident-dependent CLI requests and MCP use [fixed control methods](../PROTOCOL.md#connection-and-initialization). Both paths return data or an error.

[App Launcher](APP-LAUNCHER.md#what-owns-the-app-list) publishes rows for local matching. [File Search](FILE-SEARCH.md#persistent-filename-index) searches its own index and returns matching rows. Both use the same [row model](../PLUGINS.md#view-model). The host handles authorized effects directly; plugin-specific work uses `run`.

## Reading the performance targets

Start with the [plugin budgets](../PERFORMANCE.md#plugin-budgets). Each plugin's **Performance** section defines its workload and timing boundaries. Compare like intervals: returning a result to the core, presenting a frame and completing work in another app answer different questions.
