# Implementation roadmap

[Dwight docs](README.md) · Planned

**Release order:** Deliver the first end-to-end launcher on macOS. Keep the shared code building on Linux from Phase 0 and test each new headless workflow there as it lands. Qualify Linux desktop support next. Windows remains a separate [future target](ARCHITECTURE.md#platform-support).

The six planning PRs below predate the resident app design and the five [desktop-only commands](DESKTOP.md). Use this roadmap for scope. Keep their review scenarios, but replace daemon startup, per-edit RPC and reconnect steps with [local session and external control checks](PERFORMANCE.md#acceptance-tests).

## Phase 0: Rune and platform feasibility

[Planning PR #1](https://github.com/bcbogdan/dwight/pull/1)

Pin a Rune revision. Exercise `Cmd+Space` → query → launch or copy → focus handoff on macOS with a fixture catalog and calculator. Benchmark the external control socket separately and run Hello through both SDK paths. Record which capabilities the pinned revision actually exposes and the maintenance cost of any adapter or fork needed to fill a gap. Leave Windows foreground activation for Windows qualification.

**Explicit Phase 0 feasibility gates (must pass or record a blocking decision before Phase 1):**

1. **macOS shortcut and focus:** Test [actual shortcut delivery](PALETTE.md#opening-the-palette) with Spotlight and input-source shortcuts enabled, then reassigned. Verify a non-activating `NSPanel` can become key, handle IME composition and expose focus and selection to VoiceOver through Rune's accessibility backend. Test `LSUIElement` and `fullScreenAuxiliary` across displays and full-screen Spaces. Stall inspection of the previous window and verify typing still works.
2. **Frame scheduling:** Trace input to submit and presentation at 60 and 120 Hz, including edits just after vsync. Check whether Rune wakes for input or waits for the next refresh. Compare resize strategies for `compact` ↔ `list` ↔ `preview` at 120 Hz; record missed frames and swapchain reallocations.
3. **Color emoji glyph rendering:** Verify color emoji and fallback font rendering in Rune.
4. **Linux feasibility:** Use a minimal Rune example on Wayland and X11 to verify access to the active display connection, portal shortcut delivery or X11 registration, and the normal-window fallback where an overlay is unavailable.
5. **macOS startup and privacy permissions (TCC):** Run the matrix below with a signed `Dwight.app`. Record which process owns each grant before enabling access through the control socket.
6. **Process comparison:** Measure the [embedded core against a separate worker process](PERFORMANCE.md#benchmark-protocol) on identical inputs. Keep the alternate implementation in the benchmark harness.

### macOS launch matrix

| Start from | Verify |
|---|---|
| Login, manual launch, `dwight ui open` | Verify one resident instance and one control socket. Hide, reopen, quit and relaunch. Check that hiding preserves the index, quitting releases it and a crash leaves no competing owner. |
| External peer verification | Test both ends of the control connection. Reject mismatched identities and attempts to claim interactive authority. Record whether [`verified`](PROTOCOL.md#local-peer-identity) qualifies. |
| SSH with and without a graphical login | Run pure calculations with the resident app running and stopped. Verify zero socket calls and no prompts. With the app stopped, live search returns `service_unavailable` without launching anything. |
| Update, rebuild or disable launch at login | Repeat with a stable development signing identity and a release build. Verify who owns each grant after an update. Unsigned builds must remain restricted. |

Use explicit, interactive probes with test data for protected folders, Accessibility, Calendar and Contacts. Record OS version, launch path, signing identity, requesting process, prompt owner and outcome for each allowed, denied and revoked grant. Check the same requests through the control socket with headless consent off. If a probe fails, keep the affected integration disabled pending a supported solution.

**Exit:** Document tested OS versions, untested cases and fallback behavior. Capture preliminary [measurements](PERFORMANCE.md#benchmark-protocol) for the first frame, external control requests, ranking and presentation in both process layouts. Delay session creation to check immediate typing. Verify correct focus after launch and copy, and record a workaround or blocking decision for any missing Rune capability.

## Phase 1: First usable launcher

[Planning PR #2](https://github.com/bcbogdan/dwight/pull/2)

### Phase 1a: Daily-driver MVP

Embed `dwight-core` in one resident `dwight-ui` process. Implement startup [configuration](CONFIGURATION.md), [Root Search](SEARCH.md#root-search), `nucleo` ranking and SQLite frecency. Call the core directly for edits, navigation and actions. Use the local clipboard adapter for Copy. Scope the [control API](PROTOCOL.md) to CLI requests for live state and explicit palette activation. Start with a static allowlist. Exclude operations requiring confirmation and third-party processes.

Deliver `compact` in Rune, the Action Panel, synchronous [CLI](CLI.md), default `off` [Vim navigation](PALETTE.md#vim-navigation), `Ctrl+K` / `Ctrl+J`, [first-frame rendering](ARCHITECTURE.md#opening-the-palette) and [accessible focus recovery](PALETTE.md#focus-recovery-and-accessibility). The core owns the [app catalog and launch path](SEARCH.md#app-launcher). Use [Calculator](SEARCH.md#calculator) as the first [SDK v2](PLUGINS.md#commands-views-and-host-operations) consumer: arithmetic, percentages, a hero, Copy and read-only invocation.

**Exit for 1a:** Launch the selected app once during a catalog refresh. Copy the exact displayed answer and return the same value from CLI after quitting. Trace zero control-socket traffic for palette edits and Copy. Verify denial, a stalled clipboard acknowledgement and focus loss during launch. Early `Enter` requires a fresh keypress once a result appears.

### Phase 1b: Expanded launcher & diagnostics

Add [pending Enter](PALETTE.md#fast-typing-and-activation), Results-only and Modal [Vim navigation](PALETTE.md#vim-navigation), [`dwight explain`](CLI.md#explain-a-search-result), config hot-reload, [query affinity](SEARCH.md#learning-from-selections), scientific/units/currency/timezone [calculator](SEARCH.md#calculator) extensions and the full live, demo and deterministic test adapter suite. Test layout-specific motions as each layout ships.

**Exit:** Open → search → select → execute works for launching an app and copying a calculation. The CLI returns equivalent permitted results. Verify stale-result rejection, focus restoration, deterministic ranking and warm latency on the reference machine.

## Phase 2: Native plugin hosting and SDK validation

[Planning PR #3](https://github.com/bcbogdan/dwight/pull/3)

Implement `dwight-runtime`, manifest validation, trust approval, [negotiated v2 stdio](PLUGINS.md#native-transport-and-example), concurrent calls, cancellation, typed errors, deadlines, restart limits, idle shutdown and `list` rendering. Port Hello to v2 and add `dwight plugins new`, `dev` and `inspect`. Keep the SDK experimental.

Before enabling external processes, verify launch uses the approved executable and manifest, and test macOS permission attribution for the child. Keep native hosting unavailable where the required boundary cannot be established. Test versioned wire fixtures, including omitted defaults and unknown optional variants. Gate destructive actions on [confirmation](PROTOCOL.md#action-validation-and-errors), including actions requested by plugins.

**Exit:** Install, query, update and restart a trusted native plugin without recompiling Dwight. A failed or incompatible plugin leaves other providers available. Check [provider scheduling](SEARCH.md#scheduling-live-providers) under load. Verify parity for invocation, errors, host calls and cancellation across both deployment modes, including a manifest change that requires reapproval.

## Phase 3: File navigation and previews

[Planning PR #4](https://github.com/bcbogdan/dwight/pull/4)

Add indexed [file search](SEARCH.md#file-search), content search, `preview` and `miller`, layout switching, lazy previews, native renderers, paging and an interactive file-type filter. Exercise the [negotiated extensions](PLUGINS.md#view-model) through both deployment modes. Verify protected-folder policy for every caller before indexing. Gate Move to Trash on working confirmation.

**Exit:** Navigate and search the [file fixture during a full rescan](PERFORMANCE.md#responsiveness-under-load), verify [index replacement](SEARCH.md#rebuilding-an-index) and recover from a missing file or denied directory. Change selection mid-preview and verify that late results never replace the active selection's content. Review SDK stability only after Phase 3 and after at least one interactive control works end to end in an independently built plugin. Keep untested extensions experimental.

## Phase 4: MCP and system integrations

[Planning PR #5](https://github.com/bcbogdan/dwight/pull/5)

Implement the stdio MCP adapter, policy settings, scoped resources, consent flow, [system commands](UTILITIES.md#system-commands) and [Window Management](DESKTOP.md#window-management). Gate optional local HTTP on the [transport requirements](MCP.md#transport-and-trust). Test placement and restore across displays independently of MCP. Verify an external request cannot select another login's desktop or impersonate the palette.

**Exit:** Verify default grants, opt-in and revocation across direct calls, root search, previews and resources. A denied operation or unavailable confirmation UI must never execute a mutation.

## Phase 5: Utilities and platform expansion

[Planning PR #6](https://github.com/bcbogdan/dwight/pull/6)

Add [Calendar](UTILITIES.md#calendar) and its root widget, [Contacts](UTILITIES.md#contacts), [Emoji Picker](UTILITIES.md#emoji-and-symbols) and `grid`. Deliver [Clipboard History](DESKTOP.md#clipboard-history), [Snippets](DESKTOP.md#snippets), [Quicklinks](DESKTOP.md#quicklinks) and [AI Chat](DESKTOP.md#ai-chat) independently, with the [data handling checks](PERFORMANCE.md#acceptance-tests).

Check clipboard observation, idle wakeups and pasteboard privacy prompts on each supported macOS version before enabling capture. Qualify the Linux desktop launcher, indexing, clipboard and manual invocation paths using the [platform requirements](ARCHITECTURE.md#platform-support). Track Windows qualification independently so it does not block Linux.

**Exit:** Verify each integration with and without OS permissions, including its MCP defaults. Repeat [measurements and desktop checks](PERFORMANCE.md) before declaring support for each additional OS.
