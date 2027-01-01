# Dwight

*Assistant to the Regional Command Manager.*

Dwight is a keyboard-first desktop command palette in Rust. The goal is to press **⌘ Space** in place of Spotlight, type a few characters, and launch an app, copy a calculation, or preview a file without leaving the keyboard.

**Status:** Early development. You can [try the experimental Rust SDK](#try-the-sdk), native plugin protocol v1 and Hello example today. The desktop app, built-in commands, CLI and MCP adapter are planned.

## Planned features

- [Search and launch](docs/SEARCH.md): find apps and files, browse folders or type `32% of 540` and press `Enter` to copy `172.8`.
- [Command palette](docs/PALETTE.md): move through results, previews and actions with keyboard shortcuts or optional Vim navigation.
- [File Manager](docs/plugins/FILE-MANAGER.md): browse three columns, mark files and move them between tabs.
- [GIF Picker](docs/plugins/GIF-PICKER.md): search a local collection offline or opt into an online provider.
- [Everyday utilities](docs/UTILITIES.md): adjust the volume, join a meeting or insert an emoji.
- [Desktop-only commands](docs/DESKTOP.md): recall copied text, arrange windows, fill in snippets, open Quicklinks or chat with a model you choose.
- [CLI](docs/CLI.md) and [MCP](docs/MCP.md): run commands from scripts or grant an agent access to selected tools.

## How Dwight will work

One resident desktop application keeps the catalog warm while the palette is hidden. Typing calls the embedded Rust core directly. A small local control socket serves scripts and agents. Pure CLI calculations also work when Dwight is quit, including over SSH.

| Component | Responsibility |
|---|---|
| `dwight-ui` | Host the core, render the native [Rune](https://github.com/anomalyco/rune) overlay and handle input, focus and clipboard operations. |
| `dwight-core` | Index plugin commands and published items, rank results, manage sessions, check permissions and dispatch actions. |
| `dwight` and `dwight-mcp` | Request permitted operations from the running app. The CLI can also evaluate pure expressions directly. |
| Rust plugins | App Launcher publishes installed apps. Calculator handles expressions. File Search uses a private or OS index only for explicit searches such as `fs abc`. Built-ins run in process. Custom plugins use the public SDK over stdio. |

The [first macOS launcher](docs/ROADMAP.md#phase-1a-daily-driver-mvp) opens apps and copies calculations. It includes `dwight calc` and `dwight ui open`. CLI search and launch follow in Phase 1b. [Linux desktop support](docs/ARCHITECTURE.md#platform-support) follows macOS, with Wayland and X11 tested separately.

## Try the SDK

`dwight-sdk` provides both the [`Plugin` trait](crates/dwight-sdk/src/lib.rs) and [`dwight_sdk::ui`](crates/dwight-sdk/src/ui.rs) builders for rows, previews and actions. Neither requires a renderer.

The [proposed v2 search design](docs/SEARCH.md#root-search) keeps ordinary searches local. `term` searches the core catalog, `fs abc` calls File Search alone and `32% of 540` selects Calculator. The SDK and Hello example below use v1.

With rustup installed, run these from the repository root. [The toolchain file](rust-toolchain.toml) selects the Rust version used by [macOS and Linux CI](.github/workflows/ci.yml).

```sh
cargo test -p dwight-plugin-hello --locked
cargo test --workspace --locked
```

The [Hello plugin](examples/hello/src/lib.rs) filters greetings and returns a preview and an action. Its [integration test](examples/hello/tests/plugin.rs) runs it both in-process and as a separate executable over stdio, then compares the results. No desktop session is required.

## Documentation

Start with the [task index](docs/README.md) or the [product and technical specification](spec.md). The [glossary](docs/domain.md) explains shared terms and links to each plugin's vocabulary. Explore the [plugin specifications](docs/plugins/README.md) for user flows, host calls and [performance targets](docs/PERFORMANCE.md#plugin-budgets).

For implementation details, see the [architecture](docs/ARCHITECTURE.md), [core data model](docs/CORE-DATA-MODEL.md), [plugin SDK](docs/PLUGINS.md) and [six-phase roadmap](docs/ROADMAP.md) with its planning PRs.
