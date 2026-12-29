# Dwight

*Assistant to the Regional Command Manager.*

Dwight is a keyboard-first desktop command palette in Rust. The goal is to press **⌘ Space** in place of Spotlight, type a few characters, and launch an app, copy a calculation, or preview a file without leaving the keyboard.

**Status:** Early development. This repository contains the experimental Rust SDK and a working example plugin. The desktop app, daemon, CLI, and MCP adapter are planned.

## How Dwight will work

| Component | Responsibility |
|---|---|
| `dwight-ui` | Render the native [Rune](https://github.com/anomalyco/rune) overlay, handle keyboard input and restore focus. |
| `dwightd` | Rank results, manage sessions, check permissions and run plugins. |
| `dwight` and `dwight-mcp` | Make commands available to scripts and authorized MCP tools. |
| Rust plugins | Supply results, previews and actions through one SDK, either in-process or as native executables. |

macOS is the first target. The design keeps OS-specific work behind desktop and daemon interfaces for future Windows and Linux support.

## Try the SDK

With a current stable Rust toolchain, run:

```sh
cargo test -p dwight-plugin-hello --locked
cargo test --workspace --locked
```

The [Hello plugin](examples/hello/src/lib.rs) filters greetings and returns a preview and an action. Its [integration test](examples/hello/tests/plugin.rs) runs it both in-process and as a separate executable over stdio, then compares the results. No desktop session is required.

## Design and roadmap

Read the [product and technical specification](spec.md) for the architecture, [SDK contract](spec.md#6-dwight-rust-sdk) and [six development phases](spec.md#9-phased-implementation-roadmap). The [planning pull requests](https://github.com/bcbogdan/dwight/pulls?q=is%3Apr+in%3Atitle+%22Plan+phase%22) cover implementation order, trade-offs and acceptance tests.
