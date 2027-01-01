# Plugin specifications

[Dwight docs](../README.md) · [Glossary](../domain.md) · [Rust SDK](../PLUGINS.md) · [Performance](../PERFORMANCE.md#plugin-budgets)

Each spec follows a task from the user's first input to the result, including where state lives, which process performs an operation and how a failure reaches the user. Open **Plugin terms** at the top of a spec for its vocabulary.

**SDK example:** [Hello](HELLO.md) illustrates the proposed plugin contract. The built-ins below are planned. [Root Search](../SEARCH.md#root-search) belongs to `dwight-core`; it routes an edit to one triggered command or matches the local catalog.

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

![A palette query dispatches to query and updates a view. A validated row action dispatches to execute. A schema-checked headless command calls invoke and returns data.](../images/plugin-dispatch.svg)

1. **The caller names the task.** The palette calls the [local session](../PROTOCOL.md#session-state-and-streaming) with committed edits. It owns the draft, caret and selection. Pure CLI calculation runs directly. Resident-dependent CLI and MCP requests use the [control API](../PROTOCOL.md#connection-and-initialization).
2. **The core chooses the handler.** `dwight-core` checks access and calls Calculator's [Rust trait](../PLUGINS.md#commands-views-and-host-operations) in-process. A native executable uses the [stdio adapter](../PLUGINS.md#native-transport-and-example). A lazy preview is a separate read: `preview.fetch` resolves the selected item's token for `preview`.
3. **The host authorizes work.** The core retains the [action binding](../PROTOCOL.md#action-validation-and-errors) for the displayed result. For Copy, `execute` requests `CopyText` with that value. The core checks `clipboard:write` and routes it to the originating desktop. Only an acknowledgement establishes success. [OS ownership](../ARCHITECTURE.md#os-ownership) differs by operation.
4. **The client sees the outcome.** The core merges current reads and sends [accepted effects](../PROTOCOL.md#action-effects-and-navigation) once. A failed copy leaves the answer visible. CLI and MCP callers get validated data or an error.

The [SDK](../PLUGINS.md#typed-host-operations) exposes general host calls (`CopyText`, `Paste`, `Open` and scoped plugin storage). Built-ins can also use private services such as scoped directory reads. All host calls pass through the same policy checks. [App Launcher](APP-LAUNCHER.md#what-owns-the-app-list) publishes a catalog for the core to index. [File Search](FILE-SEARCH.md#persistent-filename-index) owns its index and returns only matching rows. Both receive the selected item through `execute`.

## Reading the performance targets

Start with the [plugin budgets](../PERFORMANCE.md#plugin-budgets). Each plugin's **Performance** section defines its workload and timing boundaries. Compare like intervals: returning a result to the core, presenting a frame and completing work in another app answer different questions.
