# Dwight

*Assistant to the Regional Command Manager.*

Dwight is a keyboard-first desktop command palette in Rust. The goal is to press **⌘ Space** in place of Spotlight, type a few characters, and launch an app, copy a calculation, or preview a file without leaving the keyboard.

**Status: Design review.** This repository contains specifications, diagrams and visual references. The application and Rust SDK are planned.

## Planned features

- [Search and launch](docs/SEARCH.md): find apps and files, browse folders or type `120 + 18%` and press `Enter` to copy `141.6`.
- [Command palette](docs/PALETTE.md): move through results, previews and actions with keyboard shortcuts or optional Vim navigation.
- [File Manager](docs/plugins/FILE-MANAGER.md): browse three columns, mark files and move them between tabs.
- [GIF Picker](docs/plugins/GIF-PICKER.md): search a local collection offline or opt into an online provider.
- [Everyday utilities](docs/UTILITIES.md): adjust the volume, join a meeting or insert an emoji.
- [Desktop-only commands](docs/DESKTOP.md): recall copied text, arrange windows, fill in snippets, open Quicklinks or chat with a model you choose.
- [CLI](docs/CLI.md) and [MCP](docs/MCP.md): run commands from scripts or grant an agent access to selected tools.

## How Dwight will work

One resident desktop app keeps the catalog warm. Opening the palette creates a local Rust session ready for typing. [Root Search](docs/SEARCH.md#routing-a-query) finds `term` without calling any plugin.

| Component | Responsibility |
|---|---|
| `dwight-ui` | Host the core, manage input, focus and layouts, and render the [Rune](https://github.com/anomalyco/rune) overlay. |
| `dwight-core` | Register commands, rank catalog results and authorize actions on the exact selection. |
| Rust plugins | Own feature data. App Launcher publishes installations, Calculator evaluates expressions and File Search maintains its own index. |
| CLI and MCP | Request permitted operations from the resident app. Pure CLI arithmetic also works offline over SSH with Dwight stopped. |

The [first macOS launcher](docs/ROADMAP.md#phase-1a-daily-driver-mvp) opens apps and copies calculations. It includes `dwight calc` and `dwight ui open`. CLI search and launch follow in Phase 1b. [Linux desktop support](docs/ARCHITECTURE.md#platform-support) follows macOS, with Wayland and X11 tested separately.

## Plugin design

The [Rust SDK](docs/PLUGINS.md) lets linked built-ins and supervised native executables describe results and actions such as Copy. [Hello](docs/plugins/HELLO.md) compares direct Rust calls with stdio.

## Documentation

[Task index](docs/README.md) · [Specification](spec.md) · [Glossary](docs/domain.md) · [Plugins](docs/plugins/README.md) · [Architecture](docs/ARCHITECTURE.md) · [Core data model](docs/CORE-DATA-MODEL.md) · [Performance targets](docs/PERFORMANCE.md#plugin-budgets) · [Roadmap](docs/ROADMAP.md)
