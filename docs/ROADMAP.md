# Implementation roadmap

[Dwight docs](README.md) · Planned

**Release order:** Deliver the first end-to-end launcher on macOS. Keep the shared code building on Linux from Phase 0 and test each new headless workflow there as it lands. Qualify Linux desktop support next. Windows remains a separate [future target](ARCHITECTURE.md#platform-support).

The six planning PRs below predate the five [desktop-only commands](DESKTOP.md). Use this roadmap for current scope and the PRs for implementation notes and review scenarios.

## Phase 0: Rune and platform feasibility

[Planning PR #1](https://github.com/bcbogdan/dwight/pull/1)

Pin a Rune revision. Test onboarding with Spotlight bound to `Cmd+Space`, then verify that the same shortcut toggles Dwight after reassignment. Exercise `Cmd+Space` → query → launch or copy → focus handoff on macOS using a fixture catalog and calculator. Benchmark local RPC and run the Hello plugin through both existing SDK paths. Check the Wayland portal, X11 registration and Windows foreground activation for feasibility.

**Explicit Phase 0 feasibility gates (must pass or record a blocking decision before Phase 1):**

1. **macOS non-activating `NSPanel`:** Verify `LSUIElement` + `fullScreenAuxiliary` overlay behavior over full-screen Spaces with working IME composition and AccessKit accessibility.
2. **120 Hz window-resize strategy:** Verify layout transitions (`compact` ↔ `list` ↔ `preview`) at 120 Hz without swapchain-reallocation jank (e.g., fixed transparent canvas vs. inner-content animation).
3. **Color emoji glyph rendering:** Verify color emoji and fallback font rendering in Rune.
4. **Native display-handle exposure:** Verify Rune exposes its active Wayland/X11 connection handles to the `dwight-ui` desktop bridge.
5. **macOS `Dwight.app` packaging & TCC attribution:** Verify bundling `dwightd` inside `Dwight.app` and activating it via `SMAppService`/LaunchAgent attributes TCC prompts consistently to `Dwight.app`.

**Exit:** Document tested OS versions, untested cases and fallback behavior. Capture preliminary [measurements](PERFORMANCE.md#benchmark-protocol) for the first frame, local RPC, ranking and presentation. Delay session creation to check immediate typing. Verify correct focus after launch and copy, and record a workaround or blocking decision for any missing Rune capability.

## Phase 1: First usable launcher

[Planning PR #2](https://github.com/bcbogdan/dwight/pull/2)

### Phase 1a: Daily-driver MVP

Build `dwightd`, [client RPC v1](PROTOCOL.md) (including the reverse RPC desktop bridge), [configuration](CONFIGURATION.md), permission checks, [Root Search](SEARCH.md#root-search), `nucleo` ranking and SQLite frecency on the primary OS. Implement the lean [in-process v2 contract](PLUGINS.md#commands-views-and-host-operations) for invocation, typed host calls, sections, hero items, accessories and action metadata.

Deliver `compact` in Rune, the Action Panel, synchronous [CLI](CLI.md), [app launcher](SEARCH.md#app-launcher), core arithmetic and percentage [calculator](SEARCH.md#calculator), default `off` [Vim navigation](PALETTE.md#vim-navigation), [first-frame rendering](ARCHITECTURE.md#opening-the-palette), background catalog refresh and the [accessibility and recovery requirements](PALETTE.md#focus-recovery-and-accessibility).

### Phase 1b: Expanded launcher & diagnostics

Add Results-only and Modal [Vim navigation](PALETTE.md#vim-navigation), [`dwight explain`](CLI.md#explain-a-search-result), config hot-reload, [query affinity](SEARCH.md#learning-from-selections), scientific/units/currency/timezone [calculator](SEARCH.md#calculator) extensions and the full live, demo and deterministic test adapter suite. Test layout-specific motions as each layout ships.

**Exit:** Open → search → select → execute works for launching an app and copying a calculation. The CLI returns equivalent permitted results. Verify stale-result rejection, focus restoration, deterministic ranking and warm latency on the reference machine.

## Phase 2: Native plugin hosting and SDK validation

[Planning PR #3](https://github.com/bcbogdan/dwight/pull/3)

Implement `dwight-runtime`, manifest validation, trust approval, [negotiated v2 stdio](PLUGINS.md#native-transport-and-example), concurrent calls, cancellation, typed errors, deadlines, restart limits, idle shutdown and `list` rendering. Port Hello to v2 and add `dwight plugins new`, `dev` and `inspect`. Keep the SDK experimental.

**Exit:** Install, query, update and restart a trusted native plugin without recompiling the daemon. A failed or incompatible plugin leaves other providers available. Check [provider scheduling](SEARCH.md#scheduling-live-providers) under load. Verify parity for invocation, errors, host calls and cancellation across both deployment modes, including a manifest change that requires reapproval.

## Phase 3: File navigation and previews

[Planning PR #4](https://github.com/bcbogdan/dwight/pull/4)

Add indexed [file search](SEARCH.md#file-search), content search, `preview` and `miller`, layout switching, lazy previews, native renderers, paging and an interactive file-type filter. Exercise the [negotiated extensions](PLUGINS.md#view-model) through both deployment modes.

**Exit:** Navigate and search the [file fixture during a full rescan](PERFORMANCE.md#responsiveness-under-load), verify [index replacement](SEARCH.md#rebuilding-an-index) and recover from a missing file or denied directory. Change selection mid-preview and verify that late results never replace the active selection's content. Review SDK stability only after Phase 3 and after at least one interactive control works end to end in an independently built plugin. Keep untested extensions experimental.

## Phase 4: MCP and system integrations

[Planning PR #5](https://github.com/bcbogdan/dwight/pull/5)

Implement the stdio MCP adapter, policy settings, scoped resources, consent flow, [system commands](UTILITIES.md#system-commands) and [Window Management](DESKTOP.md#window-management). Gate optional local HTTP on the [transport requirements](MCP.md#transport-and-trust). Test placement and restore across displays independently of MCP.

**Exit:** Verify default grants, opt-in and revocation across direct calls, root search, previews and resources. A denied operation or unavailable confirmation UI must never execute a mutation.

## Phase 5: Utilities and platform expansion

[Planning PR #6](https://github.com/bcbogdan/dwight/pull/6)

Add [Calendar](UTILITIES.md#calendar) and its root widget, [Contacts](UTILITIES.md#contacts), [Emoji Picker](UTILITIES.md#emoji-and-symbols) and `grid`. Deliver [Clipboard History](DESKTOP.md#clipboard-history), [Snippets](DESKTOP.md#snippets), [Quicklinks](DESKTOP.md#quicklinks) and [AI Chat](DESKTOP.md#ai-chat) independently, with the [data handling checks](PERFORMANCE.md#acceptance-tests).

Qualify the Linux desktop launcher, indexing, clipboard and manual invocation paths using the [platform requirements](ARCHITECTURE.md#platform-support). Track Windows qualification independently so it does not block Linux.

**Exit:** Verify each integration with and without OS permissions, including its MCP defaults. Repeat [measurements and desktop checks](PERFORMANCE.md) before declaring support for each additional OS.
