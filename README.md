# Dwight

*Assistant to the Regional Command Manager.*

Dwight is a keyboard-first desktop command palette in Rust. The goal is to press **⌘ Space** in place of Spotlight, type a few characters, and launch an app, copy a calculation, or preview a file without leaving the keyboard.

**Status: In development.** There is no usable launcher yet: [`dwight-ui`](apps/dwight-ui/README.md) opens a window with a text field. The repository is built in the order of the [implementation stack](docs/implementation/core-ui-app-launcher.md#stack-overview).

## Planned features

- [Search](docs/search.md): launch [apps](docs/plugin-app-launcher.md), find [files](docs/plugin-file-search.md) or type [`120 + 18%`](docs/plugin-calculator.md) and press `Enter` to copy `141.6`.
- [Command palette](docs/ui.md): move through results, previews and actions with keyboard shortcuts or optional Vim navigation.
- [File Manager](docs/plugin-file-manager.md): browse three columns, mark files and move them between tabs.
- [GIF Picker](docs/plugin-gif-picker.md): search a local collection offline or opt into an online provider.
- Everyday utilities: [adjust the volume](docs/plugin-system-commands.md), [join a meeting](docs/plugin-calendar.md) or [insert an emoji](docs/plugin-emoji-picker.md).
- Desktop-only commands: [recall copied text](docs/plugin-clipboard-history.md), [arrange windows](docs/plugin-window-management.md), [fill in snippets](docs/plugin-snippets.md), [open Quicklinks](docs/plugin-quicklinks.md) or [chat with a model](docs/plugin-ai-chat.md) you choose.
- [CLI](docs/cli.md) and [MCP](docs/mcp.md): run commands from scripts or grant an agent access to selected tools.

## How Dwight will work

One resident desktop app keeps the catalog warm. Opening the palette creates a local Rust session ready for typing. [Root Search](docs/search.md#routing-a-query) finds `term` without calling any plugin.

| Component | Responsibility |
|---|---|
| `dwight-ui` | Host the core, manage input, focus and layouts, and render the [Rune](https://github.com/anomalyco/rune) overlay. |
| `dwight-core` | Register commands, rank catalog results and authorize actions on the exact selection. |
| Rust plugins | App Launcher publishes installations, Calculator evaluates expressions and File Search uses platform-specific tools such as `fd` and ripgrep. |
| CLI and MCP | Request permitted operations from the resident app. Pure CLI arithmetic also works offline over SSH with Dwight stopped. |

The [current objective](docs/roadmap.md#current-objective) is the macOS UI, core logic, App Launcher and File Search. [Linux desktop support](docs/architecture.md#platform-support) follows macOS, with Wayland and X11 tested separately.

## Plugin design

The [Rust SDK](docs/plugins.md) lets linked built-ins and supervised native executables describe results and actions such as Copy. [Hello](docs/plugin-hello.md) compares direct Rust calls with stdio.

## Building from source

Install [rustup](https://rustup.rs), which fetches the toolchain pinned in `rust-toolchain.toml`. Then run the [checks](docs/implementation/core-ui-app-launcher.md#checks) CI runs on macOS and Linux:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
scripts/check-boundaries.sh
```

## Documentation

Start with the [documentation index](docs/README.md).

[Architecture](docs/architecture.md) · [Core](docs/core.md) · [Search](docs/search.md) · [UI](docs/ui.md) · [Plugins](docs/plugins.md) · [Control protocol](docs/protocol.md) · [CLI](docs/cli.md) · [MCP](docs/mcp.md) · [Configuration](docs/configuration.md) · [Performance method](docs/performance.md) · [Roadmap](docs/roadmap.md) · [Design system](design/dwight-ui-design.md)
