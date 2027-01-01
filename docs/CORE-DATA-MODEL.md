# Core data model

[Dwight docs](README.md) · Planned · [Phase 1a](ROADMAP.md#phase-1a-daily-driver-mvp)

Type `term`, press `Enter` and Terminal opens. Between those two events the catalog may refresh, another copy of Terminal may appear or you may type another letter. This guide defines the `dwight-core` types that make sure the app you saw is the only one that can open.

[Boundaries](#data-boundaries) · [Identities](#identities) · [Ownership](#ownership-and-lifetimes) · [Catalog](#app-catalog) · [Sessions](#sessions-and-snapshots) · [Actions](#actions) · [History](#ranking-history) · [Invariants](#invariants-to-test) · [Later](#what-comes-later)

The linked guides define product behavior. This one defines representation. Rust blocks show fields and contracts; derives, constructors and module paths are up to the implementer. Values marked *proposed* are starting points to tune.

## Data boundaries

Each boundary has its own types. Convert once at the edge. Never use a wire or database type as domain state.

| Data | Lives in | Meets the core | Status |
|---|---|---|---|
| Plugin v1 | `dwight-protocol`, `dwight-sdk`, builders in `dwight_sdk::ui` | Never. Only the [Hello fixture](plugins/HELLO.md) uses it. Provide no conversion from the flat v1 `View`. | Today |
| Plugin v2 | `dwight_protocol::v2` (data), `dwight_sdk::v2` (trait, `Context`), `dwight_sdk::v2::ui` (builders) | Normalize catalog items and live views to rows and bindings. `execute` receives the binding's original strings. | 1a: linked App Launcher and Calculator, no codec |
| Domain | `dwight-core` | The types below. Process-local IDs do not implement `Serialize`. | 1a |
| Desktop adapters | Traits in `dwight-core`, implemented by `dwight-os` and `dwight-ui` | Plain requests and results. No Rune types, window handles or OS objects. | 1a: apps and clipboard |
| Persisted | `history.sqlite3` in [local data](CONFIGURATION.md#settings-and-local-data) | The history owner loads and writes [ranking rows](#ranking-history). `config.toml` arrives as validated settings. | 1a |
| Control v1 | [Control API](PROTOCOL.md#connection-and-initialization) types | A scoped request enters the policy dispatcher. It never contains a session, binding or selection. | 1b |

**Dependencies:** `dwight-core` depends on `dwight-sdk` and `dwight-protocol`, never on Rune, `dwight-os` or a specific plugin. `dwight-ui` constructs the core with its adapters and linked built-ins. `dwight calc` links Calculator directly and never constructs a core.

## Identities

Stable IDs name something across restarts. Process-local IDs name one occurrence and are never persisted, logged as references or accepted from outside the process.

| Type | Example | Meaning |
|---|---|---|
| `CommandId` | `@builtin/app-launcher:open` | Parsed [canonical ID](CLI.md#command-and-action-ids) |
| `ItemKey` | (`@builtin/app-launcher:open`, `mac-7f3a…`) | Command plus item ID. Survives reordering and restarts. |
| `ActionName` | `launch` | Resolved within the item's command, giving `@builtin/app-launcher:open:launch` |
| `SourceId` | 3 | One registration of a catalog producer, invalidated on disable |
| `SessionId`, `ViewId` | 9, 31 | One opening; one activation of a view |
| `Revision` | 4 | One committed edit in that view |
| `JobId` | 62 | One provider attempt, including a replacement within the same revision |
| `ItemGeneration` | 12 | One executable meaning of a row |
| `CatalogGeneration` | 8 | One accepted snapshot of a registered source |
| `OperationId` | 57 | One activation attempt, including completion after the session closes |
| `HistoryEpoch` | 2 | Period between clears or changes to history settings |

Use distinct Rust newtypes over increasing `u64` counters. Never reuse a session, view, job or operation ID within a process. Scope revisions to a view and item generations to a session. A new view starts at revision zero.

`ItemKey` includes the command, so two plugins can both publish `terminal`. The plugin defines the [domain identity and version](plugins/APP-LAUNCHER.md#macos-catalog). The core compares opaque IDs and versions for equality.

## Ownership and lifetimes

| Owner | State it alone changes | Lifetime |
|---|---|---|
| Core registry and catalog | Enabled commands, source registrations, accepted `CatalogSnapshot`s and matching data | Resident app |
| App Launcher plugin | Installation discovery, running status and reconciliation queue | While enabled and authorized |
| Session owner, one task per session | Active view and revision, provider slots, bindings, published snapshot, action slot | `open_session` until close or drop |
| Operation tracker | Running actions and late launch completions | Until settled, observed or quit |
| History owner | Frecency map, epoch, pending writes | Resident app |
| `dwight-ui` | Draft, IME, caret, highlight, focus | [Defined by the palette](PALETTE.md) |

Owners publish immutable `Arc` snapshots. Readers clone the `Arc` and keep a consistent view for as long as they need it; the old generation is freed with its last reader. No lock is held across an `await`, plugin call, scan or SQLite write.

```rust
trait CoreApi {
    async fn open_session(&self) -> Result<Session, CoreError>;
    fn notices(&self) -> NoticeStream;              // late launch failures for the menu bar
    async fn clear_history(&self) -> Result<(), CoreError>;
}

trait SessionApi {                                 // dropping the handle closes the session
    fn query(&mut self, text: Arc<str>) -> ViewStamp;            // never waits
    fn snapshot(&self) -> Arc<ViewSnapshot>;                     // latest complete state
    fn execute(&mut self, selection: ActionSelection) -> Result<OperationId, CoreError>;
    async fn next(&mut self) -> SessionUpdate;     // Snapshot or ActionSettled
}
```

`query` synchronously invalidates the previous revision and its uncommitted action, so the UI can disable old rows before the owner processes the edit. Pending queries share one slot holding the latest text. The owner applies that slot before handling an action. Snapshots may be coalesced; every accepted `OperationId` gets one `ActionSettled` while the session lives. Reject a second action with `busy` before queueing.

`CoreError` carries a [canonical error kind](PROTOCOL.md#action-validation-and-errors) and a display-safe message. Define the kinds in `dwight_protocol::v2` so plugins and the core share them.

## App catalog

App Launcher is the first producer of **published items**. The core also indexes static command metadata from Phase 2. Live `query` results belong to a revision and never populate either index. The registry maps `CommandId` to the validated declaration and its handler; catalog rows cannot select another handler.

```rust
struct CatalogItem {
    id: ItemId,
    title: Arc<str>,
    subtitle: Option<Arc<str>>,
    keywords: Vec<Arc<str>>,
    icon: Option<IconRef>,
    actions: Vec<(ActionName, BindingData)>,
}
struct CatalogSnapshot {
    source: SourceId,
    command: CommandId,
    generation: CatalogGeneration,
    items: Arc<[CatalogItem]>,
}
```

1. **Register.** Give the linked producer a private `PublishCatalog` handle scoped to one `SourceId` and command. The host chooses the caller visibility, required grants, item and byte limits. In 1a allow only App Launcher's `open` command. The extension stays outside v2 stdio.
2. **Prepare.** The [plugin reconciles the source](plugins/APP-LAUNCHER.md#catalog-publication) and submits a complete replacement with an increasing sequence. Permit one build and one pending replacement per source. Reject duplicate item IDs, undeclared actions, invalid bindings or a batch over budget as a unit. Build matching data on a bounded worker.
3. **Publish.** Recheck registration, grants and latest sequence. Atomically replace only this source, incrementing its generation if content changed. Invalidate affected bindings before exposing the new rows. Keep the last permitted snapshot on failure. Distinguish initial indexing, a successful empty batch and a failed first load.
4. **Read.** Match only visible sources and fields. For example, the default MCP app listing can see names and IDs only. Keep cosmetic badges such as a running dot in a separate map keyed by source, generation and item. Badge updates never reindex or change bindings.
5. **Withdraw.** On disable or lost read access retire the registration, cancel its jobs, remove its rows and badges and invalidate its open permits. Reject all later publications from that handle. A new registration gets a new `SourceId` even if it reuses a command ID.

## Sessions and snapshots

```rust
struct ViewStamp { session: SessionId, view: ViewId, revision: Revision }

struct ViewSnapshot {
    stamp: ViewStamp,
    hero: Option<Hero>,         // a Row plus the displayed value
    sections: Vec<Section>,     // ordered rows
    status: ViewStatus,         // catalog state, local_complete, provider issues
}
struct Row {
    key: ItemKey,
    generation: ItemGeneration,
    title: Arc<str>, subtitle: Option<Arc<str>>, icon: Option<IconRef>,
    badge: Option<Badge>,
    actions: Vec<ActionLabel>,  // name and title only
}
```

Only the adapter needs an installation locator. The session holds executable bindings. The UI displays the calculator value but cannot supply a replacement when requesting Copy. `IconRef` identifies an image for the desktop to load.

A Phase 1a session has one Root Search view in `compact`. Opening publishes revision 0 with an empty query and no rows. Results are apps and the calculator answer. List static commands once there is a view for them to open.

### Running a query

The owner captures the inputs for each revision once: text, catalog snapshot, history snapshot and wall-clock time. Each provider has a slot holding the `JobId` it expects. **Accept a result only if the slot still expects that job.** Replace the affected jobs on catalog or history invalidation, even when the query text stays the same.

| Event | Session owner does |
|---|---|
| New committed text | Advance the revision. Cancel the previous revision's jobs and uncommitted action. Drop all bindings. [Route](SEARCH.md#root-search) the text and start eligible jobs. Publish when the first result arrives. |
| Empty text | As above, without jobs. Publish no rows with `local_complete = true`. |
| Expected result | Consume the slot, normalize, merge in [ranking order](SEARCH.md#ranking-and-fallback-actions), update bindings and publish once. |
| Provider fails or misses its deadline | Empty its slot, record the issue and publish even if no rows matched. Show expression errors only for an explicit `= ` query. |
| New catalog | Invalidate changed or removed items and their open gates before exposing the new generation. Replace the affected matching job using the same revision, history and time. Keep unchanged rows available. |
| Badge changes | Update indicators. Keep generations and bindings. |
| History cleared or disabled | Replace the captured history with an empty snapshot. Discard old scoring jobs and rerank with the same text and clock. |
| Close or drop | Cancel jobs and uncommitted work, then discard the view. |

`local_complete` becomes true when all eligible local slots have finished or expired. Use it in 1a to tell “still searching” from “no matches”; [pending Enter](PALETTE.md#fast-typing-and-activation) uses it from 1b.

Cancellation tokens form a tree: session, view, revision, job. Cancelling saves work. Correctness comes from the slot check, so a provider that ignores its token cannot publish a stale row.

### When a row changes meaning

On each publication, compare a row with the previously published row of the same key in the same revision:

- **Same actions, target, version and values:** keep its generation, even if the title, position or indicator changed.
- **Anything executable differs, or the row was absent:** allocate the next generation. A row that disappears and returns never regains its old one.
- **A v2 item without binding fields:** compare all its content except position.

`normalize` also validates a v2 view before it can be published: unique item IDs including the hero, declared action names, and targets, versions and values within 64 KiB each. Reject the whole provider result on failure.

## Actions

The UI sends back what the user saw. The core looks up what it means.

```rust
struct ActionSelection { stamp: ViewStamp, item: ItemKey, generation: ItemGeneration, action: ActionName }

struct Binding {
    generation: ItemGeneration,
    source: Option<SourceId>,   // present for published items
    data: BindingData,
}
struct BindingData {
    target: Option<Arc<str>>,
    version: Option<Arc<str>>,
    value: Option<Arc<str>>,
}
```

The session keys bindings by `(ItemKey, ActionName)`. App Launcher binds the installation ID and version; Calculator binds the exact string to copy. Both use the same dispatch path.

### Commit exactly once

An edit can race with the moment an action reaches the OS. A single atomic `CommitGate` per operation decides the winner:

```mermaid
stateDiagram-v2
    [*] --> Open: selection accepted
    Open --> Closed: edit, dismissal, changed binding or deadline
    Open --> Committed: adapter takes the permit
    Closed --> [*]: nothing happened
    Committed --> [*]: success, failure or outcome_unknown
```

The adapter receives a `CommitPermit` containing the gate and deadline. It finishes read-only checks, calls `permit.commit()` and, only if that returns `true`, immediately makes the OS call. `commit` checks the monotonic deadline. Both transitions use compare-and-swap from `Open`, so exactly one can succeed. An action waiting in an adapter's queue can still be cancelled.

Serialize permit registration with revision and catalog invalidation. In a short critical section, validate the stamp and binding against the current snapshots and register the open gate. An edit, session drop or catalog replacement closes affected gates in the same section before publishing the change. Release the lock before queueing work. This covers an edit arriving between a selection check and adapter dispatch.

| Gate at the deadline | Report |
|---|---|
| `Open`: successfully closed by the timer | `timeout`. It did not run and can no longer start. |
| `Closed` by an earlier invalidation | Preserve the original cancellation or stale-binding error. |
| `Committed`, no reply | `outcome_unknown`. Ignore a later reply, including for history. |

### Dispatch

1. **Accept.** If an action is unsettled, return `busy`. Otherwise require the current stamp, an exact binding and generation, and, for published items, a live source with the same item and binding. Failures return `stale_view`.
2. **Authorize.** Phase 1a has a fixed allowlist: App Launcher may read and publish installations, `@builtin/app-launcher:open:launch` may launch and `@builtin/calculator:calculate:copy` may copy text. Everything else returns `permission_denied`.
3. **Run.** Look up the owning plugin by command and call `execute` with the stored fields. Its `LaunchApp` or `CopyText` request returns through the dispatcher. Check the exact arguments against the binding and issue one permit for the operation. The request-scoped handle expires on settlement.
4. **Settle.** Send `ActionSettled { operation, stamp, result }`. Include `CloseOverlay` only if its stamp is still current. The UI checks again against its latest `query` stamp before closing.

| Adapter result | Reported as |
|---|---|
| Submitted or copied | Success |
| Installation no longer matches | `stale_view` |
| OS refused the launch | `launch_failed` |
| Denied, or no usable desktop | `permission_denied`, `ui_unavailable` |
| Gate closed by an edit or dismissal | `cancelled` |
| Gate closed by a changed binding | `stale_view` |
| Cannot tell whether it ran | `outcome_unknown` |

`Submitted` also carries a completion future. The operation tracker owns it after the session ends. `Opened` may [train ranking](#ranking-history), `Failed` becomes a menu-bar notice and `Unobservable` does neither. No completion reaches a later session.

### Example: launch during a refresh

Session 9, view 31, revision 4 contains `term`. Terminal is published with generation 12, bound to version `v1`.

| Step | State | Result |
|---|---|---|
| Terminal starts elsewhere | Running set changes | Dot appears. Generation stays 12. |
| `Enter` selects generation 12 | Operation 57, gate `Open` | Accepted against catalog 8 |
| The adapter checks the bundle and commits | Gate `Committed` | One OS call |
| Catalog 9 replaces Terminal with `v2` | Row gets generation 13 | Operation 57 is unaffected |
| The OS accepts the launch | Operation settles | `CloseOverlay`, applied once |
| `Opened` arrives five seconds later | Session 9 is gone | One history update. A newer palette is untouched. |

If catalog 9 is published before the adapter commits, the owner closes the gate and reports `stale_view`. If the bundle changed on disk before the watcher noticed, the adapter's own check returns the same error.

### Example: type while copying

The hero for `32% of 540` binds `value = "172.8"`. Press `Enter`, then type `0`.

- **The edit wins:** the gate closes. The clipboard is untouched and the action reports `cancelled`.
- **Copy wins:** the clipboard receives exactly `172.8`. The action reports success, but revision 5 is current, so the palette stays open. Another `Enter` before the acknowledgement returns `busy`.

## Ranking history

Phase 1a stores [frecency](SEARCH.md#learning-from-selections) only: one decaying number per item, with no list of past launches.

```text
weight(now) = weight × 0.5 ^ (max(0, now − updated_at) / 14 days)
on success:   weight = weight(now) + 1, updated_at = now
bonus       = floor(32 × weight(now) / (weight(now) + 3))
sort by       matcher score + bonus, descending; then ItemKey, ascending
```

The 14-day half-life and both bonus constants are *proposed*. An unseen item gets zero, one launch just now adds 8, and the bonus is capped at 31. Add it in a widened integer type. Keep the score and tie-break key for [`dwight explain`](SEARCH.md#explaining-a-ranking).

### Schema

```sql
-- history.sqlite3, user_version = 1
CREATE TABLE ranking_item (
  command_id    TEXT    NOT NULL,
  item_id       TEXT    NOT NULL,
  weight        REAL    NOT NULL CHECK (weight > 0.0),
  updated_at_ms INTEGER NOT NULL,            -- Unix time
  PRIMARY KEY (command_id, item_id)
) STRICT, WITHOUT ROWID;
```

The primary key is the `ItemKey`. Store no app name, path, query or launch log. Bundle SQLite so `STRICT` is always available. Use WAL with `synchronous = NORMAL` and `secure_delete = ON`. Create the file with user-only permissions. Apply migrations and `PRAGMA user_version = 1` in one transaction.

### Learn, save and clear

1. **Capture a ticket** with the `ItemKey` and current `HistoryEpoch` when a launch is accepted. Only explicit desktop selections while history is enabled can create one.
2. **On `Opened`,** consume the ticket once. Discard it if history is off or the epoch has changed. Otherwise update memory and publish a new history snapshot, used from the next revision.
3. **Save asynchronously.** Keep one pending batch: a `clear` flag plus the latest complete row per key. Write it in one transaction, deletion first. On failure merge it under any newer batch; a newer `clear` discards the older rows. A crash may lose the last few updates.
4. **Clear** by advancing the epoch immediately, which makes every older ticket, pending load and snapshot invalid. Rerank active searches without history. Replace pending rows with `clear`. Serialize deletion behind any in-flight write. Report success only after the deletion commits and `wal_checkpoint(TRUNCATE)` returns a zero busy flag. On failure keep ranking unpersonalized, keep the flag pending and offer Retry.

On startup, load off the input path and rank without history until ready. Drop rows whose decayed weight is below 0.05 (*proposed*; one launch lasts about 60 days). If the file is corrupt or has a newer `user_version`, leave it untouched, run without history and report it. Allow Clear to recreate it.

Disabling history advances the epoch, cancels pending learning and removes history from active searches. With `history_enabled = false`, skip loads and updates. Existing data remains until explicitly cleared.

## Invariants to test

Use fake adapters, paused Tokio time and an injected wall clock. No test needs a display.

| # | Invariant | Test |
|---|---|---|
| 1 | Only the current revision can publish or execute | Finish jobs for revisions 1–5 in every order. Only 5 appears. Execute a row from 4: `stale_view`, zero adapter calls. |
| 2 | A binding means what the user saw | Replace an app at the same path, remove it, and remove then restore it. The old selection never launches. |
| 3 | Cosmetic changes preserve activation | Reorder rows and toggle the running dot. Generation and binding stay equal. |
| 4 | An operation commits at most once | Race `commit` against an edit, close and deadline across threads. One winner; the OS call count is 1 only if commit won. |
| 5 | Timeouts are honest | Expire while queued: `timeout`, then release the adapter and see zero calls. Expire after commit: `outcome_unknown`, no replay. |
| 6 | Late work stays in its session | Close after submission, reopen, then deliver success or failure. The new session receives nothing. |
| 7 | Catalog publication is all or nothing | Install, move and delete during a scan, then overflow the queue. Readers see the old or the complete new generation. |
| 8 | Copied text equals displayed text | Run the [arithmetic vectors](plugins/CALCULATOR.md#phase-1a-arithmetic) through hero, binding and fake clipboard. |
| 9 | Learning happens once, after confirmed success | Deliver `Opened` once, after a clear and after `outcome_unknown`. Only the first changes a weight. |
| 10 | Clear survives failure and restart | Clear with a launch and a write in flight, fail the first deletion, retry and reopen the file. No rows return. |
| 11 | Ranking is reproducible | Repeat with the same catalog, history and time. Order matches, including ties. |
| 12 | The core stays portable | On Linux CI, `cargo tree -p dwight-core` contains no Rune or `dwight-os`. The [v1 fixtures](plugins/HELLO.md) pass unchanged. |
| 13 | Routing depends on registration alone | Publish identical item IDs from two fake commands. Match both without calling either plugin, dispatch only to the selected owner, then disable it. The other result survives. |

## What comes later

Add these with their first consumer. Do not reserve fields or variants for them in 1a.

| Phase | Addition | Where it attaches |
|---|---|---|
| 1b | CLI callers | A caller scope on dispatch. Invocations resolve their own target and create no history ticket. |
| 1b | Config reload and revocation | A policy generation captured with each query. Revocation closes open gates. |
| 1b | Query affinity | A second history table keyed by `ItemKey`, matched field and prefix length. Clear deletes both. |
| 1b | Paste | An opaque desktop target captured on opening. Window handles stay in `dwight-ui`. |
| 1b | Secondary actions and pending Enter | More bindings per row; one pending activation tied to a `ViewStamp` |
| 2 | Native plugins and confirmation | The v2 codec feeds the same `normalize`. Approval completes before the gate can commit. |
| 2–3 | View stack, layouts and previews | Saved views get a fresh `ViewId` on return. Preview jobs use the same slot rule. |
| 3 | File Search, paging, view-wide actions and `view.patch` | [File Search](plugins/FILE-SEARCH.md#persistent-filename-index) owns the index. The session tracks the live job, an opaque generation and current page. Use `view_generation` for actions on the whole view. [File Manager](plugins/FILE-MANAGER.md#shared-file-services) binds a reviewed plan and tracks each entry separately. |
| 4 | MCP callers | Another caller scope with no access to ranking history |
| 5 | Streaming text and GIF previews | Ordered `append_text` deltas and [scoped media handles](plugins/GIF-PICKER.md#media-and-session-contract) for verified output. |

For a [hybrid command](SEARCH.md#merging-hybrid-results), key job slots by command and contribution (`catalog` or `live`). The live job also captures the catalog generation it augments. Invalidate it on replacement. A live-only plugin can retire its own snapshot by notifying the host of a generation change. No core type contains its index, backend or watcher handles.
