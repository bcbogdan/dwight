# Core

[Dwight docs](README.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Planned

`dwight-core` decides what a search shows, what the user may run and whether it runs. This document covers its responsibilities, the boundaries around it, and the models and state it keeps.

Type `term`, select Terminal and press `Enter`. A background scan might replace that installation or find a second copy. **The key identifies the item. The binding fixes what can run.** Only the selected installation may open.

[Boundaries](#data-boundaries) · [Identities](#identities) · [Ownership](#ownership-and-lifetimes) · [Registry](#command-registration) · [Catalog](#app-catalog) · [Sessions](#sessions-and-snapshots) · [Actions](#actions) · [Adapters](#desktop-adapters) · [Confirmation and errors](#action-validation-and-errors) · [Effects](#action-effects-and-navigation) · [Permissions](#permissions) · [Scheduling](#keeping-work-off-the-input-path) · [History](#ranking-history) · [Later consumers](#consumer-requirements)

## What the core owns

One core runs inside the [resident app](architecture.md#resident-desktop-and-shared-core). It owns one command registry, one local search catalog, ranking and its history, policy, scheduling, interactive sessions and every accepted action. Desktop and external searches read the same in-memory snapshots under different caller scopes.

| The core does not own | Owner |
|---|---|
| Draft text, IME, caret, highlight, scrolling, focus, layout and rendering | [`dwight-ui`](ui.md) |
| Feature state, watchers, private indexes, pickers and the meaning of item IDs | [Each plugin](plugins.md) |
| Native locators, window handles and OS calls | `dwight-os` adapters and `dwight-ui`, split by [OS ownership](architecture.md#os-ownership) |
| Sockets, framing and peer checks | The [control API](protocol.md) |

The [current objective](roadmap.md#current-objective) uses App Launcher publications and explicit File Search queries. Root Search opens in `compact`. Dedicated file views support filtering, paging and lazy previews. Calculator examples illustrate the planned `Answer` variant.

## Data boundaries

`dwight-core` depends on `dwight-sdk` for shared types. It has no dependency on Rune, `dwight-os` or a particular plugin. `dwight-ui` links the built-in modules and [injects the adapters](architecture.md#shared-code-and-native-adapters). Built-ins call those typed adapters directly and share the SDK's view, row and action types with the core.

| Boundary | What crosses it |
|---|---|
| [Linked plugins](plugins.md#sdk-consumers) | Command registrations, shared rows and declared actions. Plugins keep feature state, watchers and private indexes. |
| [Internal services](plugins.md#typed-host-operations) | Scoped catalog publication and typed OS requests and results. Native locators, window handles and Rune objects stay with their adapters. |
| [Local data](configuration.md#settings-and-local-data) | Validated startup settings and [ranking rows](#ranking-history). Sessions, indexes of published items and executable bindings stay in memory. |
| [Control API](protocol.md#connection-and-initialization) (planned) | Fixed methods with validated arguments and bounded results. External callers cannot supply a session, selection or binding. |

Pure `dwight calc` calls the shared evaluator directly and never reaches the core.

### Real trust boundaries

Enforce capabilities and policy where trust actually changes:

- OS and TCC permissions
- User-configured roots and exclusions
- External CLI and MCP callers over `control.sock`
- Destructive confirmations
- Future unsandboxed third-party native plugins

Do not capability-check trusted first-party Rust code against itself.

### Relationships

An `Item` is a [shared `Row` or an `Answer`](plugins.md#view-model). Only rows enter the catalog. A session has at most one current request, which can publish several view snapshots.

```mermaid
erDiagram
    Plugin ||--|{ Registration : owns
    Registration ||--o{ ActionDeclaration : declares
    Registration ||--o| CatalogSource : registers
    CatalogSource ||--o| SourceSnapshot : publishes
    SourceSnapshot o|--o{ Item : contains
    Registration ||--o{ Item : supplies
    Session ||--|{ ViewEntry : stacks
    Session ||--o| Request : "has current"
    ViewEntry ||--o{ Request : issues
    Request ||--o{ ViewSnapshot : publishes
    ViewSnapshot }o--o{ Item : displays
    Request ||--o{ Binding : retains
    Item ||--o{ Binding : offers
    ActionDeclaration o|--o{ Binding : describes
```

Each binding fixes one declared action, or a preview, on a displayed item. An accepted selection creates an operation that can outlive both item and session.

## Identities

Use [canonical IDs](cli.md#command-and-action-ids) for registration, grants and stored references. Only the CLI expands shorthand.

| Type | Example | Meaning |
|---|---|---|
| `PluginId` | `@builtin/app-launcher` | Stable owner, independent of a particular enablement |
| `CommandId` | `@builtin/app-launcher:open` | Plugin ID plus command name |
| `ActionName` | `launch` | Local to the command; canonical ID `@builtin/app-launcher:open:launch` |
| `ItemKey` | (`@builtin/app-launcher:open`, `mac-7f3a…`) | `CommandId` plus opaque item ID: 1 to 128 ASCII letters, digits, `.`, `_` or `-` |

Two commands may both return `terminal`. A plugin defines the stability of its item IDs. An [installation](plugin-app-launcher.md#macos-catalog) keeps its key across restarts and in-place updates; replacement changes its opaque `version`, moving it changes its key. A live answer can reuse an item ID across queries without granting access to any earlier value. The UI uses `ItemKey` only to keep its highlight and scroll position.

Use process-local identities for independent lifetimes. Never reuse a retired identity, persist it or accept it as external authority.

| Identity | What it protects |
|---|---|
| Registration handle | One enablement of a command and its optional publisher. Re-enabling creates new handles. |
| Source snapshot | One accepted replacement from a live source |
| `RequestStamp` | One attempt: an edit, a return to a view, Retry, Update results or Rescan. Fresh even for unchanged text. |
| Snapshot sequence | A request-scoped identity that increases on each publication. Reject sequences from other stamps. |
| `SelectionHandle` | One uninterrupted offer of one action, or a preview, on one item. It privately binds the stamp, `ItemKey`, action and exact payload. |
| Read identity | One page or preview read, independent of other reads for the same request |
| `OperationId` | One accepted activation through settlement and any later completion |
| `HistoryEpoch` | Learning and ranking since the last clear or history setting change |

The catalog generation shown by [`dwight explain`](search.md#explaining-a-ranking) labels the permitted snapshot for diagnostics only. It grants no authority. Grants can change independently of every identity above, so recheck live policy even for cached results.

## Ownership and lifetimes

| Owner | State it alone changes | Lifetime |
|---|---|---|
| Command registry | Validated registrations and prefix reservations | Resident app, including while hidden |
| Local search catalog | Discoverable command fields, source snapshots, matching data and a separate running-status map | Resident app, including while hidden |
| Linked App Launcher | Installations, watchers, observed running status and rescans | While enabled and authorized |
| Core `Session` | Live view entries (validated view stack), current request, latest snapshot, private bindings and one action slot | `open_session` until close or drop. Popping a view releases its entry sooner. |
| File Search picker | One listing and its match state | Owned by the plugin, not the session. It stays warm across dismissal for a short idle TTL. Revocation or a root or exclusion change disposes it immediately, as do the other [picker triggers](plugin-file-search.md#macos-picker). |
| Core operation tracker | Accepted operations, late completions and undelivered outcomes | Until settled and any completion observed, or quit |
| History owner | Frecency, epoch and pending writes | Resident app |
| `dwight-ui` | Per-view presentation and input state (layout, draft, IME, caret, highlight, scroll and focus) | [Defined by the palette](ui.md) |

Owners publish immutable snapshots (`Arc`). Old snapshots live until their last reader exits; retaining one confers no right to publish or execute. Hold no lock across an `await`, plugin call, scan, filesystem check, OS call or SQLite write.

## Command registration

One registry maps each `CommandId` to its owner, discovery fields, prefixes, actions, permissions and any source or handlers. Apply the [SDK registration rules](plugins.md#command-registration) before exposure. Declarations confer no grants.

| Linked command | Contribution | Primary action |
|---|---|---|
| `@builtin/app-launcher:open` | Published installation rows. No query handler or view, so its title is not searchable. | `launch` → internal `LaunchApp(app_id, version)` |
| `@builtin/file-search:search-files` | `fs ` or explicit view, scoped system search | Open the bound result |
| `@builtin/file-search:search-folders` | Explicit folder-only search | Open or browse the selected directory |
| `@builtin/file-search:search-file-contents` | Explicit scoped content search | Open the bound file |

[Root Search](search.md#how-the-core-index-works) decides which command fields are searchable. Selecting a command title binds to its live registration, then opens its dedicated view or collects inputs locally. A title match supplies neither a query argument nor approval to mutate.

Disable retires the registration. Stop producers, cancel reads, withdraw discovery entries and results, invalidate bindings and cancel uncommitted actions. Keep prefixes reserved even on denial. Reject retired publications and replies; track committed operations to completion. Exercise revocation through a test hook and configuration reload.

## App catalog

App Launcher publishes into the local catalog independently of typing. The core holds only rows needed for matching, display and binding.

1. **Register.** Give the linked producer a private `PublishCatalog` handle scoped to its source and command. The host sets visibility, grants, item and byte limits.
2. **Prepare.** [Watch before scanning](plugin-app-launcher.md#catalog-publication). Debounce and coalesce watcher events before starting a rescan. Mark a small catalog dirty on changes during a scan and rescan before publishing. Serialize the final dirty check with publication. Consider incremental reconciliation if churn delays publication or makes scans expensive. Keep one build and the latest pending replacement per source. [Validate the full batch](#when-a-row-changes-meaning) and build its [matching data](search.md#matching-a-large-catalog) on a bounded worker.
3. **Publish.** Recheck registration, read grants and latest submission. Atomically swap changed content and matching data, invalidating affected bindings before exposure. On failure retain the last permitted snapshot. Distinguish initial indexing, a successful empty batch and a failed first load. The core can ask a source to scan again; repeated requests merge into one.
4. **Withdraw.** On disable or lost read access retire the source and remove its rows and badges immediately. Regaining access needs a new registration. Loss of launch permission alone leaves authorized search available.

**Running status** lives in a separate map from `ItemKey` and version to badge. Join it when publishing a view snapshot. `PublishStatus` updates the map in memory and skips UI snapshot updates while the palette is hidden (zero idle wakeups). A change never rebuilds the catalog or matching data, restarts a search or retires a binding. Drop status for an unknown item or version.

## Sessions and snapshots

`core.open_session()` synchronously constructs a concrete Rust `Session` over ready memory with empty text and no rows. The UI can type and navigate immediately; missing data loads in the background. Closing or dropping the session cancels its reads and uncommitted work.

![The session owner rejects obsolete work and publishes the latest local snapshot.](images/search-stream.svg)

| Call | Effect |
|---|---|
| `query(ViewRequest { destination, text, filters })` | Called once per committed edit or filter change. Retire the previous request and its bindings, then start one with a fresh `RequestStamp`. `destination` names a live view entry. |
| `hold(sequence)` | Freeze automatic changes to the displayed order when the user interacts. |
| `load_more(cursor)` | Append a page under the same stamp with its own read identity. Allow one page read at a time. |
| `preview(selection)` | Start a cancellable lazy read, tied to that item and version, in a separate slot with its own read identity. Never change rows, bindings or the stamp. The UI calls it after its [dwell](ui.md#preview). |
| `recover(control)` | Run one recovery control offered by the current snapshot. |
| `activate(selection)` | [Accept one action](#dispatch) by its `SelectionHandle`. |
| `pop(destination)` | Release a view entry and cancel its reads. Its plugin decides [how long a picker stays warm](plugin-file-search.md#macos-picker). |

These calls never wait for I/O, a worker or an adapter. [Fast local work](#keeping-work-off-the-input-path) finishes inside `query`. Opening a command or folder creates a validated view entry; navigate to it immediately and load its data asynchronously. Returning to an entry repeats its last `ViewRequest` with a fresh stamp and handles, and reuses its picker if that is still warm.

Page and preview reads are independent: neither retires rows, bindings or the other read. Discard obsolete or incomplete content.

### Snapshot contents

```text
Snapshot { stamp, sequence, phase, content, recovery }
phase:    Loading | Partial(reason) | Complete | Failed(error)
content:  Rows | Answer | Message
recovery: Retry | UpdateResults | Rescan | OpenSettings | ChooseFolders   (zero or more)
```

| Phase | Meaning |
|---|---|
| `Loading` | No item yet and work continues. |
| `Partial` | Usable but incomplete. The reason is `listing` or `indexing` while work continues, `limited` at a cap, `unreadable` for skipped folders or `interrupted` after a producer fails. A stopped search with no rows can also be partial. |
| `Complete` | The request finished. Only this phase can report no matches. Guidance is a complete `Message`. |
| `Failed` | No usable content, with a [typed error](#error-kinds) |

Publish each whole immutable snapshot and its private bindings together, with exactly one of `Rows`, `Answer` or `Message`. Include badges. The UI sees display fields, action labels and opaque handles: one `SelectionHandle` per available action and one for a supported preview.

**Recovery controls stay separate from content.** `Message` remains inert. The host offers controls from the fixed set above and scopes each to its snapshot's request. Retrying a query, Update results and Rescan start a fresh stamp and deadline. Retrying a failed page or preview replaces just that read. Update results searches the current catalog or existing picker again; Rescan replaces the listing. Opening settings or the folder chooser grants nothing.

**Waking the UI.** Signal that a newer snapshot exists and let the UI read `session.snapshot()`. Signals and redraws may coalesce because only the latest value matters. Deliver action settlements through a separate queue that never drops or merges them. Notify the UI separately when a current preview is ready; moving the selection cancels that read immediately, even during the next dwell.

The UI chooses a [supported layout](ui.md#layout-resolution) for the content. Changing it never issues a query.

### Running a query

Give each attempt a fresh `RequestStamp`, cancellation token and monotonic deadline. Retire old bindings immediately, even while old rows remain on screen. Dedicated views may query with empty text.

In [Root Search](search.md#routing-a-query), empty input clears results. Route each nonempty committed edit once:

- **Catalog:** filter sources, items and searchable fields by caller scope before matching. [Match](search.md#matching-a-large-catalog) and [rank](search.md#ranking-and-fallback-actions) locally with permitted snapshots, history and a fixed clock. Report how many rows matched as well as those returned. No plugin receives text.
- **Command:** check registration, prefix approval, scope, availability and minimum length [before dispatch](search.md#scheduling-a-command). Send the routed argument and bounded data requirements to that command alone. Preserve its order or display its answer directly. A blocked or incomplete route stays exclusive.

Serialize publication with invalidation, checking the stamp, route, registration, policy, deadline and any history epoch used in scoring. Publish only rows that are still live and authorized. Discard obsolete successes and errors.

Inline matching means `term` + `Enter` has no worker race to lose. Where results arrive later, `Enter` without a displayed actionable result requires a [fresh press](ui.md#fast-typing-and-activation).

**Progressive results.** A linked command may publish several snapshots under one stamp with rising sequences. The route still runs once. For filename search:

1. Publish a first state within the [initial feedback target](plugin-file-search.md#performance): matches so far, or `Loading`. This is not a failure deadline while the listing runs.
2. Add verified late matches automatically, reordering as needed. The listing has its [own limits](plugin-file-search.md#macos-picker) and never publishes by itself.
3. On the first interaction, such as moving the highlight, scrolling, paging or opening Actions or Quick Preview, the UI calls `hold` with the displayed sequence. The automatic first highlight and its preview do not count.
4. After `hold`, automatic updates may withdraw rows, change badges and report that more matches exist. Offer Update results. An explicit `load_more` may append to the held result set without moving earlier rows.

Keep a reference to the displayed snapshot until its frame is replaced. Its sequence lets `hold` preserve that order even if a newer snapshot is waiting. A better match can push a row off the latest page while its displayed handle remains usable. Keep bindings only for live snapshots and accepted operations. Withdrawal, revocation and request retirement invalidate them immediately, including in retained frames.

| Change | Session response |
|---|---|
| Catalog replaced during matching | Finish on the snapshot already held. Before publishing, drop every candidate that is no longer live, unchanged and authorized. Never restart for this alone. |
| First catalog load finishes | Complete a `Partial(indexing)` result under the same stamp unless the user has interacted. Otherwise offer Update results. |
| Catalog replaced after publication | Withdraw revoked rows and changed or missing bindings immediately. Defer additions, replacement actions and reordering to the next edit or Update results. |
| Running status changes | Publish a whole snapshot with the new badge and unchanged bindings. |
| History cleared or disabled | Restart unfinished scoring without history and refresh displayed catalog matches. |

Keep at most one replacement pending per busy sequential provider. An expired read loses publication rights even if it still occupies a [worker](#keeping-work-off-the-input-path).

### Example: leaving a file search

`fs abc` sends `abc` only to File Search under stamp 62. Replacing it with `term` retires 62 and searches the catalog under stamp 63. Discard any late rows or errors for 62. No file can appear under the highlight or receive `Enter`.

### When a row changes meaning

Apply [SDK validation](plugins.md#view-model) to the whole contribution. Check effect types and target scope. Reject an invalid batch as a unit.

Keep a binding only while the same registration continuously offers the same item, action, shortcut assignment, input contract and exact payload, including any target version. A badge, position change, appended page or unrelated catalog update preserves it. If no payload identifies the work, compare all noncosmetic content.

Withdrawal ends the binding and cancels uncommitted use. A `SelectionHandle` is never reused across withdrawals, so an old handle stays invalid even if identical values return between redraws. No extra tracking of revived values is needed. In Root Search, clear an invalidated pin and wait for a fresh search to offer a replacement. Never transfer selection to a neighbor.

## Actions

On keydown the UI calls `session.activate(selection)` with one opaque `SelectionHandle`, taken from the last displayed frame. Never adopt a newer, unseen snapshot to satisfy a key press. If newer state has withdrawn that binding, return `stale_view`. Later, [view-wide actions](plugins.md#view-model) use the same kind of handle without an item.

The core privately binds the handle to the registration, stamp, `ItemKey`, action and exact payload:

| Binding | Fixed payload |
|---|---|
| `Copy(text)` | The displayed text |
| `Open(target)` | A resolved, scoped resource |
| Internal `LaunchApp(app_id, version)` | One installation |
| Custom `run` | Plugin work, such as applying a reviewed plan. Use it for nothing else. |

Keep [file plans](plugin-file-manager.md#review-and-apply-changes) and [GIF media](plugin-gif-picker.md#media-and-session-contract) local and revalidate their versions at use. Resolve primary and secondary slots before filtering by permission, and leave a denied shortcut empty. Bind Paste to the [desktop target captured on open](architecture.md#opening-the-palette). Revisit pending `Enter` only if [measurements](performance.md#benchmark-protocol) show repeated presses remain a problem.

### Dispatch

1. **Accept.** Suppress key repeats. Allow one unsettled action per session and reject another with `busy` before queueing; cancellation stays available while busy. Require the current stamp and live binding, including continued presence in the source for published rows. Reject stale selections with `stale_view`.
2. **Authorize.** Check declaration, caller scope, [support, grants and availability](#operation-availability) before offering an action and again on use. Check `os:apps:read` for discovery and publication, `os:apps:launch` for launch, and [target-specific grants](#permissions) for file operations and Reveal. Queries are read-only.
3. **Reserve.** Serialize acceptance and authorization with invalidation. In that same step reserve the session slot and record the `OperationId`, binding and optional [history ticket](#learn-save-and-clear).
4. **Confirm if required.** Resolve [confirmation](#confirmation) for the exact operation before dispatch.
5. **Dispatch.** Send declared effects directly to the typed [adapter](#desktop-adapters). Only custom actions call `run`.
6. **Settle.** Release the slot and deliver one settlement per accepted `OperationId` with its originating stamp. Report host errors directly. The UI then applies any [view effect](#action-effects-and-navigation).

Confirmation and adapter work have separate deadlines. An external caller's earlier request deadline caps both.

| Window | Limit | On expiry |
|---|---|---|
| [Confirmation](#confirmation) | 60 s from the request, including time behind another prompt | `timeout`. Nothing ran. |
| [Adapter](#desktop-adapters) | 2 s from dispatch, including queueing and the target check. It starts after approval. | `timeout` before commit, `outcome_unknown` after |

### Commit at most once

An accepted action remains cancellable until commit:

```mermaid
stateDiagram-v2
    [*] --> Open: selection accepted
    Open --> Closed: invalidation, refusal or deadline
    Open --> Committed: consume CommitPermit
    Closed --> [*]: no mutation
    Committed --> [*]: success, failure or outcome_unknown
```

1. **Check the target without a lock.** On the adapter's worker, after any confirmation and queueing, resolve the target and compare it with the bound version. Keep a verified handle where the platform supports one.
2. **Commit in memory.** The adapter redeems the permit on the thread that makes the OS call, as its last step before that call, so time spent queueing for the main thread stays cancellable. In one short serialized step, recheck the live request and binding, target check, declaration, grants, confirmation, originating desktop, availability and deadline. Consume a single-use `CommitPermit`. Perform no I/O, `await` or OS call here.
3. **Act immediately.** Release the lock, then call the OS with the checked handle or target. Only the permit holder may mutate. For an independently mutating native handler, commit at dispatch to the child.

Whichever reaches the serialized step first wins:

- **Invalidation wins:** an edit, navigation, dismissal, request or binding replacement, disable, revocation, cancellation or caller disconnect closes affected open operations before the change is visible. It never waits for a target check. A queued adapter cannot start them.
- **Commit wins:** later invalidation cannot undo the operation. Track its outcome.

How much machinery surrounds that step depends on the effect:

| Path | Effects | What runs |
|---|---|---|
| Lean | Simple and non-destructive: `Copy`, `LaunchApp`, `Open` | Verify the live `SelectionHandle`, check the target off-lock, then make the brief zero-I/O `Open -> Committed` transition immediately before calling the OS. |
| Full | Genuinely destructive or multi-step: File Manager batches, Trash, Rename, Force Quit, Power | Add a two-phase reviewed plan, a confirmation prompt and a `CommitPermit` per entry. |

**What this cannot prevent.** Another process can replace a target after the check. Use parent-relative operations on verified handles for file changes where possible, and withhold an operation if its safety depends on a guarantee the OS lacks. Launch, Open, Reveal and Trash may accept only a path or URL. Keep that gap short, compare the reported result with the binding where available and never claim the gap is closed.

Never replay a mutation. Reauthorize subsequent work separately.

| State at the adapter deadline | Report |
|---|---|
| `Open`: successfully closed by the timer | `timeout`. It did not run and can no longer start. |
| Already `Closed` | Preserve the original reason. |
| `Committed`, no reply | `outcome_unknown`. Ignore a later reply, including for history. |

### Outcomes after dismissal

Known submission ends the launch deadline. Track completion after dismissal: `Opened` may train ranking, `Failed` becomes a menu-bar notice and `Unobservable` does neither. Focus is independent.

If any committed operation fails or ends in `outcome_unknown` after its view closes, show that in the menu bar. Name the action, plus the app for a launch. Omit paths, filenames and copied text. Keep notices in memory until viewed or quit. They never reopen the palette, affect a later session or offer replay.

### Example: launch during a refresh

`term` shows Terminal version `A`. Its running dot appears. `Enter` still selects `A`. A scan then replaces it with version `B`. Withdraw the binding immediately; `B` cannot be selected until a fresh search.

- **Before commit:** report `stale_view`, including if the target check finds a changed bundle ahead of the watcher. No OS call.
- **After commit:** track the one launch of `A`. Submission can dismiss the current palette. `Opened` five seconds later can train once without touching a newer palette.

### Example: type while copying

The answer to `= 32% of 540` binds `Copy("172.8")`. Press `Enter`, then type `0`.

- **The edit wins:** the clipboard is untouched and the action reports `cancelled`.
- **Copy wins:** the clipboard receives exactly `172.8`. Another `Enter` before acknowledgement returns `busy`. The newer request keeps the palette open.

## Desktop adapters

The core and the built-in modules call injected [`dwight-os` adapters](plugins.md#typed-host-operations) inside the resident process. External callers cannot register or call adapters. Add Paste and window operations with their consumers.

- **Desktop:** check the originating desktop and target again at dispatch. Without an eligible desktop return `ui_unavailable`; never redirect to another login.
- **Threads:** run blocking work, including target checks, off the input thread. Schedule only short main-thread OS calls there. Never hold a session lock during a filesystem check, an OS call or while awaiting an adapter.
- **Deadline:** apply the 2 s [adapter window](#dispatch), or an external caller's earlier deadline. Never start expired work and cancel expired reads. Return `timeout` for reads or definite nonexecution and `outcome_unknown` for uncertain mutations.
- **Acknowledgement:** for [app launch](plugin-app-launcher.md#launch-handoff) the deadline covers submission only. Never wait for startup or focus to acknowledge dispatch. Copy still needs a successful clipboard write.

File listings and content searches are reads with [their own limits](plugin-file-search.md#macos-picker), not adapter mutations. Cancellation terminates and reaps their helper processes.

## Action validation and errors

### Confirmation

Resolve the exact operation, target and arguments from the [declaration](plugins.md#command-registration) and the binding or validated request. Deny unresolved or uncovered operations. Bind approval to the requester and request contents, revalidate it before dispatch and consume it once. Never prompt mid-handler.

- **Desktop and MCP:** the app displays its own prompt and holds the request open. Neither agent nor adapter receives a confirmation ID. Allow four outstanding app prompts, including the one visible. Return `busy` for a fifth.
- **Accidental approval:** focus Cancel, give Confirm no default accelerator and ignore keyboard approval for the first ~400 ms of each app prompt.
- **CLI:** no current method needs confirmation. Refuse any CLI request that does with `confirmation_required`, even on an interactive terminal, and never open an app prompt for it. Design terminal approval with the first method that needs it.
- **Expiry:** allow 60 s from the request, or an external caller's earlier deadline. Approval starts the separate adapter deadline and cannot extend an external one.
- **Result without approval:** `confirmation_required` when no eligible confirmation surface exists, `cancelled` on decline or withdrawal, `timeout` on expiry.
- **Invalidation:** close the prompt and invalidate approval on cancellation, requester loss, binding replacement, revocation or expiry. Ignore late approvals.

### Error kinds

Local failures are typed and carry a display-safe message. The control API [encodes the same kinds on the wire](protocol.md#errors-on-the-wire).

| Kind | Returned when |
|---|---|
| `unsupported_feature` | A request needs behavior, an action or an operation this build does not support. Reject it before applying anything. |
| `unsupported_layout` | An explicit layout is unsupported, or [no layout fits](ui.md#layout-resolution) both the view and the command. |
| `unsupported_platform` | The OS or desktop has no implementation, or [peer verification](protocol.md#local-peer-identity) the operation needs is unavailable. |
| `incompatible_version` | A control client and the resident use different [protocol versions](protocol.md#connection-and-initialization). |
| `permission_denied` | Caller scope, policy, a grant or OS consent denies the operation. |
| `ui_unavailable` | A desktop operation has no eligible desktop. |
| `service_unavailable` | The operation needs the resident app and it is unreachable. |
| `not_ready` | The first app load [has not finished](protocol.md#catalog-readiness). Safe to retry. |
| `confirmation_required` | Approval is needed and no eligible surface can ask for it. This includes every such CLI request. |
| `busy` | The session has an unsettled action, four prompts are outstanding, a [control request cap](protocol.md#connection-and-initialization) is reached or [`ui.open`](protocol.md#opening-a-destination) would replace a palette in use. |
| `cancelled` | An edit, navigation, dismissal, decline or explicit cancellation won before commit. |
| `stale_view` | The selection is no longer live, or its target changed. |
| `timeout` | A read expired, or a deadline passed before commit. No mutation ran. |
| `plugin_unavailable` | The plugin is [at its capacity limit](#keeping-work-off-the-input-path), its search tool is missing or its first catalog load failed. |
| `outcome_unknown` | A committed mutation has no conclusive reply. |
| `rates_unavailable` | A conversion needs [cached rates](plugin-calculator.md) that are missing. |
| `invalid_expression`, `division_by_zero`, `numeric_limit` | The [arithmetic evaluator](plugin-calculator.md#arithmetic) rejects the input. |
| `app_not_found`, `ambiguous_app` | A [direct launch](plugin-app-launcher.md#terminal-and-mcp) matches no permitted app in a ready catalog, or more than one. |
| `launch_failed` | A launch fails before submission or in its completion. |

## Action effects and navigation

**Navigation.** Navigate immediately to validated local state. Preserve stacked queries, cancel obsolete work and load destination data asynchronously. Each edit belongs to the active destination. Returning to a view repeats its query with fresh identities. A [layout switch](ui.md#layout-resolution) preserves text and selection and requests no rows. Browsing a folder in Miller columns is a directory destination reached by explicit navigation, not another layout for name matches.

**Effects.** Apply a toast, navigation or dismissal only once and only to the still-current origin. In Root Search, Calculator Copy closes on clipboard acknowledgement and app launch closes on [OS submission](plugin-app-launcher.md#launch-handoff), in both cases only if the UI still shows that request. A later edit suppresses dismissal without undoing completed work. Late replies cannot close a newer view.

**Failures.** A failure before submission keeps the current palette open. Later failures and unknown outcomes appear in the [menu bar](#outcomes-after-dismissal) once the view has closed.

## Permissions

Check declaration, caller scope, grants, consent and limits before discovery, matching, dispatch and delivery, including caches. The desktop grants App Launcher the permissions it declares by default. On a configuration reload retire affected work, results and bindings immediately. Denying a mutation leaves permitted reads available.

| Capability | Permits |
|---|---|
| `fs:index` | Scoped name discovery, including enumeration by `fd` and local ignore rules |
| `fs:read` | Searching or previewing file contents |
| `fs:write` | Renaming |
| `fs:trash` | Moving to the trash |
| `os:open` | Opening or revealing a resource, with grants for the resolved target |
| `os:apps:read`, `os:apps:launch` | Discovering and publishing apps; launching one |
| `clipboard:write` | Copying |
| `clipboard:read` and `os:paste` | Needed as well as `clipboard:write` for [temporary clipboard-based paste](ui.md#focus-recovery-and-accessibility) |

Each plugin doc lists any narrower capabilities it needs. Platform operations also require [OS support and consent](#operation-availability).

**Callers.** The current objective has one caller, the desktop. Add `cli` and `mcp` scopes with those clients. Fixed control methods resolve their own targets and return data, never palette effects. [MCP policy](mcp.md#authorization-and-confirmation) adds further restrictions, and protected data needs [peer](protocol.md#local-peer-identity) and [headless consent](configuration.md#headless-consent) checks.

### Operation availability

The core tracks **support**, **authorization** and **current availability** separately. For example, a desktop may support clipboard writes while lacking a way to paste into a verified target. Both actions still require their own grants.

| Condition | User-facing behavior | Direct request |
|---|---|---|
| No implementation for the current OS or desktop | Omit the unavailable action and expose any supported alternative, such as Copy | `unsupported_platform` |
| Policy or OS consent denies the operation | Explain the restriction in settings; offer consent only when permitted | `permission_denied` |
| No eligible desktop for a desktop operation | Keep non-desktop operations available; never redirect to another login | `ui_unavailable` |
| Resident required but unreachable | Explain how to start Dwight locally | `service_unavailable` |

Expose available operation names through `Context` alongside [effective grants](plugins.md#commands-views-and-host-operations). Filter at the same points as [permissions](#permissions). On permission or availability changes withdraw invalid bindings and cancel affected uncommitted actions.

## Keeping work off the input path

**Run fast local work inline. Put everything else on bounded workers.**

- **Inline:** local catalog matching below the [inline threshold](search.md#matching-a-large-catalog) and, when Calculator is implemented, the shared, pure [bounded arithmetic evaluator](plugin-calculator.md#arithmetic). Both run synchronously inside `query` by default. Move them to a bounded worker only above the threshold or if real-Mac [scheduling benchmarks](performance.md#scheduling-decisions) under stress breach latency or frame targets. Never truncate input or skip candidates to stay inline.
- **Bounded workers:** arbitrary handlers, slow queries, I/O, decoding and blocking [adapter work](#desktop-adapters). Bound [command queries](search.md#scheduling-a-command), file listings, external requests, previews and [index rebuilds](search.md#rebuilding-an-index).

Reserve capacity for input, cancellation and actions. External work never uses that reserve. An edit never waits for a [target check](#commit-at-most-once), even one already in progress. Discard stale replies. Count stuck handlers against capacity and mark a plugin at its limit `plugin_unavailable`. While hidden, stop frames and wake for events or deadlines.

## Ranking history

Store [frecency](search.md#learning-from-selections) as one decaying number per entry, with no list of past launches. [Ranking](search.md#ranking-and-fallback-actions) defines how that number decays, grows and affects order. The core keeps the live copy in memory and saves it to SQLite.

Keep `CommandId` distinct from `ItemKey` even in history. Only eligible apps and non-sensitive static commands can train ranking. Query affinity is out of scope. Before adding it, define its formula, cap and decay and include it in Clear.

### Schema

```sql
-- history.sqlite3
CREATE TABLE ranking_item (
  entry_kind    TEXT    NOT NULL CHECK (entry_kind IN ('command', 'item')),
  command_id    TEXT    NOT NULL,
  item_id       TEXT    NOT NULL,
  weight        REAL    NOT NULL CHECK (weight > 0.0),
  updated_at_ms INTEGER NOT NULL,            -- Unix time
  CHECK ((entry_kind = 'command' AND item_id = '') OR (entry_kind = 'item' AND item_id != '')),
  PRIMARY KEY (entry_kind, command_id, item_id)
) STRICT, WITHOUT ROWID;
```

`entry_kind` keeps static `CommandId` entries structurally distinct from published `ItemKey` entries in SQLite. Store no app name, path, query or launch log. Bundle SQLite so `STRICT` is always available. Use WAL with `synchronous = NORMAL` and `secure_delete = ON`, accessed exclusively through a **single dedicated SQLite connection/worker** (no lingering open readers) so `PRAGMA wal_checkpoint(TRUNCATE)` succeeds without `busy = 1` contention. Create the file with user-only permissions.

### Learn, save and clear

1. **Capture a ticket** with the entry key (`ItemKey` or eligible `CommandId`) and current `HistoryEpoch` when a launch is accepted. Only explicit desktop selections while history is enabled can create one. The [CLI](search.md#learning-from-selections) may read history but never trains it; [MCP](mcp.md#default-access) does neither.
2. **On `Opened`,** consume the ticket once. [`Opened`](plugin-app-launcher.md#launch-handoff) covers a new launch and a verified existing instance. Discard the ticket if history is off or the epoch has changed. Otherwise update memory and publish a new history snapshot for the next search.
3. **Save asynchronously.** Keep one pending batch: a `clear` flag plus the latest complete row per key. Write it in one transaction on the dedicated SQLite worker, deletion first. On failure merge it under any newer batch; a newer `clear` discards the older rows. A crash may lose the last few updates.
4. **Clear** by advancing the epoch immediately, which makes every older ticket, pending load and snapshot invalid. Rerank active searches without history. Replace pending rows with `clear`. Serialize deletion behind any in-flight write on the dedicated SQLite worker. Report success only after the deletion commits and `PRAGMA wal_checkpoint(TRUNCATE)` returns a zero busy flag. On failure keep ranking unpersonalized, keep the flag pending and offer Retry.

On startup, load off the input path and rank without history until ready. Serialize learning with the load so a late load cannot overwrite a new success. Drop rows whose decayed weight is below 0.05 (*proposed*; one launch lasts about 60 days). If the file is corrupt or the schema is unrecognized, leave it untouched, run without history and report it. Allow Clear to recreate it.

Disabling history advances the epoch, cancels pending learning and removes history from active searches. With `history_enabled = false`, skip loads and updates. Existing data remains until explicitly cleared. Clear still works while disabled.

## Consumer requirements

Add these with their first consumer. Do not reserve fields or variants for unused features.

| Consumer | Boundary with the core |
|---|---|
| Native hosting | [Native plugins](plugins.md#host-requirements) follow the same validation after trust approval. Require local approval for each third-party command and prefix before routing private text. |
| Files | [File Search](plugin-file-search.md#system-search-providers) owns tool integration, matching and temporary picker state. The core receives bounded pages in provider order and an optional scoped cursor. Bind each preview attempt to the selection and entry version. Retire affected reads, bindings, previews and cursors on invalidation, and have the plugin discard affected pickers. [File Manager](plugin-file-manager.md#review-and-apply-changes) binds a reviewed plan and uses one permit per entry. |
| External clients | Restrict default [MCP](mcp.md#default-access) app matching and output to names and IDs. Each control method validates its own arguments and target. |
| Desktop utilities | Restrict `PublishCatalog` for Snippets and Quicklinks to desktop-only, opted-in IDs, titles and keywords. Enforce this in the host and withdraw on opt-out. Keep bodies, templates and [GIF media handles](plugin-gif-picker.md#media-and-session-contract) private. |

Add patches, preview chunks or ordered text deltas only when measured copy costs, media size or streaming require them.

## Glossary

### Results and identity

**Command registry**:
The core's record of [command registrations](plugins.md#command-registration), including ownership, discovery terms, prefixes, actions and required permissions.

**Item**:
Something a command offers, such as a particular Terminal installation or the answer to a calculation.

**Result**:
An item returned for a query. A **row** describes an item the UI can present in a list or grid. An **answer** is a direct result, such as `172.8` for `32% of 540`.

**Item key**:
The owning plugin, command and item ID together. Two commands can each have an item called `terminal` without sharing an identity.
_Avoid_: Row number, display name

**Target version**:
The state of the underlying resource when observed. An app update can change the installation version while keeping the same item key.

### Sessions

**Session**:
One opening of the palette through dismissal. A desktop login can span many palette sessions.

**Request stamp**:
The identity of one query attempt. Progressive snapshots and appended pages share it. A replacement gets a fresh stamp even when the text is unchanged.

**Snapshot**:
A consistent picture at one point in time. A **source snapshot** covers one published collection. A **view snapshot** carries a phase, rows, an answer or an inert message, and any separate recovery controls.

### Acting on a result

**Action**:
A choice on an item or view, such as Copy Result or Clear All. The **primary action** is the choice assigned to Enter.

**Action selection**:
The user's choice of an action on a particular item or view as displayed. The UI sends only its opaque `SelectionHandle`.

**Action binding**:
The core's private, immutable record of an offered action and its exact target, version or value. Copy uses the displayed conversion even if rates change.

**Stale selection**:
A choice that is no longer current. Withdrawing an action ends its binding even if an identical row returns.

**Dispatch**:
The handoff of an authorized request to a plugin or service.

**Commit**:
The [point](#commit-at-most-once) beyond which cancellation can no longer guarantee that a change was prevented.

**Submission**:
Handoff to the operating system. A submitted app launch can still fail.

**Completion**:
The eventual result of the work, when observable. Opening an app and gaining focus are separate observations.

**Unknown outcome**:
Uncertainty about whether a change took effect, for example after losing a reply.

**View effect**:
A change to the originating palette view, such as a notice or dismissal.

### Access and consent

**Capability**:
A kind of access an operation needs, such as reading file contents or writing to the clipboard. A **grant** is actual permission to use that capability within a given scope.

**Confirmation**:
One-time approval of a specific proposed action, its target and arguments. Confirming a request cannot supply a missing grant.

**OS consent**:
Permission the operating system gives Dwight to use a protected resource, such as a native calendar.

### History

**Clear Ranking History**:
Erasure of learned preferences and pending updates. Disabling history pauses learning and personalization while keeping saved preferences. [Calculator](plugin-calculator.md#glossary) and [Clipboard History](plugin-clipboard-history.md#glossary) have separate records.

Also used here:

- [Resident app and host](architecture.md#glossary)
- [Plugin, linked plugin, command and trigger approval](plugins.md#glossary)
- [Root Search, query, local search catalog, ranking and frecency](search.md#glossary)
- [View, layout, highlight, pin and preview](ui.md#glossary)
- [Caller scope](protocol.md#glossary) and [headless consent](configuration.md#glossary)

## Performance

Proposed target, unmeasured. Follow the [shared benchmark protocol](performance.md#benchmark-protocol).

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Activate a current selection | Core receives `activate` → authorized adapter dispatch, including target and grant checks, excluding confirmation and OS work | < 5 ms |

Measure it with recording adapters, fixed grants and a warm desktop app. [App Launcher](plugin-app-launcher.md#performance), [System Commands](plugin-system-commands.md#performance) and [Window Management](plugin-window-management.md#performance) supply the workloads. For a confirmed action, start timing at approval.

Report these separately:

- Lock hold time for the commit step, apart from target-check I/O
- Adapter queue delay
- Adapter acknowledgement, OS submission, completion and observed focus
- Time spent in a confirmation prompt

Count timeouts, stale results and duplicate actions as failures. Run the slow-launch, busy-adapter and slow-verification cases [under load](performance.md#responsiveness-under-load).

Targets that depend on the core but live elsewhere: [local ranking](search.md#performance), [opening, presentation and dismissal](ui.md#performance), [control round trips](protocol.md#performance) and [filename pages](plugin-file-search.md#performance).

## Testing

Use fake adapters, paused Tokio time and an injected wall clock. No test needs a display.

| # | Invariant | Test |
|---|---|---|
| 1 | Only the current request can publish or activate | Finish attempts 1–5 in every order. Only 5 appears. Select a row from 4: `stale_view`, zero adapter calls. |
| 2 | Withdrawal or a changed payload ends a binding | Replace an app at the same path, remove it, then restore it between redraws. Separately change a Copy target. Old handles are rejected and never reused. No launch or transferred pin. A fresh search can offer the app again. |
| 3 | Refresh preserves completed catalog order | Toggle the running dot and publish a higher-scoring app. Only the dot changes. Keep order, highlight and binding until the next search. |
| 4 | An operation commits at most once | Race commit against edit, dismissal, withdrawal, binding replacement, revocation and deadline. Exactly one OS call if commit wins, zero otherwise. The target check runs off-lock, the commit step does no I/O and the lock is released before the adapter call. Never replay. |
| 5 | Timeouts are honest | Expire while queued: `timeout`, then release the adapter and see zero calls. Expire after commit: `outcome_unknown`, no replay. Approve a prompt at 59 s: the adapter still gets its own deadline. |
| 6 | Late work stays in its session | Close after submission, reopen, then deliver success or failure. The new session receives nothing. A failed or unknown file change reaches the menu bar without its path. |
| 7 | Catalog publication is all or nothing | Install, move and delete during a scan. Fail a rescan, then retry. Readers see the old or the complete new snapshot. |
| 8 | File access stays scoped | Search `fs readme`, revoke the root and deliver a delayed page and preview. No revoked names, counts, actions or contents appear. |
| 9 | Learning happens once, after confirmed success | Deliver `Opened` once, after a clear and after `outcome_unknown`. Only the first changes a weight. Select an app that is already running: a verified success trains, observed focus alone does not. Launch from the CLI and MCP: neither trains. |
| 10 | Clear survives failure and restart | Clear with a launch and a write in flight, fail the first deletion, retry and reopen the file. `wal_checkpoint(TRUNCATE)` completes without reader contention and no rows return. Repeat by disabling history instead: outstanding learning is discarded and unpersonalized order returns. |
| 11 | Ranking is reproducible | Repeat with the same catalog, history and time. Order matches, including ties. A heavily used app never outranks an explicit alias, before or after history is cleared or disabled. |
| 12 | The core stays portable | On Linux CI, `cargo tree -p dwight-core` contains no Rune or `dwight-os`. Run core tests without a display server. |
| 13 | Item keys include the owner | Publish identical item IDs from two commands. Match both without calling either plugin. Activate only the selected binding, then disable its owner. The other result survives. |
| 14 | A repeated search gets a fresh stamp | Retry, Update results and return to a view with unchanged text, then dismiss and reopen. Deliver the earlier success and timeout. Neither changes the current result. Input is never replayed. |
| 15 | Prefix ownership survives disable or denial | Disable File Search and try assigning `fs ` to another command. Reject the conflict. Submit `fs abc`: no handler or catalog search runs. Repeat with access denied. |
| 16 | Guidance cannot activate an earlier or future result | Edit `fs ab` to `fs a` and press Enter. The message has no binding. Type `b`; the new result requires a fresh press. Repeat with `2+3`, `2+` and `2+4` when Calculator ships. |
| 17 | Only snapshots and redraws coalesce | Delay rendering across badge updates and two successive settlements. Observe each settlement once, even when intermediate snapshots are skipped. A stale one cannot dismiss the palette. |
| 18 | Late matches appear until the user interacts | Emit the only hit 500 ms after `fs readme`. It appears without an edit, under the same stamp. Move the highlight, then emit a better hit. Order stays fixed and Update results is offered. |
| 19 | Pages and previews stay independent | Hold a row while page two and a slow preview arrive in either order, then fail page three and retry it. The row, its binding and the current pages survive. Select B while preview A loads, then deliver A late: A cannot overwrite B. Run the same script on both hosts. |
| 20 | Target checks never block typing | Stall a target check for 500 ms, then edit. `query` returns immediately, the action reports `cancelled` once and no OS call runs. |
| 21 | `Enter` uses what was displayed | Publish a reordered snapshot without drawing it, then press `Enter`. The displayed item is selected. Withdraw it instead: `stale_view`. |
| 22 | Catalog churn does not restart a search | Replace the catalog and toggle running status during matching. Scoring runs once. Removed or replaced apps never appear. |
| 23 | One action runs at a time | Activate Terminal twice before submission, then lose focus on launch. Key repeats are suppressed and concurrent activation returns `busy`. Submission dismisses the palette and `OperationId` tracks settlement afterward. |
| 24 | Outstanding confirmations are bounded | Request five confirmations on one adapter from independent callers. One is visible, three wait and the fifth returns `busy`. Expire at 60 s or an earlier parent deadline: `timeout` and nothing executes. |
| 25 | A late approval does nothing | Cancel a requester or revoke a grant, then deliver approval. Zero handler invocations and zero OS changes. A fresh request needs its own approval. |
