# Implementation roadmap

[Dwight docs](README.md) · [Glossary](domain.md) · Planned

**Release order:** macOS, then Linux desktop. Build shared code and test headless workflows on Linux from Phase 0. [Qualify Windows separately](ARCHITECTURE.md#platform-support).

The planning PRs predate the resident app and [desktop-only commands](DESKTOP.md). Use this roadmap and the [acceptance tests](PERFORMANCE.md#acceptance-tests) for scope.

## Phase 0: Rune and platform feasibility

[Planning PR #1](https://github.com/bcbogdan/dwight/pull/1)

After approval, create the [Rust workspace](ARCHITECTURE.md#cargo-workspace) with formatting, Clippy and tests on macOS and Linux. Pin Rust `1.99.1` and Rune `43e2e37e6f8414d668d487ba6b7d4f499924f653`. Sign a macOS prototype based on [Rune’s launcher](https://github.com/anomalyco/rune/tree/43e2e37e6f8414d668d487ba6b7d4f499924f653/examples/launcher). Only `dwight-ui` links Rune.

On a real Mac, open Dwight over a text editor. Type `term` immediately and launch Terminal. Reopen, check the `120 +` hint, finish `120 + 18%`, copy `141.6` and resume typing in the editor.

### macOS launch matrix

| Phase 0 gate | Verify on the signed build |
|---|---|
| Startup | Launch manually, at login and by reopening the bundle. Verify a single owner and shortcut. Hide, reopen, quit, crash and restart. |
| Shortcut and focus | Check [actual delivery](PALETTE.md#opening-the-palette) before and after resolving Spotlight and input-source conflicts. Test a non-activating key panel, IME composition and VoiceOver across displays and full-screen Spaces. Escape and Copy must return input to the editor without window inspection. |
| Real catalog | Follow the [macOS discovery rules](plugins/APP-LAUNCHER.md#macos-catalog). Find Safari, Finder and a user-installed app with Spotlight indexing unavailable. Install two copies with the same bundle ID and open exactly the selected copy. |
| Launch and Copy | Compare an immediate refusal with a cold launch whose completion arrives five seconds later. Verify one dispatch, prompt dismissal after submission and no focus theft. Refuse Copy and verify the answer remains available. |
| Input and frames | Stall a source for 250 ms; verify immediate input. [Compare inline and bounded worker paths](PERFORMANCE.md#benchmark-protocol) independently for catalog ranking and bounded arithmetic at 60 and 120 Hz. Keep pending Enter off. |

**Exit:** Pass both flows. Record each scheduling decision, traces, failures and untested environments. Missing capabilities block 1a until a fallback passes. Document any Rune adapter or fork cost before adoption.

### Checks before enabling later integrations

| First consumer | Additional qualification |
|---|---|
| 1b: control socket and Paste | Enforce the strongest qualified [peer checks](PROTOCOL.md#local-peer-identity) both ways without downgrade. Test target inspection, Accessibility permission and revocation for Paste. Keep Copy independent. |
| 2–3: native plugins, additional layouts and files | Verify native child permission attribution, test layout resizing at 120 Hz and qualify protected folders before indexing. |
| 4–5: window placement and Calendar | Qualify each OS grant separately. Check that headless callers cannot use it without separate consent. Test color emoji and font fallback before shipping the picker. |
| Linux desktop | Probe Rune on Wayland and X11 separately, including shortcut delivery, focus and normal-window fallback. |

Probe protected operations interactively with test data. Record OS version, launch path, signing identity, requester, prompt owner and results after grant, denial, revocation and upgrade. Keep unqualified operations disabled. Protected external access, including caches, requires verified peers and [headless consent](CONFIGURATION.md#headless-consent).

## Phase 1: First usable launcher

[Planning PR #2](https://github.com/bcbogdan/dwight/pull/2)

### Phase 1a: Daily-driver MVP

1. **Install and reopen.** Sign `Dwight.app`. Offer Open, Launch at Login, Clear Ranking History and Quit from the menu bar. Ship [shortcut setup](PALETTE.md#opening-the-palette), startup [configuration](CONFIGURATION.md) and native single-instance `dwight ui open`.
2. **Search and launch.** Embed `dwight-core` and [link two plugins](PLUGINS.md#sdk-scope-by-phase). [App Launcher](plugins/APP-LAUNCHER.md) publishes [catalog replacements](CORE-DATA-MODEL.md#app-catalog) via `PublishCatalog`. Rank with in-memory frecency backed by SQLite. The host checks the installation on disk before launch.
3. **Calculate and copy.** [Route](SEARCH.md#routing-a-query) expressions to Calculator. Bind `Copy(text)` to the displayed answer. Call the [same pure evaluator](plugins/CALCULATOR.md#phase-1a-arithmetic) directly from `dwight calc`.

Open [immediately](ARCHITECTURE.md#opening-the-palette) in `compact`. Show whole snapshots of apps, answers or guidance. Support accessible dismissal, `Ctrl+K` / `Ctrl+J` and primary actions only. Vim defaults off. Early `Enter` requires a fresh press. Limit privileges to app discovery, launch and Calculator Copy. No listener or native children.

**Exit for 1a:** Test install, shortcut conflicts, login toggle and Quit. Verify zero App Launcher queries, exact launch during refresh, immediate and late failures, denied and stalled Copy, and [commit and history races](CORE-DATA-MODEL.md#invariants-to-test). Disable App Launcher via a test hook; Calculator stays usable. After Quit run arithmetic vectors over SSH and reopen one instance.

### Phase 1b: Expanded launcher & diagnostics

Add fixed [controls](PROTOCOL.md) for scoped CLI search, launch and [`dwight explain`](CLI.md#explain-a-search-result). Ship config reload, query affinity, the Action Panel, Reveal, verified Paste, optional [Vim modes](PALETTE.md#vim-navigation), scientific, unit, currency and time zone calculations, demo and deterministic test adapters.

Review [rapid Enter](PALETTE.md#fast-typing-and-activation) measurements. Keep the fresh press rule. Reconsider pending Enter only if repeats remain a measured problem.

**Exit:** With Dwight hidden, search and launch a unique app once via CLI. Reject ambiguity, unauthorized operations and mismatched peers. After Quit both return `service_unavailable` without restarting Dwight. Verify reload revocation, stale-result rejection, focus recovery, deterministic ranking and warm latency.

## Phase 2: Native plugin hosting and SDK validation

[Planning PR #3](https://github.com/bcbogdan/dwight/pull/3)

Add `dwight-runtime` for [supervised stdio](PLUGINS.md#native-transport-and-example): bounded frames, one active request per child, independent cancellation reader, typed errors, deadlines, restart limits and idle shutdown. Ship `list`, `dwight plugins new`, `dev` and `inspect`. Keep the SDK experimental.

Require executable and manifest approval, launch integrity and qualified OS permission attribution. Index enabled manifest commands and aliases without starting children. [Validate registrations](PLUGINS.md#root-search-strategies), reject prefix conflicts and require separate local approval per third-party command and prefix. Enforce minimum input lengths before dispatch. Reject native catalog publication. Require [confirmation](PROTOCOL.md#action-validation-and-errors) for destructive actions.

**Exit:** Install, query, update, reapprove and restart a plugin without rebuilding Dwight. Check [exclusive routing](SEARCH.md#routing-a-query) under load; ordinary search text stays local. Compare linked and native [Hello](plugins/HELLO.md) for supported queries, actions, errors and cancellation. Test omitted defaults and unknown optional fields.

Defer generic invocation and schemas, feature negotiation, multiplexing, streaming and reverse host calls until a concrete consumer needs them.

## Phase 3: File navigation and previews

[Planning PR #4](https://github.com/bcbogdan/dwight/pull/4)

Register [three file commands](plugins/FILE-SEARCH.md#command-registration). Verify `fs abc` searches only filenames and `abc` touches no file backend. Build File Search’s persistent index, scoped watchers, warm restart and cancellable queries. Qualify [OS indexes](plugins/FILE-SEARCH.md#existing-os-indexes) separately, starting with Spotlight. Check protected-folder policy before indexing and before serving cached results to each caller.

Add content search, `preview`, `miller`, hierarchy, lazy previews, native renderers, paging and a file-type filter. Switch layouts locally; request missing data only. Test [extensions](PLUGINS.md#view-model) in both deployment modes. Require confirmation for Move to Trash.

Reuse scoped reads and previews in [File Manager](plugins/FILE-MANAGER.md). Ship tabs, filtering and marks before mutations. Test destination conflicts, source replacement and partial batches without replay.

**Exit:** Navigate and search [during a full rescan](PERFORMANCE.md#responsiveness-under-load). Verify [index replacement](SEARCH.md#rebuilding-an-index), missing files, denied directories and stale preview rejection. Reassess deferred SDK features against real consumers. Review stability only after Phase 3 and a working interactive control in an independent plugin. Keep untested extensions experimental.

## Phase 4: MCP and system integrations

[Planning PR #5](https://github.com/bcbogdan/dwight/pull/5)

Add the stdio MCP adapter, scoped resources, grants and in-app confirmation. Gate optional HTTP on [transport requirements](MCP.md#transport-and-trust). Prevent desktop impersonation and cross-login access. Test [system commands](UTILITIES.md#system-commands) and [window placement and restore](DESKTOP.md#window-management) across displays independently of MCP.

**Exit:** Verify default grants, opt-in and revocation across direct calls, root search, previews and resources. A denied operation or unavailable confirmation UI must never execute a mutation.

## Phase 5: Utilities and platform expansion

[Planning PR #6](https://github.com/bcbogdan/dwight/pull/6)

Add [Calendar](UTILITIES.md#calendar) and its root widget, [Emoji Picker](UTILITIES.md#emoji-and-symbols) and `grid`. Qualify [Clipboard History](DESKTOP.md#clipboard-history), [Snippets](DESKTOP.md#snippets), [Quicklinks](DESKTOP.md#quicklinks) and streaming [AI Chat](DESKTOP.md#ai-chat) independently with the [data handling checks](PERFORMANCE.md#acceptance-tests).

Build [GIF Picker](plugins/GIF-PICKER.md) on `grid`. Qualify offline search, bounded decoding, reduced motion and clipboard formats first. Gate online search independently on provider terms, attribution and consent. Verify zero provider traffic from Root Search.

Check clipboard observation, idle wakeups and pasteboard privacy prompts on each supported macOS version before enabling capture. Qualify the Linux desktop launcher, indexing, clipboard and manual invocation paths using the [platform requirements](ARCHITECTURE.md#platform-support). Track Windows qualification independently so it does not block Linux.

**Exit:** Verify each integration with and without OS permissions, including its MCP defaults. Repeat [measurements and desktop checks](PERFORMANCE.md) before declaring support for each additional OS.
