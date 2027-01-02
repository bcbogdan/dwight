# App Launcher

[Dwight docs](README.md) · [Plugin SDK](plugins.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Planned · `@builtin/app-launcher`

App Launcher finds installed apps and opens the exact copy you choose, or switches to it if it is already running. This page covers discovery, launch, app actions and terminal access.

You’re editing a file and need a terminal. Open Dwight, type `term`, highlight Terminal and press `Enter`. If Terminal is already running, Dwight asks the desktop to bring it forward. To find the app on disk instead, press `Shift+Enter` when Reveal is available.

| At a glance | |
|---|---|
| Source | `plugins/app-launcher`. It contributes installations only, no command row. |
| Default layout | `compact` in Root Search. A dedicated view may come later. |
| Capabilities | `os:apps:read`, `os:apps:launch`, `os:process:manage`, `os:open`, `clipboard:write` |
| First actions | Open/Focus (`Enter`), Reveal in file manager (`Shift+Enter`) |
| Later actions | Quit, Force Quit, Hide, Restart, Copy Path, Copy Bundle/App ID |
| [CLI](#terminal-and-mcp) | `dwight run app-launcher:open "Ghostty"`, `dwight search`, `dwight explain` |
| [MCP](#terminal-and-mcp) | `dwight_apps_list`, `dwight_app_launch` |

Offer only operations available for that app and desktop.

## What owns the app list?

- **`plugins/app-launcher`** is a first-party compiled-in Rust [module](plugins.md#commands-views-and-host-operations). It uses typed `dwight-os` adapters directly under core policy. It owns discovery, the watch subscription, installation records, duplicate labels and running state. `@builtin/app-launcher:open` only publishes rows. It needs no query or action handler. Until it has a view of its own, its title does not appear in search.
- **`dwight-core`** indexes those rows in the shared catalog, ranks permitted matches and authorizes the bound launch. **`dwight-os`** keeps native locators private and verifies the installation at use.
- **`dwight-ui`** owns input, selection, layout and focus. Start with `compact` Root Search on macOS. Expose Reveal through the Action Panel and `Shift+Enter` when supported.

## Catalog publication

1. **Subscribe before listing.** The plugin uses scoped [`WatchApps` and `ListApps`](plugins.md#typed-host-operations) under `os:apps:read`, at startup and on changes. Scan on a bounded worker independently of typing. Debounce and coalesce watcher events over a short quiet window (e.g., 250–500 ms with a ~2 s max-wait cap). Ignore irrelevant inner-bundle churn so auto-updating apps do not trigger continuous discard-and-rescan storms. Relevant changes or watcher overflow during a scan mark it dirty. Serialize the final dirty check with publication; discard a dirty candidate and rescan.
2. **Build one `Row` per installation.** Use `app_id` as item ID. Include title, keywords, a location subtitle for duplicates and the declared `launch` action bound to internal `LaunchApp(app_id, version)`.
3. **Replace atomically.** Use the registration’s private `PublishCatalog` handle. The [core](core.md#app-catalog) validates the whole replacement, rechecks registration, scope and freshness and swaps the source snapshot and matching data together. Reject stale scans.
4. **Publish running status separately.** Send badges for verified instances through `PublishStatus`, keyed by item and version. Show an indicator only when the OS can establish that state. Update the in-memory status map silently when hidden and publish view snapshots only while a palette session is open (zero UI wakeups or redraws while hidden). Starting or quitting an app never rebuilds the catalog, restarts a search or changes a binding. Reject stale updates.
5. **On disable or loss of read access**, stop watching, retire the registration’s source and withdraw its rows, previews and uncommitted actions immediately. Re-enable with a fresh registration. Keep tracking committed launches. Loss of launch permission alone leaves permitted search available.

## Find an app

1. **Type `term`.** `open_session` constructs a Rust `Session` synchronously over ready memory. The UI calls `query` once per committed edit. [Root Search](search.md#routing-a-query) matches permitted catalog fields locally under the shared [matching rules](search.md#matching-a-large-catalog), with zero plugin calls. App Launcher publishes into the catalog asynchronously, never in response to typing. Each attempt gets a fresh `RequestStamp`. A catalog refresh during matching does not restart it; the core drops apps that were removed, replaced or revoked before showing the result.
2. **Choose a match.** The UI receives a [whole `Rows` snapshot](core.md#sessions-and-snapshots) with badges. Static commands can appear. Order follows the shared [ranking rules](search.md#ranking-and-fallback-actions), so an explicit alias comes first. Move locally with `Ctrl+J` / `Ctrl+K`. A running dot can change without moving the highlight, caret or rows. New matches wait until the next search.
3. **Inspect an app later.** Add `query` when a dedicated view needs data. `Mod+L` switches supported [layouts](ui.md#layout-resolution) locally, preserving text and selection. After the [preview dwell](ui.md#preview), call `preview` with the row's preview handle. Cancel on movement and discard obsolete replies. Show bundle ID and version where available; show PID or memory only with verified association and permission.

## Open or focus

1. **Press `Enter` on a current row.** `activate` takes the row's opaque handle and resolves the [private immutable binding](core.md#action-validation-and-errors) for that installation against the current catalog.
2. **Check, commit and launch.** Require `os:apps:launch`. The [adapter](architecture.md#desktop-integrations) checks the exact installation on disk without a lock. The core then makes its [in-memory commit](core.md#commit-at-most-once) and the adapter submits immediately. Typing stays responsive even if the disk stalls. Never retry by name.
3. **Hand off focus.** On submission dismiss only the current palette, leaving focus to the launched app.

### Launch handoff

On macOS, [`NSWorkspace.openApplication`](https://developer.apple.com/documentation/appkit/nsworkspace/openapplication(at:configuration:completionhandler:)) returns no result. It reports success or an error later, in its completion handler. Dwight can therefore keep the palette open only for problems it finds first.

| Stage | What the caller observes |
|---|---|
| Preflight | A changed target returns `stale_view`, a bundle that cannot launch returns `launch_failed` and a missing grant returns `permission_denied`. Keep the current palette open and explain the error. |
| Submitted | Return `status = "submitted"` and `app_id` once the OS call returns. Enqueuing work inside Dwight is insufficient. End the adapter deadline here. Do not wait for app startup, Gatekeeper or focus. An OS that reports an immediate refusal is treated like a preflight failure. |
| Completion | Correlate the callback to the original dispatch. Success is `Opened`, for a new launch or a verified instance that was already running. Show an OS refusal or other failure as a [menu-bar notice](core.md#outcomes-after-dismissal). Never reopen the palette, change a later view or replay the launch. Record observed focus separately as `focused`, `not_focused` or `unknown`. |

Use the same call to open an app that is already running, so its success is also confirmed. Compare the completed instance's bundle URL with the selected installation. Report a mismatch as a late failure and do not train on it, except for the translocated apps [described below](#when-macos-does-not-say-which-copy-opened). Another process can still replace the bundle between the check and the OS call; this comparison catches a different path, not a swap at the same path.

**Checking the target:** resolve the links on the chosen path again, derive the ID and `InstallVersion` with the same code as the scan, and refuse any difference as `stale_view`. An ID that the last complete listing did not contain is refused the same way. A name that now differs only in case is a move and is refused too. A program that nobody may execute or was already missing when listed is `launch_failed`, as is a disk fault. Checks run apart from scans, so `Enter` never waits for one.

**Making the call:** redeem the permit and call `NSWorkspace` on the main thread, as [Desktop adapters](core.md#desktop-adapters) asks. Apple's reference for the method names no required thread, and its [thread safety summary](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Multithreading/ThreadSafetySummary/ThreadSafetySummary.html) does not list `NSWorkspace` as safe elsewhere. Prepare everything else first, so only the call follows the permit. The handler runs on a concurrent queue.

**Several copies:** set `allowsRunningApplicationSubstitution` to `false`. Apple's header asks for this when the user chooses “a particular installation”; otherwise a running copy with the same bundle ID would come forward instead. Refuse the launch before commit only if another copy is installed and macOS reports a running instance without saying where it is.

#### When macOS does not say which copy opened

Report `Unobservable`, which shows no notice and trains nothing, in these cases:

- The opened instance has no bundle URL, or the handler is discarded without being called.
- The app runs from a randomized [`AppTranslocation`](https://developer.apple.com/forums/thread/724969) path and its bundle has the requested name. macOS does this to some quarantined apps and, reportedly, to every iPhone and iPad app. The path cannot show which copy it came from. Under any other name it is a mismatch.

Expiry before commit gives `timeout`. Uncertain submission, including a lost reply after dispatch, gives `outcome_unknown`; verify before trying again. A slow completion after known submission does not change the original result.

**[Fast typing](ui.md#fast-typing-and-activation):** If `Enter` precedes a current match, press again once it appears.

**Learning:** Only confirmed `Opened` for an eligible desktop selection can update [ranking history](search.md#learning-from-selections), at most once. That includes switching to an app that is already running. Submission and observed focus alone never train. See [history controls](configuration.md#settings-and-local-data) and [how the core saves and clears history](core.md#learn-save-and-clear).

## Reveal, copy or manage an app

Open `Mod+.` on the selected row. Reveal ships first; the other choices come later. The plugin supplies registered action references; the host filters and rechecks each one for that app and desktop. Omit unavailable actions and their hints. Never substitute another operation for a missing shortcut.

| Choice | What happens after validation |
|---|---|
| Reveal (`Shift+Enter`) | Ask the file manager to select the resolved installation. Require `os:open` and any grants for that target. Opening the application itself would be the wrong result. |
| Copy Path or Copy Bundle/App ID | Bind `Copy(text)` to the authorized field. Offer Path only when available. Require `clipboard:write` and await the originating UI’s acknowledgement. |
| Hide or Quit | For a verified running target, request hiding or a normal quit where supported. Respect cancellation, including an app declining to quit. Refresh observed state before changing the indicator. |
| Force Quit | Treat as destructive. The [confirmation dialog](../design/dwight-ui-design.md#45-action-panel-and-confirmation) names the app and warns of lost work. Focus Cancel first. Provide no default shortcut. Cancel or a changed target stops dispatch. |
| Restart | Proposed behavior: request a normal quit, wait for verified exit, then revalidate and launch once. If quit fails, stop. If reopening fails, report that the app exited and remains closed. |

`RevealApp` revalidates the same ID and version before asking Finder to select the bundle. Report that the request was submitted; Finder may not confirm the selection. Hide Reveal if unsupported. Never substitute `Open(target)` or select a different copy.

**Open contracts:** Process controls need typed operations, target identity checks, results and confirmation rules under `os:process:manage`; relaunch also requires `os:apps:launch`. Define any additional runtime metadata reads before exposing them. A displayed PID alone cannot authorize an operation.

## Desktop differences

### macOS catalog

1. **Scan known roots** on a worker: `/Applications`, `/System/Applications` and `~/Applications`, including subdirectories such as Utilities. Stop at application bundles. Exclude nested helpers and bundles marked `LSBackgroundOnly`. Menu bar apps (`LSUIElement`) stay, because people do open them. Include Finder at `/System/Library/CoreServices/Finder.app`. Safari is a link in `/Applications` and is found like any other. Check Safari and Finder explicitly using public `NSWorkspace` bundle lookup where needed. Discovery must work without Spotlight indexing or private LaunchServices enumeration.
2. **Identify installations.** Deduplicate symlink aliases resolving to the same bundle within a scan (using [deterministic root/path precedence](#app-id)). Derive a stable opaque `app_id` from `(bundle_id, discovered_install_path)`. The path is the normalized bundle path inside the watched root, such as `/Applications/Ghostty.app`, not the symlink-resolved target. Keep raw paths out of ranking history and external IDs. Two copies at different install paths get different IDs; moving an installation to a different path creates a new ID. Show location subtitles for duplicate names. Icons wait for a design decision; the UI shows initials.
3. **Track versions.** Derive `InstallVersion` as a 32-byte digest of the resolved canonical target, observed file identity and bundle version. The adapter derives it again to check a launch. Updating in place or retargeting a symlinked bundle (such as Homebrew Cask or Nix) preserves `AppId` and ranking history. It changes `InstallVersion`, so any underlying bundle change invalidates pending activation.
4. **Refresh.** Watch roots via FSEvents for additions, removals and bundle-level changes. Apply the [publication debounce and churn filter](#catalog-publication) to auto-updating apps in `/Applications`. Reconcile a missed event or watcher overflow with a [rescan](search.md#rebuilding-an-index). Recheck the bound identity before submission, even if a watcher event is still queued or debounced.
5. **Launch by URL.** Use public `NSWorkspace` APIs for the selected bundle URL. Activate a running instance only when its installation matches. If macOS cannot distinguish copies, refuse an ambiguous request. Verify the actual launched URL across full-screen Spaces during signed Mac qualification.

**Reading the folders:** search the real folders in each root at any depth. Follow links, but not to a folder that contains a root, and search at most five levels below a linked folder. Otherwise a link to a whole disk would be walked on every scan and could raise macOS privacy prompts. Apps in Homebrew packages were at most five levels down when this was checked; Nix was not checked. Count the folders left out for diagnostics, without naming them. The search never enters a bundle, yet a link straight to an app inside one is listed, because the user put it there. Skip names starting with a dot, bundles that are damaged or name no executable, and folders that Finder shows as one file. A subfolder the user has no permission to open is skipped. An unreadable root or any other I/O error fails the scan.

**iPhone and iPad apps** have no `Contents/Info.plist`. Read the bundle behind their `WrappedBundle` link instead.

**Names:** show the bundle's name in a language the user reads if the user has not renamed the bundle, otherwise its file name. Its other names become keywords. The location is the parent folder, or the full path if two copies would otherwise look the same.

**Versions:** the file identity covers the bundle folder and the inode, size and modification time of `Info.plist`, the executable and the code signature's `CodeResources`, because installers can rewrite files without replacing the folder. Leave out change times: macOS alters them when it clears the quarantine flag. A file rewritten at the same length with its old modification time restored is therefore not noticed.

**Watching:** FSEvents does not follow links, so also watch the real folder behind each link the scan used, and the folder holding each link. Report the latter only when that link's target changed. Do not watch a folder that contains a root, such as the home folder. Retargeting a link there, including `~/Applications` itself, is noticed at the next scan.

**Fixture folders:** development builds read `DWIGHT_APP_ROOTS=<dir>` instead of the real folders. `<dir>` stands in for `/` and `<dir>/Home` for the home folder, so apps go in `<dir>/Applications`, `<dir>/System/Applications` and `<dir>/Home/Applications`. IDs and locations come out the same on every machine. `scripts/make-app-fixtures.sh` builds an example.

#### App ID

`dwight-os` derives `AppId` as `mac-` plus the first 32 lowercase hex digits of SHA-256 over `(bundle_id, discovered_install_path)`, in that order. Prefix each UTF-8 string with its byte length as a big-endian `u32`. Ranking history stores these IDs, so changing any rule below loses it. [Test vectors](../crates/dwight-os/src/app_id_vectors.tsv) fix the result.

- **Bundle ID:** the exact `CFBundleIdentifier`, or an empty string if there is none. An update that changes it creates a new ID.
- **Path:** the root as spelled here (`/Applications`, `/System/Applications`, `~/Applications` or `/System/Library/CoreServices/Finder.app`), then each folder entry's name as stored on disk, joined by single slashes. Keep the `~`: the ID then survives a renamed home folder and no username is hashed. Every other root starts with `/`, so a folder named `~` cannot collide.
- **Unicode and case:** convert the path to NFC. Keep its case, because a case-sensitive volume can hold both spellings. Changing only the case of a name is a move. Skip names that are not UTF-8.
- **Several paths to one bundle:** compare bundles by device and inode, never by path. Use the path through the fewest links below its root, then the first root in the order above, then the lowest path, comparing bytes folder by folder. A link counts once however many links its target leads through. Adding an alias to an app in a real folder therefore never changes its ID. An app reached only through links can change its ID when a link with precedence is added or removed.
- **Same ID for two bundles:** possible only for names that differ just in Unicode form, on a foreign volume behind a link. Keep the one with the preferred path and skip the other.

### Other desktops

- **Linux:** Resolve `.desktop` entries by desktop file ID in XDG precedence order, honor active-desktop visibility and use a desktop-entry-aware launch API. Respect Wayland compositor and X11 window-manager activation decisions. Probe the actual session backend.
- **Windows:** Use Start Menu and registered applications. Respect foreground activation restrictions. [Platform qualification](performance.md#platform-qualification) is separate for each desktop.

## Terminal and MCP

Use fixed [resident controls](protocol.md#connection-and-initialization) subject to [peer verification](protocol.md#local-peer-identity). Require [headless consent](configuration.md#headless-consent) only for access that relies on Dwight’s OS consent, such as protected files or calendar data. Ordinary permitted app launches need no headless consent. No resident gives `service_unavailable`; launch without an eligible desktop gives `ui_unavailable`.

- **Find or explain:** `dwight search "visual studio" --json` and `dwight explain ter --json` use the same permitted scoring pass. [Explain](cli.md#explain-a-search-result) includes the catalog generation and score contributions. CLI may read personalized order; it never trains.
- **Launch:** `dwight run app-launcher:open "Ghostty"` sends `{"name":"Ghostty"}`. Accept exactly one nonempty string field, `name` or `app_id`. Resolve one exact permitted match or return `app_not_found` or `ambiguous_app` without dispatch. Before the first scan finishes return [`not_ready`](protocol.md#catalog-readiness). Bind the resolved installation and use the same launch checks. If policy requires confirmation, [refuse the CLI request](cli.md#arguments-output-and-confirmation). On submission return only `{"status":"submitted","app_id":"…"}`.
- **List by agent:** [MCP defaults](mcp.md#default-access) allow `dwight_apps_list` to return installed names and IDs only. Apply that scope to `dwight_search` too. `dwight://apps/running` needs separate resource and underlying read grants. MCP neither uses nor changes ranking history.
- **Launch by agent:** `dwight_app_launch` starts off. Require publication eligibility, explicit tool and `@builtin/app-launcher:open:launch` grants and underlying authorization. Use the same exact resolution and launch checks. Protected actions require fresh desktop confirmation.

## Refresh and recovery

During initial indexing show progress and keep available commands searchable. If `term` is already typed when the first scan finishes, add the apps automatically unless the user has started interacting with the results; then offer Update results. During a [rebuild](search.md#rebuilding-an-index) serve the last permitted snapshot. Retry failed scans with backoff. Consider incremental updates only if repeated scans delay publication or cost too much under churn.

Cancel superseded reads. A new source snapshot preserves unchanged bindings. Withdrawal or changed meaning invalidates the old selection immediately, even if identical values return. Keep replacements unselectable until a fresh search; never transfer the highlight to a neighbor.

## Glossary

**Installation**:
One copy of an app on the computer. Two copies of Ghostty with the same name can appear as separate results with different locations.

**App ID**:
The identity of a particular installation. On macOS, two copies can share a bundle identifier while having different app IDs, and moving a copy gives it a new app ID.
_Avoid_: Bundle ID

**Installation version**:
The file identity and release observed at an installation’s location. An in-place update can keep the app ID while invalidating a launch selected before the update.

**Running indicator**:
A badge for a verified running instance. Changing the badge preserves the selection. A missing badge can mean the state is unknown.

**Open/Focus**:
A request to open the selected installation or bring its running instance forward. [Submission, opening and focus](#launch-handoff) are separate events.

Also used here:

- [Core terms](core.md#glossary): Item key, Target version (here the installation version), Action binding, Commit, Submission, Completion and Unknown outcome.
- [Search terms](search.md#glossary): Local search catalog and Ranking history.
- [UI terms](ui.md#glossary): Reveal, which here selects the installed bundle.

## Performance

App Launcher has no numeric target of its own. Its workloads exercise shared targets, all unmeasured proposals. Use the [catalog benchmark](performance.md#scheduling-decisions).

| Workload | Measurement | Target |
|---|---|---|
| Open the warm palette | OS shortcut event to first visible, input-ready frame | Meets the [warm open target](ui.md#performance) |
| Type `term` against 500 app/command entries | Core receives query to local catalog results ready for display, including queueing, policy and ranking | Meets the [local ranking target](search.md#performance) |
| Same edits, current matches | UI input commit to first matching frame submitted to the GPU | Meets the [GPU submission target](ui.md#performance) |
| Same edits, visible matches | UI input commit to first matching frame actually presented | Meets the [presentation target](ui.md#performance) |
| `Enter` on a current Terminal row, no confirmation | `activate` to launch adapter entry, including target and grant checks | Meets the [adapter dispatch target](core.md#performance) |
| Warm adapter submits immediately, completion delayed five seconds | `Enter` keydown to first presented frame without the palette | Meets the [launch dismissal target](ui.md#performance) |

`term` must issue zero plugin queries, even with a stalled command. Record OS acceptance, app startup and observed focus separately.

## Testing

Use [test adapters](architecture.md#shared-code-and-native-adapters) and a revocation hook. Repeat with user configuration reload. Verify real focus on each desktop.

| Scenario | Expected result |
|---|---|
| Stall the first scan 250 ms; open and type `term` immediately | All four characters arrive once. Typing causes no plugin, scan or watch calls. Terminal appears when the scan finishes, without another edit. |
| Refresh the catalog and start and quit apps while `term` is matching | Matching runs once. Removed or replaced apps never appear. |
| Stall the disk check for 500 ms after `Enter`, then type | The edit appears immediately, the launch reports `cancelled` and nothing opens. |
| Disable App Launcher mid-scan, then re-enable and deliver the old batch | App rows are withdrawn and pending launches prevented. The retired registration and the stale source snapshot are rejected independently. Only a fresh publication from the new registration restores apps. File Search stays usable. |
| Change an installation during a scan; then overflow the watcher | Only a complete clean rescan can replace the permitted snapshot. |
| Press `Enter` before Terminal appears; deliver a superseded attempt last | Only the current result appears. Launch requires a fresh press. |
| Update only the running dot, double-press `Enter` and reopen before the launch reply | One launch of the original installation. No duplicate learning or dismissal of the new session. |
| Remove and restore the pinned app before commit or revoke launch permission | Zero launches. A denied launch leaves permitted search usable. |
| Clear history during a write and deliver `Opened` after clear; restart | Neither the write nor the completion restores history. |
| Two visible apps named Ghostty; run the CLI example | Ambiguity error, nonzero exit, no launch. |
| Fail preflight, then submit and delay a success or OS refusal by five seconds | Preflight failure keeps the palette open. Submission dismisses promptly. A late refusal reaches the menu bar only. No case retries. |
| Select Terminal while it is already running | The verified instance comes forward. Its successful completion trains once; observed focus alone does not. |
| Disable Spotlight indexing and install two copies with the same bundle ID | Safari, Finder and the user copy remain discoverable. Each copy has its own ID and ranking history. Replacing a bundle after selection invalidates the action. |
| Request a default MCP listing, then try to launch a listed ID | Only names and IDs are returned. The launch is denied without prompting. |
