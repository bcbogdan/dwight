# Implementation roadmap

[Dwight docs](README.md) · [Specification](../spec.md) · [PR template](implementation/ui-tasks.md#pr-body-template) · Planning only

## Current objective

Build a keyboard-first macOS palette with **UI, core logic, App Launcher and File Search**. Press `⌘ Space`, type `term` and launch Terminal. Reopen, type `fs readme`, preview a permitted file and open it. Ordinary typing, pauses and misses must never contact either plugin.

| Backlog | Deliverable | Can start with |
|---|---|---|
| [UI](implementation/ui-tasks.md) | Rune palette, keyboard and IME input, accessible navigation, actions, settings, file views and previews | [UI-001](implementation/ui-tasks.md#ui-001) and deterministic fixtures |
| [Core](implementation/engine-tasks.md#core) | Linked Rust SDK, command registry, one local catalog, ranking, sessions, routing and authorization | [CORE-001](implementation/engine-tasks.md#core-001) and fake adapters |
| [App Launcher](implementation/engine-tasks.md#app-launcher) | Discover and publish installations; launch, focus or reveal the exact selection | [APP-001](implementation/engine-tasks.md#app-001) with a synthetic installation list |
| [File Search](implementation/engine-tasks.md#file-search) | `fd` and Nucleo for names and folders, ripgrep for explicit content searches, browsing, previews and scoped actions | [FS-001](implementation/engine-tasks.md#fs-001) with a recording backend |

After implementation approval, use each task’s **Needs** and any named decisions or external requirements to pick work. IDs are stable references. Independent PRs can run concurrently; stack dependent changes on their immediate base. Use the [review rules](implementation/ui-tasks.md#rules-for-every-pr) for all four areas. Include a diagram, screenshots, a recording, reproducible tests and performance evidence.

### Workspace

[CORE-001](implementation/engine-tasks.md#core-001) owns the shared [workspace](ARCHITECTURE.md#cargo-workspace), Rust `1.99.1` and headless macOS and Linux checks. [UI-001](implementation/ui-tasks.md#ui-001) pins [Rune](https://github.com/anomalyco/rune/tree/43e2e37e6f8414d668d487ba6b7d4f499924f653/examples/launcher) at `43e2e37e6f8414d668d487ba6b7d4f499924f653`. Only `dwight-ui` links Rune. Both pins are proposed.

Run [UI-010](implementation/ui-tasks.md#ui-010) on the signed upstream launcher as soon as Rune is pinned. Settle the session contract in [CORE-004](implementation/engine-tasks.md#core-004) before fixing fixture types. [UI-154](implementation/ui-tasks.md#ui-154) packages pinned, signed `fd` and `rg` with their licenses before [prefix integration](implementation/ui-tasks.md#ui-453) and [dedicated queries](implementation/ui-tasks.md#ui-455). [UI-450](implementation/ui-tasks.md#ui-450) qualifies the integrated build under load.

### Integration checks

- **Palette:** Open synchronously over ready memory. Preserve `Ctrl+K` / `Ctrl+J`, optional Vim navigation and a fresh press after early Enter. Offer Open, Launch at Login, Clear Ranking History and Quit in the menu bar. Verify shortcut setup, configuration reload and native single-instance reopen.
- **Local search:** `term`, `search file`, `fs` and an unmatched string use permitted catalog data only. Disable App Launcher during a refresh. Its stale rows and actions disappear; File Search remains available. Check [commit and history races](CORE-DATA-MODEL.md#invariants-to-test), using a single dedicated SQLite connection for `history.sqlite3` so `wal_checkpoint(TRUNCATE)` completes without reader contention (keeping query affinity deferred).
- **Explicit search:** `fs a` shows guidance. `fs abc` sends only `abc` to File Search. `fs 2+2` remains a filename query. Change to `term` and deliver an old page or preview. Nothing stale appears or activates. A miss never scans contents. Verify [all three commands](plugins/FILE-SEARCH.md#command-registration) separately.
- **Name search:** Type `fs re` through `fs readme`. Expect one `fd` listing, bounded Nucleo matching and zero `rg` starts. Show progress by 50 ms and a delayed hit without another edit. Freeze order on navigation. Update results, Back and warm reopens within the idle TTL (e.g., 5 minutes) reuse the bounded picker, disposing it immediately on revocation, root/exclusion change, memory cap, Rescan or app quit. Rescan starts one new listing. Offer narrower roots at a cap.
- **Navigation:** Show parent paths in compact results. Test `Space` for Quick Preview and `→` to browse a permitted folder. `Mod+L` keeps the same dataset. Append a page without losing the selection or its action. Verify a content search highlights the correct line in a bounded preview.
- **Under load:** Type, navigate and launch while a search stalls. Check [tool loss, stale hits and rapid selection changes](PERFORMANCE.md#responsiveness-under-load). Revoke a root mid-read. Verify immediate withdrawal of affected results, previews and actions, picker disposal and child cleanup.

### macOS launch matrix

Run the relevant checks on a signed build. Repeat the early Rune checks with the real [launcher](implementation/ui-tasks.md#ui-153) and [file services](implementation/ui-tasks.md#ui-450). Record traces, failures, untested environments and any Rune adapter or fork cost. Keep failing capabilities disabled. Never switch search providers automatically.

| Capability | Verify on a real Mac |
|---|---|
| Startup | Launch manually, at login and by reopening the bundle. Verify one owner and shortcut. Hide, reopen, quit, crash and restart. |
| Shortcut and focus | Check [actual delivery](PALETTE.md#opening-the-palette) before and after resolving Spotlight and input-source conflicts. Test a non-activating key panel, IME and VoiceOver across displays and full-screen Spaces. Escape must return input to the editor without window inspection. |
| App catalog | Follow the [discovery rules](plugins/APP-LAUNCHER.md#macos-catalog). Find Safari, Finder and a user-installed app with Spotlight indexing unavailable. Install two copies with the same bundle ID and open exactly the selected copy. Verify symlinked upgrades (e.g., Homebrew Cask or Nix) preserve `AppId` while changing `InstallVersion`, and that auto-update watcher bursts coalesce without rescan storms. |
| Launch | Compare preflight rejection with OS success or refusal delayed five seconds. Verify one dispatch, dismissal on submission, late failure reporting and no focus theft. Stall disk verification and verify typing still cancels the launch. |
| Files | With Spotlight disabled, check exclusions, helper permission attribution and termination. Test permitted, denied and revoked access, including cached previews, viewport-first syntax highlighting (~80–120 visible lines immediately; remainder lazy/off-thread) for 64 KiB code excerpts, symlinks, replaced entries and [cancelled confirmation](implementation/ui-tasks.md#ui-452). Report [first use, warm edits, coverage and `rg`](plugins/FILE-SEARCH.md#performance) separately. |
| Input and frames | Stall a source for 250 ms. Validate synchronous-first inline catalog matching (≤ 2,000 pre-encoded `Utf32String` rows, reused `Matcher`, `fuzzy_match` all / `fuzzy_indices` top-K only, top-50 cap) and calibrate the > 2,000-row worker offload threshold at [60 and 120 Hz](PERFORMANCE.md#scheduling-decisions). Keep pending Enter off (fresh press on async routes and unseen frames). Render `compact` immediate height changes inside a fixed max-bounds transparent overlay surface (resizing the native window/swapchain only on explicit layout switches or display changes) to eliminate per-keystroke swapchain reallocations. Warm open and launch dismissal each target P95 < 35 ms at 60 Hz and < 25 ms at 120 Hz. Measure layout changes and preview latency separately. |

## Outside the current objective

Keep the [other plugin specifications](plugins/README.md), [deferred UI tasks](implementation/ui-tasks.md#deferred-ui-work) and client contracts as references. Calculator and its separate scheduling benchmark, File Manager, custom plugin hosting, CLI, MCP and utilities have no delivery date or required order. None blocks the four active backlogs.

### Qualification by capability

| Consumer | Checks before enabling |
|---|---|
| CLI and MCP | Verify separate signed `dwight` and `dwight-mcp` binaries and macOS `confstr(_CS_DARWIN_USER_TEMP_DIR)` + 104-byte `sun_path` socket resolution. Test `protocol_version` mismatch, catalog readiness and global limits across connections. Enforce [peer checks](PROTOCOL.md#local-peer-identity) both ways without downgrade. Test scoped methods, [headless consent](CONFIGURATION.md#headless-consent) including caches, revocation, unavailable confirmation and missing resident. Pure CLI arithmetic still works over SSH. |
| Paste and other OS integrations | Test target inspection, Accessibility permission and revocation for Paste. Keep Copy independent. Qualify window placement, calendar access and clipboard observation separately. |
| Native plugins | Verify executable integrity, OS permission attribution, manifest and prefix approval, bounded supervision and [linked/native Hello parity](plugins/HELLO.md). Test update, reapproval, cancellation and restart. Keep untested SDK extensions experimental. |
| File Manager | Reuse scoped directory pages and previews. Test destination conflicts, source replacement and partial batches without replay. |
| Utilities | Apply the [data handling checks](PERFORMANCE.md#acceptance-tests). Qualify font fallback, media decoding and provider consent independently. |
| Linux desktop | After macOS, qualify GNOME Wayland, KDE Plasma Wayland and X11 separately, including shortcut delivery, focus, manual opening, [system search](plugins/FILE-SEARCH.md#system-search-providers) and normal-window fallback. Headless CI alone qualifies no desktop. [Windows](ARCHITECTURE.md#platform-support) is independent. |

Probe protected operations interactively with test data. Record OS version, launch path, signing identity, requester, prompt owner and results after grant, denial, revocation and upgrade. Keep unqualified operations disabled.
