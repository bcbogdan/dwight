# Roadmap

[Dwight docs](README.md) · [Architecture](architecture.md) · [PR template](implementation/core-ui-app-launcher.md#pr-body-template) · Planning only

## Current objective

Build a keyboard-first macOS palette with **UI, core logic, App Launcher and File Search**. Press `⌘ Space`, type `term` and launch Terminal. Reopen, type `fs readme`, preview a permitted file and open it. Ordinary typing, pauses and misses must never contact either plugin.

The [implementation stack](implementation/core-ui-app-launcher.md#stack-overview) covers the core, macOS UI and App Launcher. [LAUNCH-17](implementation/core-ui-app-launcher.md#launch-17) delivers the first usable launcher. [File Search](plugin-file-search.md) remains a separate follow-up.

After implementation approval, check each task’s **Base**, **Also needs** and [blocking decisions](implementation/core-ui-app-launcher.md#blocking). Follow the [shared review rules](implementation/core-ui-app-launcher.md#shared-rules).

### Workspace

[LAUNCH-01](implementation/core-ui-app-launcher.md#launch-01) owns the shared [workspace](architecture.md#cargo-workspace), Rust `1.99.1` and headless macOS and Linux checks. [LAUNCH-02](implementation/core-ui-app-launcher.md#launch-02) pins [Rune](https://github.com/anomalyco/rune/tree/43e2e37e6f8414d668d487ba6b7d4f499924f653/examples/launcher) at `43e2e37e6f8414d668d487ba6b7d4f499924f653`. Only `dwight-ui` links Rune. Both pins are proposed.

Test the [Rune overlay](implementation/core-ui-app-launcher.md#launch-04) early, in parallel with the [core session](implementation/core-ui-app-launcher.md#launch-08). Before integrating File Search, package pinned, signed `fd` and `rg` with their licenses under the [macOS helper policy](plugin-file-search.md#macos-helper-policy).

### Integration checks

- **Palette:** Open synchronously over ready memory. Preserve `Ctrl+K` / `Ctrl+J`, optional Vim navigation and a fresh press after early Enter. Offer Open, Launch at Login, Clear Ranking History and Quit in the menu bar. Verify shortcut setup, configuration reload and native single-instance reopen.
- **Local search:** `term`, `search file`, `fs` and an unmatched string use permitted catalog data only. Disable App Launcher during a refresh. Its stale rows and actions disappear; File Search remains available. Check [commit and history races](core.md#testing), including the [single dedicated SQLite connection](core.md#ranking-history) for `history.sqlite3`. Query affinity stays deferred.
- **Explicit search:** `fs a` shows guidance. `fs abc` sends only `abc` to File Search. `fs 2+2` remains a filename query. Change to `term` and deliver an old page or preview. Nothing stale appears or activates. A miss never scans contents. Verify [all three commands](plugin-file-search.md#command-registration) separately.
- **Name search:** Type `fs re` through `fs readme`. Expect one `fd` listing, bounded Nucleo matching and zero `rg` starts. Show progress by 50 ms and a delayed hit without another edit. Freeze order on navigation. Update results, Back and a reopen within about five minutes reuse the [warm picker](plugin-file-search.md#macos-picker). Check each of its disposal triggers. Rescan starts one new listing. Offer narrower roots at a cap.
- **Navigation:** Show parent paths in compact results. Test `Space` for Quick Preview and `→` to browse a permitted folder. `Mod+L` keeps the same dataset. Append a page without losing the selection or its action. Verify a content search highlights the correct line in a bounded preview.
- **Under load:** Type, navigate and launch while a search stalls. Check [tool loss, stale hits and rapid selection changes](performance.md#responsiveness-under-load). Revoke a root mid-read. Verify immediate withdrawal of affected results, previews and actions, picker disposal and child cleanup.

### macOS launch matrix

Run the relevant checks on a signed build. Repeat the early Rune checks with the [integrated launcher](implementation/core-ui-app-launcher.md#launch-31). Run the file checks when [File Search](plugin-file-search.md#testing) is integrated. Record traces, failures, untested environments and any Rune adapter or fork cost. Keep failing capabilities disabled. Never switch search providers automatically.

| Capability | Verify on a real Mac |
|---|---|
| Startup | Launch manually, at login and by reopening the bundle. Verify one owner and shortcut. Hide, reopen, quit, crash and restart. |
| Shortcut and focus | Check [actual delivery](ui.md#opening-the-palette) before and after resolving Spotlight and input-source conflicts. Test a non-activating key panel, IME and VoiceOver across displays and full-screen Spaces. Escape must return input to the editor without window inspection. |
| App catalog | Follow the [discovery rules](plugin-app-launcher.md#macos-catalog). Find Safari, Finder and a user-installed app with Spotlight indexing unavailable. Install two copies with the same bundle ID and open exactly the selected copy. Verify symlinked upgrades (e.g., Homebrew Cask or Nix) preserve `AppId` while changing `InstallVersion`, and that auto-update watcher bursts coalesce without rescan storms. |
| Launch | Compare preflight rejection with OS success or refusal delayed five seconds. Verify one dispatch, dismissal on submission, late failure reporting and no focus theft. Stall disk verification and verify typing still cancels the launch. |
| Files | With Spotlight disabled, check exclusions, helper permission attribution and termination. Test permitted, denied and revoked access, including cached previews, [viewport-first highlighting](ui.md#preview) of 64 KiB code excerpts, symlinks, replaced entries and [cancelled confirmation](plugin-file-search.md#act-on-the-selected-file). Report [first use, warm edits, coverage and `rg`](plugin-file-search.md#performance) separately. |
| Input and frames | Stall a source for 250 ms. Validate [inline catalog matching](search.md#matching-a-large-catalog) and calibrate its worker offload threshold at [60 and 120 Hz](performance.md#scheduling-decisions). Keep pending Enter off (fresh press on async routes and unseen frames). Change `compact` height inside its [fixed overlay surface](ui.md#layouts) and confirm zero swapchain reallocations per keystroke. Check warm open and launch dismissal against the [UI targets](ui.md#performance). Measure layout changes and preview latency separately. |

## Outside the current objective

Keep the [other plugin docs](README.md#plugins) and client contracts as references. Calculator and its separate scheduling benchmark, File Manager, custom plugin hosting, CLI, MCP and utilities have no delivery date or required order. None blocks the current objective.

### Qualification by capability

| Consumer | Checks before enabling |
|---|---|
| CLI and MCP | Verify separate signed `dwight` and `dwight-mcp` binaries and macOS [socket path resolution](protocol.md#connection-and-initialization). Test `protocol_version` mismatch, catalog readiness and global limits across connections. Enforce [peer checks](protocol.md#local-peer-identity) both ways without downgrade. Test scoped methods, [headless consent](configuration.md#headless-consent) including caches, revocation, unavailable confirmation and missing resident. Pure CLI arithmetic still works over SSH. |
| Paste and other OS integrations | Test target inspection, Accessibility permission and revocation for Paste. Keep Copy independent. Qualify window placement, calendar access and clipboard observation separately. |
| Native plugins | Verify executable integrity, OS permission attribution, manifest and prefix approval, bounded supervision and [linked/native Hello parity](plugin-hello.md). Test update, reapproval, cancellation and restart. Keep untested SDK extensions experimental. |
| File Manager | Reuse scoped directory pages and previews. Test destination conflicts, source replacement and partial batches without replay. |
| Utilities | Apply the data handling checks in each [plugin doc](README.md#plugins). Qualify font fallback, media decoding and provider consent independently. |
| Linux desktop | After macOS, qualify GNOME Wayland, KDE Plasma Wayland and X11 separately, including shortcut delivery, focus, manual opening, [system search](plugin-file-search.md#system-search-providers) and normal-window fallback. Headless CI alone qualifies no desktop. [Windows](architecture.md#platform-support) is independent. |

Probe protected operations interactively with test data. Record OS version, launch path, signing identity, requester, prompt owner and results after grant, denial, revocation and upgrade. Keep unqualified operations disabled.
