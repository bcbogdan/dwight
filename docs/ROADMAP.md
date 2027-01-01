# Implementation roadmap

[Dwight docs](README.md) · [Glossary](domain.md) · Planned

**Release order:** Deliver the first end-to-end launcher on macOS. Keep the shared code building on Linux from Phase 0 and test each new headless workflow there as it lands. Qualify Linux desktop support next. Windows remains a separate [future target](ARCHITECTURE.md#platform-support).

The six planning PRs below predate the resident app design and the [desktop-only commands](DESKTOP.md). Use this roadmap for scope. Keep their review scenarios, but replace daemon startup, per-edit RPC and reconnect steps with [local session and external control checks](PERFORMANCE.md#acceptance-tests).

## Phase 0: Rune and platform feasibility

[Planning PR #1](https://github.com/bcbogdan/dwight/pull/1)

After architecture approval, create the [Rust workspace](ARCHITECTURE.md#cargo-workspace) and set up formatting, Clippy and tests on macOS and Linux. Pin Rust `1.99.1` and Rune `43e2e37e6f8414d668d487ba6b7d4f499924f653`. Build one signed macOS prototype from [Rune's launcher example](https://github.com/anomalyco/rune/tree/43e2e37e6f8414d668d487ba6b7d4f499924f653/examples/launcher). Only `dwight-ui` links Rune.

On a real Mac, open Dwight over a text editor. Type `term` immediately and launch Terminal. Reopen, type `120 +`, check the Calculator hint, then finish `120 + 18%`, copy `141.6` and resume typing in the editor. Save the build revision, macOS version, display configuration, timings and failures with the results.

### macOS launch matrix

| Phase 0 gate | Verify on the signed build |
|---|---|
| Startup | Launch manually, at login and by reopening the bundle. Verify a single owner and shortcut. Hide, reopen, quit, crash and restart. |
| Shortcut and focus | Check [actual delivery](PALETTE.md#opening-the-palette) before and after resolving Spotlight and input-source conflicts. Test a non-activating key panel, IME composition and VoiceOver across displays and full-screen Spaces. Escape and Copy must return input to the editor without window inspection. |
| Real catalog | Follow the [macOS discovery rules](plugins/APP-LAUNCHER.md#macos-catalog). Find Safari, Finder and a user-installed app with Spotlight indexing unavailable. Install two copies with the same bundle ID and open exactly the selected copy. |
| Launch and Copy | Compare an immediate refusal with a cold launch whose completion arrives five seconds later. Verify one dispatch, prompt dismissal after submission and no focus theft. Refuse Copy and verify the answer remains available. |
| Input and frames | Delay session creation by 250 ms. Verify no lost text. Trace [matching and presentation](PERFORMANCE.md#benchmark-protocol) with a 500-entry fixture at 60 and 120 Hz where available. Record missed frames and early Enter presses. |

**Exit:** Pass both end-to-end flows and document any untested environments. A missing required capability blocks 1a until a tested fallback exists. Record the cost of any Rune adapter or fork before adopting it.

### Checks before enabling later integrations

| First consumer | Additional qualification |
|---|---|
| 1b: control socket and Paste | Verify [peer identity](PROTOCOL.md#local-peer-identity) on both ends. Test target inspection, Accessibility permission and revocation before enabling Paste. Keep Copy independent. |
| 2–3: native plugins, additional layouts and files | Verify native child permission attribution, test layout resizing at 120 Hz and qualify protected folders before indexing. |
| 4–5: window placement and Calendar | Qualify each OS grant separately. Check that headless callers cannot use it without separate consent. Test color emoji and font fallback before shipping the picker. |
| Linux desktop | Probe Rune on Wayland and X11 separately, including shortcut delivery, focus and normal-window fallback. Linux builds and headless tests run from Phase 0. |

For each protected operation record the OS version, launch path, signing identity, requesting process, prompt owner and result after grant, denial, revocation and upgrade. Use explicit interactive probes with test data. Leave unqualified operations disabled.

## Phase 1: First usable launcher

[Planning PR #2](https://github.com/bcbogdan/dwight/pull/2)

### Phase 1a: Daily-driver MVP

1. **Install and reopen.** Package a signed `Dwight.app` with a menu-bar item offering Open, Launch at Login, Clear Ranking History and Quit. Ship [shortcut conflict setup](PALETTE.md#opening-the-palette), startup [configuration](CONFIGURATION.md) from `config.toml` and `dwight ui open` through native single-instance activation.
2. **Search and launch.** Embed `dwight-core` in `dwight-ui` and register two linked Rust plugins through the [in-process SDK](PLUGINS.md#sdk-scope-by-phase). [App Launcher](plugins/APP-LAUNCHER.md) publishes a catalog and handles launch. The core [indexes its items](CORE-DATA-MODEL.md#app-catalog), ranks them with `nucleo` and SQLite frecency, and dispatches the selected action. Show only installed apps and Calculator answers in `compact`. Deliver [immediate input](ARCHITECTURE.md#opening-the-palette), accessible dismissal and `Ctrl+K` / `Ctrl+J`. Vim defaults to `off`. Only primary actions are available; early `Enter` needs a fresh press.
3. **Calculate and copy.** [Route](SEARCH.md#routing-a-query) `= ` and a leading number followed by `+`, `-`, `*` or `/` to Calculator. Verify `term` and `120` issue zero plugin queries. `120 +` shows Calculator guidance; `120 + 18%` offers Copy. Use the same [numeric contract](plugins/CALCULATOR.md#phase-1a-arithmetic) for the hero, Copy and `dwight calc`. Allow only app discovery, launch and calculator Copy as privileged operations. No control listener, prompts for destructive actions or native plugin processes.

**Exit for 1a:** Install the bundle, resolve a shortcut conflict, enable and disable login startup and quit from the menu bar. Verify typing in Root Search triggers zero App Launcher calls. Launch the selected installation once during a refresh. Check immediate and late launch failures. Disable App Launcher and verify Calculator still works. Verify Copy denial and a stalled acknowledgement. After quitting, run the arithmetic vectors over SSH. `dwight ui open` must restore one instance.

### Phase 1b: Expanded launcher & diagnostics

Add the [control API](PROTOCOL.md), CLI search, launch and [`dwight explain`](CLI.md#explain-a-search-result). Deliver the Action Panel, Reveal for apps, verified Paste for Calculator, [pending Enter](PALETTE.md#fast-typing-and-activation) and optional Results-only and Modal [Vim navigation](PALETTE.md#vim-navigation). Add config hot-reload, query affinity, scientific, unit, currency and time zone calculations, plus demo and deterministic test adapters.

**Exit:** With the palette hidden, search via the CLI and launch a unique app once. Reject ambiguous targets, unauthorized operations and mismatched peers. Quit and repeat: search and launch return `service_unavailable` without restarting Dwight. Verify stale-result rejection, focus recovery, deterministic ranking and warm latency on the reference machine.

## Phase 2: Native plugin hosting and SDK validation

[Planning PR #3](https://github.com/bcbogdan/dwight/pull/3)

Implement `dwight-runtime`, manifest validation, trust approval, [native stdio](PLUGINS.md#native-transport-and-example), concurrent calls, cancellation, typed errors, deadlines, restart limits, idle shutdown and `list` rendering. Index commands and aliases from enabled manifests without starting children. Validate [search strategies](PLUGINS.md#root-search-strategies), prefix conflicts and trigger approvals. Reject native catalog publication. Use [Hello](plugins/HELLO.md) to compare direct and native calls. Add `dwight plugins new`, `dev` and `inspect`. Keep the SDK experimental.

Before enabling external processes, verify launch uses the approved executable and manifest, and test macOS permission attribution for the child. Keep native hosting unavailable where the required boundary cannot be established. Test message handling with omitted defaults and unknown optional fields. Gate destructive actions on [confirmation](PROTOCOL.md#action-validation-and-errors), including actions requested by plugins.

**Exit:** Install, query, update and restart a trusted native plugin without recompiling Dwight. Check [exclusive routing](SEARCH.md#routing-a-query) under load. No child receives ordinary search text. Verify parity for invocation, errors, host calls and cancellation across both deployment modes, including a manifest change that requires reapproval.

## Phase 3: File navigation and previews

[Planning PR #4](https://github.com/bcbogdan/dwight/pull/4)

Register [Search Files, Search File Contents and Search Folders](plugins/FILE-SEARCH.md#command-registration) with the core. Index all three in the local catalog and assign `fs ` only to **Search Files**. Verify `fs abc` searches only filenames, and `abc` never touches a file backend. Start with File Search's persistent portable index, scoped watchers, warm restart and cancellable filename queries. Qualify [existing OS indexes](plugins/FILE-SEARCH.md#existing-os-indexes) independently, starting with Spotlight. Verify protected-folder policy for every caller before indexing or returning cached results.

Add content search, `preview` and `miller`, layout switching, lazy previews, native renderers, paging and an interactive file-type filter. Exercise the [negotiated extensions](PLUGINS.md#view-model) through both deployment modes. Gate Move to Trash on working confirmation.

Once directory browsing works, add the desktop [File Manager](plugins/FILE-MANAGER.md) using the same scoped reads and previews. Ship tabs, filtering and marks before enabling file mutations. Test a destination conflict, a replaced source and a partially completed batch. Verify that recovery never repeats completed work.

**Exit:** Navigate and search the [file fixture during a full rescan](PERFORMANCE.md#responsiveness-under-load), verify [index replacement](SEARCH.md#rebuilding-an-index) and recover from a missing file or denied directory. Change selection mid-preview and verify that late results never replace the active selection's content. Review SDK stability only after Phase 3 and after at least one interactive control works end to end in an independently built plugin. Keep untested extensions experimental.

## Phase 4: MCP and system integrations

[Planning PR #5](https://github.com/bcbogdan/dwight/pull/5)

Implement the stdio MCP adapter, policy settings, scoped resources, consent flow, [system commands](UTILITIES.md#system-commands) and [Window Management](DESKTOP.md#window-management). Gate optional local HTTP on the [transport requirements](MCP.md#transport-and-trust). Test placement and restore across displays independently of MCP. Verify an external request cannot select another login's desktop or impersonate the palette.

**Exit:** Verify default grants, opt-in and revocation across direct calls, root search, previews and resources. A denied operation or unavailable confirmation UI must never execute a mutation.

## Phase 5: Utilities and platform expansion

[Planning PR #6](https://github.com/bcbogdan/dwight/pull/6)

Add [Calendar](UTILITIES.md#calendar) and its root widget, [Emoji Picker](UTILITIES.md#emoji-and-symbols) and `grid`. Deliver [Clipboard History](DESKTOP.md#clipboard-history), [Snippets](DESKTOP.md#snippets), [Quicklinks](DESKTOP.md#quicklinks) and [AI Chat](DESKTOP.md#ai-chat) independently, with the [data handling checks](PERFORMANCE.md#acceptance-tests).

Build [GIF Picker](plugins/GIF-PICKER.md) on `grid`. Qualify offline search, bounded decoding, reduced motion and clipboard formats first. Gate online search independently on provider terms, attribution and consent. Verify zero provider traffic from Root Search.

Check clipboard observation, idle wakeups and pasteboard privacy prompts on each supported macOS version before enabling capture. Qualify the Linux desktop launcher, indexing, clipboard and manual invocation paths using the [platform requirements](ARCHITECTURE.md#platform-support). Track Windows qualification independently so it does not block Linux.

**Exit:** Verify each integration with and without OS permissions, including its MCP defaults. Repeat [measurements and desktop checks](PERFORMANCE.md) before declaring support for each additional OS.
