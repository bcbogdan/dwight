# Dwight

*Assistant to the Regional Command Manager.*

Dwight is a keyboard-first desktop command palette in Rust. The goal is to press **⌘ Space** in place of Spotlight, type a few characters, and launch an app, copy a calculation, or preview a file without leaving the keyboard.

**Status:** Early development. You can [try the experimental Rust SDK](#try-the-sdk), native plugin protocol v1 and Hello example today. The desktop app, daemon, built-in commands, CLI and MCP adapter are planned.

## Planned features

- [Search and launch](docs/SEARCH.md): find apps and files, browse folders or type `32% of 540` and press `Enter` to copy `172.8`.
- [Command palette](docs/PALETTE.md): move through results, previews and actions with keyboard shortcuts or optional Vim navigation.
- [Everyday utilities](docs/UTILITIES.md): adjust the volume, join a meeting, insert an emoji or find a contact.
- [Desktop-only commands](docs/DESKTOP.md): recall copied text, arrange windows, fill in snippets, open Quicklinks or chat with a model you choose.
- [CLI](docs/CLI.md) and [MCP](docs/MCP.md): run commands from scripts or grant an agent access to selected tools.

## How Dwight will work

| Component | Responsibility |
|---|---|
| `dwight-ui` | Render the native [Rune](https://github.com/anomalyco/rune) overlay, handle keyboard input and restore focus. |
| `dwightd` | Rank results, manage sessions, check permissions and run plugins. |
| `dwight` and `dwight-mcp` | Make commands available to scripts and authorized MCP tools. |
| Rust plugins | Supply results, previews and actions through one SDK, either in-process or as native executables. |

The first launcher targets macOS. [Linux desktop support](docs/ARCHITECTURE.md#platform-support) follows, with Windows tracked separately.

## Try the SDK

With a current stable Rust toolchain, run:

```sh
cargo test -p dwight-plugin-hello --locked
cargo test --workspace --locked
```

The [Hello plugin](examples/hello/src/lib.rs) filters greetings and returns a preview and an action. Its [integration test](examples/hello/tests/plugin.rs) runs it both in-process and as a separate executable over stdio, then compares the results. No desktop session is required.

## Documentation

Start with the [task index](docs/README.md) or the [product and technical specification](spec.md). Explore the [plugin specifications](docs/plugins/README.md) for user flows, host calls and [performance targets](docs/PERFORMANCE.md#plugin-budgets).

For implementation details, see the [architecture](docs/ARCHITECTURE.md), [plugin SDK](docs/PLUGINS.md) and [six-phase roadmap](docs/ROADMAP.md) with its planning PRs.
