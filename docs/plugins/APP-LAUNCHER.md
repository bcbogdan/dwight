# App Launcher

[Plugin specs](README.md) · [Plugin terms](app-launcher/domain.md) · Planned · `@builtin/app-launcher` · [Product summary](../SEARCH.md#app-launcher)

You’re editing a file and need a terminal. Open Dwight, type `term`, highlight Terminal and press `Enter`. If Terminal is already running, Dwight asks the desktop to bring it forward. To find the app on disk instead, press `Shift+Enter` when Reveal is available.

## What owns the app list?

- **`plugins/app-launcher`**, a linked Rust [plugin](../PLUGINS.md#commands-views-and-host-operations), owns discovery, the watch subscription, installation records, duplicate labels and running state. In [1a](../ROADMAP.md#phase-1a-daily-driver-mvp) `@builtin/app-launcher:open` only publishes rows. It needs no query or action handler.
- **`dwight-core`** indexes those rows in the shared catalog, ranks permitted matches and authorizes the bound launch. **`dwight-os`** keeps native locators private and verifies the installation at use.
- **`dwight-ui`** owns input, selection, layout and focus. Start with `compact` Root Search on macOS. Phase 1b adds the Action Panel, Reveal and CLI access; later phases add `list` (2), `preview` (3) and MCP (4).

## Catalog publication

1. **Subscribe before listing.** The plugin uses scoped [`WatchApps` and `ListApps`](../PLUGINS.md#typed-host-operations) under `os:apps:read`. Scan on a bounded worker independently of typing. Changes or watcher overflow during a scan mark it dirty. Serialize the final dirty check with publication; discard a dirty candidate and rescan.
2. **Build one `Row` per installation.** Use `app_id` as item ID. Include title, keywords, icon reference, a location subtitle for duplicates and the declared `launch` action bound to internal `LaunchApp(app_id, version)`. Include a running badge only for a verified instance.
3. **Replace atomically.** Use the registration’s private `PublishCatalog` handle. The [core](../CORE-DATA-MODEL.md#app-catalog) validates the whole replacement, rechecks registration, scope and freshness and swaps the source snapshot and matching data together. Reject stale scans and badge updates.
4. **On disable or loss of read access**, stop watching, retire the registration’s source and withdraw its rows, previews and uncommitted actions immediately. Re-enable with a fresh registration. Keep tracking committed launches. Loss of launch permission alone leaves permitted search available.

## Find an app

1. **Type `term`.** `open_session` constructs a Rust `Session` synchronously over ready memory. The UI calls `query` once per committed edit. [Root Search](../SEARCH.md#routing-a-query) matches permitted catalog fields locally, with zero plugin calls. Each attempt, including a replacement at the same edit, gets a fresh `RequestStamp`.
2. **Choose a match.** The UI receives a [whole `Rows` snapshot](../CORE-DATA-MODEL.md#sessions-and-snapshots) with badges. From Phase 2, static commands can appear; an explicit alias outranks learned preferences. Move locally with `Ctrl+J` / `Ctrl+K`. A running dot can change without moving the highlight, caret or rows. New matches wait until the next search.
3. **Inspect an app later.** Add `query` when a dedicated view needs data. `Mod+L` switches supported [layouts](../PALETTE.md#layout-resolution) locally, preserving text and selection. Fetch missing details after a 25 ms dwell using a scoped preview token. Cancel on movement and discard obsolete replies. Show bundle ID and version where available; show PID or memory only with verified association and permission.

## Open or focus

1. **Press `Enter` on a current row.** `activate` resolves the [private immutable binding](../PROTOCOL.md#action-validation-and-errors) for the selected installation against the current catalog.
2. **Verify and launch once.** Require `os:apps:launch`. The [adapter](../ARCHITECTURE.md#desktop-integrations) verifies the exact installation on disk at [commit](../CORE-DATA-MODEL.md#commit-exactly-once). Never retry by name.
3. **Hand off focus.** On successful submission dismiss only the current palette, leaving focus to the launched app.

### Launch handoff

| Stage | What the caller observes |
|---|---|
| Before submission | A changed target returns `stale_view`, a definite OS refusal returns `launch_failed`. Keep the current palette open and explain the error. |
| Submitted | Return `status = "submitted"` and `app_id` when the OS launch call returns without immediate error. Enqueuing work inside Dwight is insufficient. End the adapter deadline here. Do not wait for app startup, Gatekeeper or focus. |
| Completion | Correlate any later callback to the original dispatch. Record success or show a late failure in menu-bar status. Never reopen the palette, change a later view or replay the launch. Record observed focus separately as `focused`, `not_focused` or `unknown`. |

Expiry before commit gives `timeout`. Uncertain submission, including a lost reply after dispatch, gives `outcome_unknown`; verify before trying again. A slow completion after known submission does not change the original result.

**[Fast typing](../PALETTE.md#fast-typing-and-activation):** If `Enter` precedes a current match, press again once it appears. Phase 1b reviews repeat-press measurements only.

**Learning:** Only confirmed `Opened` for an eligible desktop selection can update [ranking history](../domain.md#ranking-history), at most once. Submission and focus alone never train. See [history controls](../CONFIGURATION.md#settings-and-local-data) and [how the core saves and clears history](../CORE-DATA-MODEL.md#learn-save-and-clear).

## Reveal, copy or manage an app

Open `Mod+.` on the selected row. The plugin supplies registered action references; the host filters and rechecks each one for that app and desktop. Omit unavailable actions and their hints. Never substitute another operation for a missing shortcut.

| Choice | What happens after validation |
|---|---|
| Reveal (`Shift+Enter`) | Ask the file manager to select the resolved installation. Require `os:open` and any grants for that target. Opening the application itself would be the wrong result. |
| Copy Path or Copy Bundle/App ID | Bind `Copy(text)` to the authorized field. Offer Path only when available. Require `clipboard:write` and await the originating UI’s acknowledgement. |
| Hide or Quit | For a verified running target, request hiding or a normal quit where supported. Respect cancellation, including an app declining to quit. Refresh observed state before changing the indicator. |
| Force Quit | Treat as destructive. The [confirmation dialog](../../design/dwight-ui-design.md#45-action-panel-and-confirmation) names the app and warns of lost work. Focus Cancel first. Provide no default shortcut. Cancel or a changed target stops dispatch. |
| Restart | Proposed behavior: request a normal quit, wait for verified exit, then revalidate and launch once. If quit fails, stop. If reopening fails, report that the app exited and remains closed. |

In 1b, `RevealApp` revalidates the same ID and version before asking Finder to select the bundle. Hide Reveal if unsupported. Never substitute `Open(target)` or select a different copy.

**Open contracts:** Process controls need typed operations, target identity checks, results and confirmation rules under `os:process:manage`; relaunch also requires `os:apps:launch`. Define any additional runtime metadata reads before exposing them. A displayed PID alone cannot authorize an operation.

## Desktop differences

### macOS catalog

1. **Scan known roots** on a worker: `/Applications`, `/System/Applications` and `~/Applications`, including subdirectories such as Utilities. Stop at application bundles. Exclude nested helpers and background-only bundles. Include Finder at `/System/Library/CoreServices/Finder.app`. Check Safari and Finder explicitly using public `NSWorkspace` bundle lookup where needed. Discovery must work without Spotlight indexing or private LaunchServices enumeration.
2. **Identify installations.** Deduplicate paths resolving to the same bundle. Derive a stable opaque `app_id` from the bundle identifier and canonical installation URL. Keep paths out of ranking history and external IDs. Two copies at different URLs get different IDs; a move creates a new ID. Show location subtitles for duplicate names. Bind the row version to the observed file identity and bundle version so replacement at the same path invalidates pending activation.
3. **Refresh.** Watch roots for additions, removals and changes. Reconcile a missed event or watcher overflow with a [rescan](../SEARCH.md#rebuilding-an-index). Recheck the bound identity before submission, even if a watcher event is still queued.
4. **Launch by URL.** Use public `NSWorkspace` APIs for the selected bundle URL. Activate a running instance only when its installation matches. If macOS cannot distinguish copies, refuse an ambiguous request. Verify the actual launched URL across full-screen Spaces in Phase 0.

**Proposed ID format:** `dwight-os` derives `AppId` as `mac-` plus the first 32 lowercase hex digits of SHA-256 over the bundle ID and canonical installation URL, in that order. Prefix each UTF-8 string with its byte length as a big-endian `u32`. Fix canonicalization and test vectors before release to preserve ranking history. Updating in place preserves `AppId` and changes `InstallVersion`.

### Other desktops

- **Linux:** Resolve `.desktop` entries by desktop file ID in XDG precedence order, honor active-desktop visibility and use a desktop-entry-aware launch API. Respect Wayland compositor and X11 window-manager activation decisions. Probe the actual session backend.
- **Windows:** Use Start Menu and registered applications. Respect foreground activation restrictions. [Platform qualification](../PERFORMANCE.md#platform-qualification) is separate for each desktop.

## Terminal and MCP

Use fixed [resident controls](../PROTOCOL.md#connection-and-initialization) subject to [peer verification](../PROTOCOL.md#local-peer-identity). Require [headless consent](../CONFIGURATION.md#headless-consent) only for access that relies on Dwight’s OS consent, such as protected files or calendar data. Ordinary permitted app launches need no headless consent. No resident gives `service_unavailable`; launch without an eligible desktop gives `ui_unavailable`.

- **Find or explain (1b):** `dwight search "visual studio" --json` and `dwight explain ter --json` use the same permitted scoring pass. [Explain](../CLI.md#explain-a-search-result) includes the catalog generation and score contributions. CLI may read personalized order; it never trains.
- **Launch (1b):** `dwight run app-launcher:open "Ghostty"` sends `{"name":"Ghostty"}`. Accept exactly one nonempty string field, `name` or `app_id`. Resolve one exact permitted match or return `app_not_found` or `ambiguous_app` without dispatch. Bind the resolved installation and use the same launch checks. If confirmation is required, use a [single-use interactive CLI challenge](../CLI.md#arguments-output-and-confirmation) on the same connection with unchanged arguments and target. Default to Cancel; fail unattended. On submission return only `{"status":"submitted","app_id":"…"}`.
- **List by agent:** [MCP defaults](../MCP.md#default-access) allow `dwight_apps_list` to return installed names and IDs only. Apply that scope to `dwight_search` too. `dwight://apps/running` needs separate resource and underlying read grants. MCP neither uses nor changes ranking history.
- **Launch by agent:** `dwight_app_launch` starts off. Require publication eligibility, explicit tool and `@builtin/app-launcher:open:launch` grants and underlying authorization. Use the same exact resolution and launch checks. Protected actions require fresh desktop confirmation.

## Refresh and recovery

During initial indexing show progress and keep available commands searchable. During a [rebuild](../SEARCH.md#rebuilding-an-index) serve the last permitted snapshot. Retry failed scans with backoff. Consider incremental updates only if repeated scans delay publication or cost too much under churn.

Cancel superseded reads. A new source snapshot preserves unchanged bindings. Withdrawal or changed meaning invalidates the old selection immediately, even if identical values return. Keep replacements unselectable until a fresh search; never transfer the highlight to a neighbor.

## Performance

Use the [Phase 0 catalog benchmark](../PERFORMANCE.md#phase-0-two-independent-decisions) and [shared targets](../PERFORMANCE.md#latency-and-resource-targets). Dispatch is an additional proposal.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Open the warm palette | OS shortcut event to first visible, input-ready frame | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| Type `term` against 500 app/command entries | Core receives query to local catalog results ready for display, including queueing, policy and ranking | < 5 ms |
| Same edits, current matches | UI input commit to first matching frame submitted to the GPU | < 12 ms |
| Same edits, visible matches | UI input commit to first matching frame actually presented | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| `Enter` on a current Terminal row, no confirmation | `activate` to launch adapter entry, including target and grant checks | < 5 ms |
| Warm adapter submits immediately, completion delayed five seconds | `Enter` keydown to first presented frame without the palette | < 35 ms at 60 Hz; < 25 ms at 120 Hz |

`term` must issue zero plugin queries, even with a stalled command. Record OS acceptance, app startup and observed focus separately.

## Acceptance cases

Use [test adapters](../ARCHITECTURE.md#shared-code-and-native-adapters) and a revocation hook in 1a. Repeat with user configuration reload in 1b. Verify real focus on each desktop.

| Scenario | Expected result |
|---|---|
| Stall discovery 250 ms; open and type `term` immediately | All four characters arrive once. Typing causes no plugin, scan or watch calls. |
| Disable App Launcher mid-scan, then re-enable and deliver the old batch | Withdraw app rows and prevent pending launches. Only the new registration can publish. Calculator still answers. |
| Change an installation during a scan; then overflow the watcher | Only a complete clean rescan can replace the permitted snapshot. |
| Press `Enter` before Terminal appears; deliver a superseded attempt last | Only the current result appears. Launch requires a fresh press. |
| Update only the running dot, double-press `Enter` and reopen before the launch reply | One launch of the original installation. No duplicate learning or dismissal of the new session. |
| Remove and restore the pinned app before commit or revoke launch permission | Zero launches. A denied launch leaves permitted search usable. |
| Clear history during a write and deliver `Opened` after clear; restart | Neither the write nor the completion restores history. |
| Two visible apps named Ghostty; run the CLI example | Ambiguity error, nonzero exit, no launch. |
| Refuse before submission, then submit and delay completion by five seconds | Refusal keeps the palette open. Submission dismisses promptly. Late failure reaches status only. Neither case retries. |
| Disable Spotlight indexing and install two copies with the same bundle ID | Safari, Finder and the user copy remain discoverable. Each copy has its own ID and ranking history. Replacing a bundle after selection invalidates the action. |
| Request a default MCP listing, then try to launch a listed ID | Only names and IDs are returned. The launch is denied without prompting. |
