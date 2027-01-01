# App Launcher

[Plugin specs](README.md) · Planned · `@builtin/app-launcher` · [Product summary](../SEARCH.md#app-launcher)

You’re editing a file and need a terminal. Open Dwight, type `term`, highlight Terminal and press `Enter`. If Terminal is already running, Dwight asks the desktop to bring it forward. To find the app on disk instead, press `Shift+Enter` when Reveal is available.

## What owns the app list?

An app’s name helps you find it. Its stable app ID determines what opens. A running indicator can change while you type.

- **`dwight-core`** watches the catalog, publishes searchable generations, ranks authorized results and owns the session, action targets and policy. Its `dwight-os` adapter discovers and launches apps.
- **App Launcher** is a module of `dwight-core`. Its stable command ID is `@builtin/app-launcher:open`. It uses the shared [view and action model](../PLUGINS.md#commands-views-and-host-operations) without requiring a plugin crate or a native child. The internal launch service enforces the current request's policy, deadline and cancellation.
- **`dwight-ui`** owns the draft, highlight, focus and rendering. The palette uses the embedded core directly. CLI and MCP use the [control API](../PROTOCOL.md#connection-and-initialization) for permitted operations.

The [first launcher](../ROADMAP.md#phase-1a-daily-driver-mvp) offers Open/Focus in `compact` Root Search on macOS. Phase 1b adds CLI search and launch, the Action Panel, Reveal and queued activation. The roadmap adds `list` in Phase 2, `preview` in Phase 3 and MCP in Phase 4.

## Find an app

1. **Start Dwight or install an app.** On startup and catalog changes, the core's catalog worker discovers apps through `dwight-os` under `os:apps:read`. It publishes stable app IDs and searchable metadata off the input path. Neither discovery nor refresh receives user text.
2. **Open the palette and type `term`.** The UI accepts edits during `session.open`, then sends the latest committed draft once via `session.query`. Each subsequent committed edit starts a new revision. For ordinary Root Search, the core matches the permitted snapshot locally with `nucleo`. Typing never rescans installed apps. An explicit provider prefix such as `= ` bypasses app matching.
3. **Choose a match.** The UI applies the latest [complete snapshot](../CORE-DATA-MODEL.md#sessions-and-snapshots). An exact calculator answer precedes host-ranked apps and, from Phase 2, static commands. An explicit manifest alias outranks learned preferences. `Ctrl+J` / `Ctrl+K` move the highlight locally and pin the selected key across reordering. Background updates refresh verified running indicators without moving the caret.
4. **Inspect an app.** Open the dedicated launcher view and use `Mod+L` to cycle supported `list` and `preview` layouts. The core resolves the layout before `query` with `scope = "command"`. Show available metadata such as bundle ID and version; show PID or memory only when the adapter can associate them with that app and policy permits. Unknown running state stays unmarked.

For a lazy detail pane, the UI requests `preview.fetch` after a 25 ms dwell. The core calls `preview` with the item’s scoped token. Moving away cancels the read; ignore chunks for the old request even if they arrive first. [Layout changes](../PALETTE.md#layout-resolution) preserve text and the selected key when possible.

## Open or focus

1. **Press `Enter`.** `action.execute` carries the session, view, revision, item key, item generation and action ID. The core looks up the [published binding](../PROTOCOL.md#action-validation-and-errors) for that installation and checks grants and `available_operations`. A changed installation invalidates the launch. Reordering or updating a running dot alone preserves it.
2. **Request activation.** The internal dispatcher authorizes `LaunchApp { app_id }` under `os:apps:launch`. Revalidate the installation and ask the [platform adapter](../ARCHITECTURE.md#desktop-integrations) to open or activate it once. Suppress repeated activation. Never retry by display name.
3. **Hand off focus.** Dismiss on successful submission without restoring the previous app. If focus loss already closed the session, never send `CloseOverlay` to a later view.

### Launch handoff

| Stage | What the caller observes |
|---|---|
| Before submission | A changed target returns `stale_view`, a definite OS refusal returns `launch_failed`. Keep the current palette open and explain the error. |
| Submitted | Return `status = "submitted"` and `app_id` when the OS launch call returns without immediate error. Enqueuing work inside Dwight is insufficient. End the adapter deadline here. Do not wait for app startup, Gatekeeper or focus. |
| Completion | Correlate any later callback to the original dispatch. Record success or show a late failure in menu-bar status. Never reopen the palette, change a later view or replay the launch. Record observed focus separately as `focused`, `not_focused` or `unknown`. |

If Dwight cannot establish whether submission happened, report `outcome_unknown`. The caller must verify before trying again. A slow completion after known submission does not change the original result.

**Fast typing (Phase 1b):** With no current result and a Root Search request already pending, retain one plain `Enter` for at most 100 ms. At `local_complete`, only an eligible top local result can run. For an app this means `@builtin/app-launcher:open:launch` without confirmation. Further typing, navigation, focus loss or expiry cancels it. Before a request exists, ask for another press when ready. [Full activation rules](../PALETTE.md#fast-typing-and-activation)

![A pending Enter may launch a current local match once within 100 ms. Further typing cancels the request, and expiry requires a new keypress.](../images/pending-enter.svg)

**Learning:** Update frecency and, from 1b, prefix affinity at most once on confirmed success for an explicit desktop selection. Skip learning if completion is unobservable or history was cleared or disabled in the meantime. Persist eligible field IDs and normalized prefix lengths locally, never raw queries, paths or arguments. [Disable or clear ranking history](../CONFIGURATION.md#settings-and-local-data) independently of the catalog.

## Reveal, copy or manage an app

Open `Mod+.` on the selected row. The plugin supplies registered action references; the host filters and rechecks each one for that app and desktop. Omit unavailable actions and their hints. Never substitute another operation for a missing shortcut.

| Choice | What happens after validation |
|---|---|
| Reveal (`Shift+Enter`) | Ask the file manager to select the resolved installation. Require `os:open` and any grants for that target. Opening the application itself would be the wrong result. |
| Copy Path or Copy Bundle/App ID | Resolve the requested field from authorized catalog data. Offer Path only for an available path. Await `CopyText { text }` (`clipboard:write`) from the originating UI before reporting success. |
| Hide or Quit | For a verified running target, request hiding or a normal quit where supported. Respect cancellation, including an app declining to quit. Refresh observed state before changing the indicator. |
| Force Quit | Treat as destructive. The [confirmation dialog](../../design/dwight-ui-design.md#45-action-panel-and-confirmation) names the app and warns of lost work. Focus Cancel first. Provide no default shortcut. Cancel or a changed target stops dispatch. |
| Restart | Proposed behavior: request a normal quit, wait for verified exit, then revalidate and launch once. If quit fails, stop. If reopening fails, report that the app exited and remains closed. |

In 1b, `RevealApp { app_id }` revalidates the same installation, then asks Finder to select its bundle. Hide Reveal if selection is unsupported. Never substitute Open or silently select a different copy.

**Open contracts:** Process controls need typed operations, target identity checks, results and confirmation rules under `os:process:manage`; relaunch also requires `os:apps:launch`. Define any additional runtime metadata reads before exposing them. A displayed PID alone cannot authorize an operation.

## Desktop differences

### macOS catalog

1. **Scan known roots** on a worker: `/Applications`, `/System/Applications` and `~/Applications`, including subdirectories such as Utilities. Stop at application bundles. Exclude nested helpers and background-only bundles. Include Finder at `/System/Library/CoreServices/Finder.app`. Check Safari and Finder explicitly using public `NSWorkspace` bundle lookup where needed. Discovery must work without Spotlight indexing or private LaunchServices enumeration.
2. **Identify installations.** Deduplicate paths resolving to the same bundle. Derive a stable opaque `app_id` from the bundle identifier and canonical installation URL. Keep paths out of ranking history and external IDs. Two copies at different URLs get different IDs; a move creates a new ID. Show location subtitles for duplicate names. Bind the row version to the observed file identity and bundle version so replacement at the same path invalidates pending activation.
3. **Refresh.** Watch roots for additions, removals and changes. Reconcile a missed event or watcher overflow with a [rescan](../SEARCH.md#rebuilding-an-index). Recheck the bound identity before submission, even if a watcher event is still queued.
4. **Launch by URL.** Use public `NSWorkspace` APIs for the selected bundle URL. Activate a running instance only when its installation matches. If macOS cannot distinguish copies, refuse an ambiguous request. Verify the actual launched URL across full-screen Spaces in Phase 0.

### Other desktops

- **Linux:** Resolve `.desktop` entries by desktop file ID in XDG precedence order, honor active-desktop visibility and use a desktop-entry-aware launch API. Respect Wayland compositor and X11 window-manager activation decisions. Probe the actual session backend.
- **Windows:** Use Start Menu and registered applications. Respect foreground activation restrictions. [Platform qualification](../PERFORMANCE.md#platform-qualification) is separate for each desktop.

## Terminal and MCP

- **Find or explain:** `dwight search "visual studio" --json` searches permitted entries. `dwight explain ter --json` uses the same catalog scoring pass and reports the generation and contributions without live providers. The local CLI can read personalized order; neither request trains it.
- **Launch (1b):** `dwight run app-launcher:open "Ghostty"` sends `command.invoke` with `{"name":"Ghostty"}`. Register `kind = "both"` and `invoke_action = "launch"`. Accept exactly one nonempty string field, `name` or `app_id`. Resolve an exact name or ID within the permitted catalog. Return `app_not_found` or `ambiguous_app` without dispatch on zero or multiple matches. On submission return only `{"status":"submitted","app_id":"…"}`. No resident gives `service_unavailable`; no eligible desktop gives `ui_unavailable`.
- **List by agent:** [MCP defaults](../MCP.md#default-access) allow `dwight_apps_list` to return installed names and IDs only. Apply that scope to `dwight_search` too. `dwight://apps/running` needs separate resource and underlying read grants. MCP neither uses nor changes ranking history.
- **Launch by agent:** `dwight_app_launch` starts off. Use the same invocation contract and require publication eligibility, explicit tool and `@builtin/app-launcher:open:launch` action grants, and underlying authorization. A protected request needs desktop confirmation. The list tool’s command mapping remains to be specified.

## Refresh and recovery

Keep the last permitted generation searchable during a [rebuild](../SEARCH.md#rebuilding-an-index). Reconcile changes before atomic publication. On queue overflow or scan failure, discard the replacement and rescan with backoff. With no valid generation, show indexing progress while other sources answer. Drop retired results and invalidate revoked rows, previews and pending actions immediately.

Cancel superseded reads and reject stale actions. Use the latest local snapshot after a refresh. If an external caller loses the reply after dispatch, report `outcome_unknown` and let the user verify. [Never replay actions](../PROTOCOL.md#action-validation-and-errors).

## Performance

Use the [shared targets](../PERFORMANCE.md#latency-and-resource-targets) and [benchmark protocol](../PERFORMANCE.md#benchmark-protocol): release builds, warm desktop app, fixed catalog, clock and history. Dispatch is an additional proposal. Measure each interval independently.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Open the warm palette | OS shortcut event to first visible, input-ready frame | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| Type `term` against 500 app/command entries | Core receives query to local catalog results ready for display, including queueing, policy and ranking | < 5 ms |
| Same edits, current matches | UI input commit to first matching frame submitted to the GPU | < 12 ms |
| Same edits, visible matches | UI input commit to first matching frame actually presented | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| `Enter` on a current Terminal row, no confirmation | Core receives `action.execute` to entry into the launch adapter, including target and grant checks | < 5 ms |
| Warm adapter submits immediately, completion delayed five seconds | `Enter` keydown to first presented frame without the palette | < 35 ms at 60 Hz; < 25 ms at 120 Hz |

Repeat while refreshing the catalog and delaying other providers past their deadlines. Local matching and `local_complete` must proceed independently of those providers. Record OS acceptance, target startup and observed focus separately from core dispatch; mark unobservable focus as unknown.

## Acceptance cases

Use [test adapters](../ARCHITECTURE.md#shared-code-and-native-adapters) for deterministic ordering and failures, then verify real focus on each desktop.

| Scenario | Expected result |
|---|---|
| Delay session creation 250 ms; type `term` immediately | All four characters arrive once. No catalog request contains them. |
| Press `Enter` during a pending search; return Terminal first locally and a late provider afterward | Phase 1a waits for a new press. From 1b, one eligible launch inside the window. Repeat with a further edit or expiry: zero launches. |
| Update only the running dot, double-press `Enter` and reopen before the launch reply | One launch of the original installation. No duplicate learning or dismissal of the new session. |
| Remove the pinned app before dispatch or revoke launch permission | No other row opens. A denied launch leaves permitted search usable. |
| Two visible apps named Ghostty; run the CLI example | Ambiguity error, nonzero exit, no launch. |
| Refuse before submission, then submit and delay completion by five seconds | Refusal keeps the palette open. Submission dismisses promptly. Late failure reaches status only. Neither case retries. |
| Disable Spotlight indexing and install two copies with the same bundle ID | Safari, Finder and the user copy remain discoverable. Each copy has its own ID and ranking history. Replacing a bundle after selection invalidates the action. |
| Request a default MCP listing, then try to launch a listed ID | Only names and IDs are returned. The launch is denied without prompting. |
