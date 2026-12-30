# Plugin specifications

[Dwight docs](../README.md) · [Rust SDK](../PLUGINS.md) · [Performance](../PERFORMANCE.md#plugin-budgets)

Each spec follows a task from the user's first input to the result, including where state lives, which process performs an operation and how a failure reaches the user.

**Working example:** [Hello](HELLO.md) runs with the experimental v1 SDK. The twelve built-ins below are planned. [Root Search](../SEARCH.md#root-search) belongs to `dwightd`; it decides which plugins receive a query and ranks their answers.

## Find a plugin

| Plugin | Follow a desktop task | Planned CLI / MCP access | First delivery |
|---|---|---|---|
| [App Launcher](APP-LAUNCHER.md) | Find an app or focus a running instance | [Search, list and launch](APP-LAUNCHER.md#terminal-and-mcp) | Phase 1 |
| [Calculator](CALCULATOR.md) | Evaluate an expression, inspect the answer and copy it | [Evaluate](CALCULATOR.md#terminal-and-mcp) | Phase 1 |
| [File Search](FILE-SEARCH.md) | Search a directory, change previews and act on a file | [Scoped reads](FILE-SEARCH.md#terminal-and-mcp) | Phase 3 |
| [System Commands](SYSTEM-COMMANDS.md) | Adjust audio or confirm a power action | [Authorized commands](SYSTEM-COMMANDS.md#terminal-and-agent-access) | Phase 4 |
| [Window Management](WINDOW-MANAGEMENT.md) | Move a window between displays and restore it | None | Phase 4 |
| [Calendar](CALENDAR.md) | Read an agenda and join the right meeting | [Read agenda](CALENDAR.md#read-from-a-terminal-or-agent) | Phase 5 |
| [Contacts](CONTACTS.md) | Find a person and choose a phone number or address | [Scoped lookup](CONTACTS.md#search-from-a-terminal-or-agent) | Phase 5 |
| [Emoji and symbols](EMOJI-PICKER.md) | Choose a character or variant and insert it | [No dedicated command specified](EMOJI-PICKER.md#availability-and-recovery) | Phase 5 |
| [Clipboard History](CLIPBOARD-HISTORY.md) | Capture eligible text, pin an entry and reuse it | None | Phase 5 |
| [Snippets](SNIPPETS.md) | Save a template, supply fields and check the expansion | None | Phase 5 |
| [Quicklinks](QUICKLINKS.md) | Turn a keyword and search term into a verified HTTPS URL | None | Phase 5 |
| [AI Chat](AI-CHAT.md) | Choose a model, send a message and stop a streaming reply | None | Phase 5 |

The [roadmap](../ROADMAP.md) stages support for additional layouts, clients and platforms. A plugin's first release may cover only part of its spec. The five [desktop-only plugins](../DESKTOP.md) are excluded from CLI and MCP discovery and execution. For other plugins, check the explicitly listed commands and [MCP grants](../MCP.md#default-access).

## How a built-in communicates with Dwight

Take the [Calculator](CALCULATOR.md). Typing `32% of 540` asks for a view. Pressing `Enter` on `172.8` asks to copy that exact result. Running `dwight calc "32% of 540"` from a terminal asks for a value. These are three distinct requests.

![A palette query dispatches to query and updates a view. A validated row action dispatches to execute. A schema-checked headless command calls invoke and returns data.](../images/plugin-dispatch.svg)

1. **The client names the task.** The palette sends committed edits over the [client protocol](../PROTOCOL.md#session-state-and-streaming). It owns the draft, caret and selection. A headless invocation sends typed arguments without opening a view.
2. **The daemon chooses the handler.** `dwightd` checks access and calls the built-in's [Rust trait](../PLUGINS.md#commands-views-and-host-operations) in-process. A native executable uses the [stdio adapter](../PLUGINS.md#native-transport-and-example) instead. A lazy preview is a separate read: `preview.fetch` resolves the selected item's token for `preview`.
3. **The host authorizes work.** For Copy, `execute` requests `CopyText`. The daemon checks `clipboard:write` and routes it to the originating desktop. Only an acknowledgement establishes success. [OS ownership](../ARCHITECTURE.md#os-ownership) differs by operation.
4. **The client sees the outcome.** The daemon merges current reads and sends [accepted effects](../PROTOCOL.md#action-effects-and-navigation) once. A failed copy leaves the answer visible. CLI and MCP callers get validated data or an error.

The [SDK](../PLUGINS.md#typed-host-operations) defines lean, general host calls (`CopyText`, `Paste`, `Open` and scoped plugin storage) for third-party plugins. Tightly coupled stateful first-party modules (such as File Search indexing, AI Chat streaming, Clipboard History, Window Management and System Mixer) may use internal daemon and bridge services while emitting the exact same declarative `View` and action model. When a spec describes an operation whose Rust type is still open, the implementation must define its arguments, grants and result before shipping. The same policy checks apply to built-ins and external plugins using the host.

## Reading the performance targets

Start with the [plugin budgets](../PERFORMANCE.md#plugin-budgets). Each plugin's **Performance** section defines its workload and timing boundaries. Compare like intervals: returning a result to the daemon, presenting a frame and completing work in another app answer different questions.
