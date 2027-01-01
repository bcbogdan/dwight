# Core data model

[Dwight docs](README.md) · [Domain glossary](domain.md) · [Draft v2.17](../spec.md) · Planned

Type `term`, select Terminal and press `Enter`. A refresh might reorder the results, replace that installation or find a second copy. **The key identifies the item. The binding fixes what can run.** Only the selected installation may open.

[Boundaries](#data-boundaries) · [Identities](#identities) · [Ownership](#ownership-and-lifetimes) · [Registry](#command-registration) · [Catalog](#app-catalog) · [Sessions](#sessions-and-snapshots) · [Actions](#actions) · [History](#ranking-history) · [Tests](#invariants-to-test) · [Later](#what-comes-later)

Build [Phase 1a](ROADMAP.md#phase-1a-daily-driver-mvp) with two linked plugins, one published catalog, one live calculator, one `compact` Root Search view per opening and primary actions only. The shapes below describe internal state. [Later phases](#what-comes-later) add static discovery, hybrid search and other consumers without changing who owns a result.

## Data boundaries

`dwight-ui` assembles the [resident app](ARCHITECTURE.md#shared-code-and-native-adapters), injecting plugins and adapters. `dwight-core` depends on shared SDK and protocol contracts. It has no dependency on Rune, `dwight-os` or a particular plugin. Pure `dwight calc` calls Calculator directly, even when the resident is running.

| Boundary | What crosses it |
|---|---|
| SDK today | Keep the [Hello v1 fixture](plugins/HELLO.md) and flat `View` unchanged. The only v2 type is [`SearchStrategy`](../crates/dwight-protocol/src/v2.rs), [re-exported by the SDK](../crates/dwight-sdk/src/lib.rs). |
| [Linked v2 handlers](PLUGINS.md#sdk-version-coexistence), 1a | `dwight_protocol::v2` holds data; `dwight_sdk::v2` supplies handlers and a request-local `Context`. Normalize returned views to core rows and bindings. No v2 codec. |
| [Internal services](PLUGINS.md#typed-host-operations), 1a | Private calls for linked modules, including catalog publication. Core-defined adapters exchange plain requests and results. OS locators, window handles and Rune objects stay with their adapters. |
| [Local data](CONFIGURATION.md#settings-and-local-data), 1a | Validated startup settings and [ranking rows](#ranking-history). Sessions, indexes of published items and executable bindings stay in memory. |
| [Control v1](PROTOCOL.md#connection-and-initialization), 1b | Scoped requests and bounded data. External callers cannot supply a session, selection or binding. |

### Relationships

The diagram shows current state for an open session. A catalog can serve many sessions. Each session derives its own rows and bindings, including rows from live replies.

```mermaid
erDiagram
    Plugin ||--|{ Command : registers
    Command ||--o{ ActionDeclaration : declares
    Command ||--o| CatalogSource : registers
    CatalogSource ||--o| CatalogSnapshot : publishes
    CatalogSnapshot ||--o{ CatalogItem : contains
    Command ||--o{ Job : supplies
    Session ||--|| ActiveView : owns
    ActiveView ||--o{ Job : schedules
    ActiveView ||--o{ Row : displays
    Command ||--o{ Row : supplies
    Row ||--o{ Binding : offers
    ActionDeclaration ||--o{ Binding : describes
```

Each row belongs to one command. A binding pairs an item with one declared action. Each accepted selection creates one operation, which can outlive the row and session. An eligible key has at most one frecency record, independent of the current catalog.

## Identities

Use [canonical IDs](CLI.md#command-and-action-ids) for registration, grants and stored references. Only the CLI expands shorthand.

| Type | Example | Meaning |
|---|---|---|
| `PluginId` | `@builtin/app-launcher` | Stable owner, independent of a particular enablement |
| `CommandId` | `@builtin/app-launcher:open` | Plugin ID plus command name |
| `ActionName` | `launch` | Local to the command; canonical ID `@builtin/app-launcher:open:launch` |
| `ItemKey` | (`@builtin/app-launcher:open`, `mac-7f3a…`) | `CommandId` plus opaque item ID. Both search paths use the same key for the same item. |

Two commands may both return `terminal`. A plugin defines the stability of its item IDs. An [installation](plugins/APP-LAUNCHER.md#macos-catalog) keeps its key across restarts and in-place updates; replacement changes its opaque `version`, moving it changes its key. A live answer can reuse an item ID across queries without granting access to any earlier value.

Use distinct process-local counters for occurrences. Never reuse IDs within their scope, persist them or accept them as external authority.

| Type | Example | Scope and meaning |
|---|---|---|
| `SourceId` | 3 | One registration of a catalog producer, invalidated on disable |
| `SessionId`, `ViewId` | 9, 31 | One opening; one activation of a view |
| `Revision` | 4 | One committed edit in that view |
| `JobId` | 62 | One provider attempt, including a replacement within the same revision |
| `ItemGeneration` | 12 | One executable meaning of a row |
| `CatalogGeneration` | 8 | One content generation within a `SourceId` |
| `OperationId` | 57 | One activation attempt, including completion after the session closes |
| `HistoryEpoch` | 2 | Period between clears or changes to history settings |

Scope revisions to a view, item generations to a session and other counters to the process unless stated otherwise. `ViewStamp = (SessionId, ViewId, Revision)`. A snapshot can change many times at one stamp. A source generation guards a read; an item generation guards activation. Neither replaces the plugin's target version.

## Ownership and lifetimes

| Owner | State it alone changes | Lifetime |
|---|---|---|
| Core registry and catalog | Enabled commands, source registrations, accepted `CatalogSnapshot`s and matching data | Resident app, including while hidden |
| Linked App Launcher | Installation discovery, watcher subscription, running status and reconciliation queue | While enabled and authorized |
| Core session owner | Active view and revision, job slots, accepted results, bindings, latest snapshot and one action slot | `open_session` until close or drop |
| Core operation tracker | Accepted operations and late launch completions | Until settled and any completion observed, or quit |
| History owner | Frecency map, epoch, pending writes | Resident app |
| `dwight-ui` | Draft, IME, caret, highlight, focus | [Defined by the palette](PALETTE.md) |

Owners publish immutable snapshots (`Arc`). Old snapshots live until their last reader exits; retaining one confers no right to publish or execute. Hold no lock across an `await`, plugin call, scan or SQLite write.

The palette uses two local handles. Dropping the session closes it. `next` delivers coalescible snapshots and individual action settlements; `notices` carries late failures to the menu bar even after dismissal.

```rust
trait CoreApi {
    async fn open_session(&self) -> Result<Session, CoreError>;
    fn notices(&self) -> NoticeStream;
    async fn clear_history(&self) -> Result<(), CoreError>;
}

trait SessionApi {
    fn query(&mut self, text: Arc<str>) -> ViewStamp;
    fn snapshot(&self) -> Arc<ViewSnapshot>;
    fn execute(&mut self, selection: ActionSelection) -> Result<OperationId, CoreError>;
    async fn next(&mut self) -> SessionUpdate;
}
```

`CoreError` pairs a [canonical error kind](PROTOCOL.md#action-validation-and-errors) shared through `dwight_protocol::v2` with a display-safe message.

## Command registration

The registry maps each `CommandId` to one enabled plugin registration, its handler, validated command declaration and actions by name. The declaration fixes kind, supported layouts, required capabilities and any root search rules. The host resolves actions, routing and grants; a result can only reference actions of its own command.

| Phase 1a command | Kind | Root contribution | Primary action |
|---|---|---|---|
| `@builtin/app-launcher:open` | `view` | `catalog`: host matches published items | `launch` with installation ID and version |
| `@builtin/calculator:calculate` | `both` | `live`: read-only `query` returns zero or one hero | `copy` with the exact displayed value |

Validate before making a registration visible. Reject duplicate plugin, command, action or trigger assignments in their respective scopes, unknown capabilities, missing required handlers and invalid [strategy declarations](PLUGINS.md#root-search-strategies). A declared capability grants nothing by itself.

**Disable** retires the registration. Stop its producers, cancel its jobs, withdraw discovery entries and results, invalidate its bindings and close uncommitted gates. Other plugins stay available. Re-enabling creates a fresh registration even for identical IDs. Reject publications and replies from retired registrations, but track committed operations by `OperationId` to completion. Keep reserved prefixes exclusive even when their provider is disabled.

## App catalog

App Launcher owns the installation list. The core stores only the generic **published items** needed for matching, display and binding. A catalog command has one source, with zero snapshots before first success and one current snapshot thereafter. Publishing runs independently of sessions. Typing causes no App Launcher call.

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

1. **Register.** Give the producer a private `PublishCatalog` handle scoped to one `SourceId` and command. The host sets visibility, required grants, item and byte limits. Only `open` gets a source in 1a.
2. **Prepare.** The [plugin reconciles changes](plugins/APP-LAUNCHER.md#catalog-publication) and submits a complete replacement with an increasing sequence. Allow one build and one latest pending replacement per source. Validate the entire batch [like a live view](#when-a-row-changes-meaning), enforce budgets and build matching data on a bounded worker.
3. **Publish.** Recheck registration, read grants and latest sequence. Atomically swap this source and its matching data only if content changed. Advance its generation, invalidating affected bindings and gates before exposure. On failure retain the last permitted snapshot. Distinguish initial indexing, a successful empty batch and a failed first load.
4. **Read.** Filter sources, items and searchable fields by scope before matching. Keep cosmetic badges such as a running dot separate, keyed by source, generation and item. Drop stale badge updates; current ones preserve bindings and matching data.
5. **Withdraw.** On disable or lost read access retire the source and remove its rows and badges immediately. Reject further publications from that handle. A new source gets a fresh `SourceId`. Loss of launch permission alone leaves authorized search available.

## Sessions and snapshots

Open a session asynchronously; discard a late open after dismissal. Start at revision zero with an empty query and no rows. The palette submits its latest committed draft once ready. Each `session.query` returns a new `ViewStamp` immediately and invalidates the preceding revision and its uncommitted action. The owner processes the latest pending text before any activation. Visible old rows are already inert.

```rust
struct ViewSnapshot {
    stamp: ViewStamp,
    hero: Option<Hero>,         // a row plus the expression and displayed value
    sections: Vec<Section>,     // stable section ID, optional heading and ordered rows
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

Publish the complete `ViewSnapshot` and corresponding private binding map together. The UI receives only the snapshot. It can read the latest one directly and coalesce redraws. It keeps a pinned `ItemKey` across reordering; it cannot substitute a neighbor on activation. In 1a, `Enter` before a current result requires a fresh press.

### Running a query

Capture committed text, a wall-clock instant for ranking and a history snapshot per revision. Each eligible contribution gets a slot holding **at most one expected job and one accepted result set**. In 1a these are app matching and local calculation. A job captures its `JobId`, stamp, owning registration, relevant snapshot generations, cancellation token and monotonic deadline. A replacement gets a fresh `JobId` even at the same stamp.

For ordinary nonempty text, match the permitted catalog with `nucleo` and run eligible Calculator `query` immediately. An explicit `= ` routes the remainder exclusively to Calculator. Check grants, availability and grapheme minimum after routing. Pass `scope = "root"`, `compact`, routed text, limit and remaining budget. Run no jobs for empty input.

**Accept only the expected job.** Before merging, the session owner checks the active stamp, slot's expected `JobId`, registration, relevant generations, current grants and deadline. Discard stale replies, including errors, without disturbing the replacement. Retire the job before publishing so duplicate deliveries have no effect.

| Event | Session owner does |
|---|---|
| New committed text | Cancel obsolete reads, drop old results and bindings and start eligible jobs. With none, publish an empty completed snapshot. |
| Expected result | Validate, replace that contribution, then merge all current sets. Show a valid hero first, followed by [ranked apps](#ranking-history). Publish as results arrive. |
| Failure or expiry | Retire the job, record the issue and publish even if no rows matched. Keep other contributions usable. Show expression errors only for explicit `= ` queries. |
| New catalog | Remove changed or missing bindings immediately. Replace the affected matching job using the new snapshot and the same revision, history and time. Keep unchanged rows available. |
| Badge changes | Update indicators. Keep generations and bindings. |
| History cleared or disabled | Replace the captured history with an empty snapshot. Discard old scoring jobs and rerank with the same text and clock. |
| Close or drop | Cancel jobs and uncommitted work, then discard the view. |

`local_complete` means no eligible in-memory match or local calculation remains pending. Compute it on each merge, including failures and timeouts. Initial indexing has its own status. Adapter-backed and external calls never delay this flag.

Cancel down the session → view → revision → job tree. Bound [worker capacity](ARCHITECTURE.md#keeping-work-off-the-input-path); retain at most one replacement query per busy sequential provider. An uncooperative read still occupies its worker after expiry but loses publication rights.

### When a row changes meaning

Validate a whole contribution before use: unique item IDs across hero and sections, distinct declared action references per item, and optional UTF-8 `target`, `version` and `value` strings of at most 64 KiB each. Normalize the item's target and version together with each action's value. Reject an invalid batch as a unit.

Compare each merged row with the previously published row of the same key and stamp:

- **Same registration, ordered actions, input contracts, target, version and values:** keep its generation across cosmetic changes such as a new title, position or indicator. For an item without binding fields compare all content except position.
- **Changed meaning or absent row:** invalidate the old bindings and close their open gates. Allocate a fresh generation for a new or changed row. Removal followed by reinsertion cannot revive a selection, even if the UI coalesced the intervening snapshots.

## Actions

On keydown the UI sends identifiers only. The session looks up `(ItemKey, ActionName)` in the current stamp's private map. Each available action has one immutable binding to its owning registration and the exact fields supplied at publication.

```rust
struct ActionSelection { stamp: ViewStamp, item: ItemKey, generation: ItemGeneration, action: ActionName }

struct Binding {
    owner: Arc<CommandRegistration>,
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

### Dispatch

1. **Accept.** Reject a second unsettled action with `busy` before queueing. Require the current stamp, registration, item generation and binding. For a published item, require the same source, key and executable fields in its current snapshot. A newer catalog generation alone is harmless. Return `stale_view` for missing or superseded bindings.
2. **Authorize.** Check [support, grants and availability](ARCHITECTURE.md#operation-availability) before offering actions and again on use. The 1a allowlist permits scoped `ListApps`, `WatchApps` and publication by App Launcher (`os:apps:read`), `LaunchApp` by its `launch` action (`os:apps:launch`) and `CopyText` by Calculator's `copy` action (`clipboard:write`). Deny other privileged calls. Queries are read-only.
3. **Run.** Reserve the action slot and register one operation with its ID, selection, binding, deadline, gate and optional [history ticket](#learn-save-and-clear). Call the owner's `execute` with the original item and action IDs and unchanged strings. The dispatcher checks the live parent, operation and exact arguments: launch `(app_id, version)` must equal `(target, version)`; copied text must equal `value`. Issue at most one permit.
4. **Settle.** Expire the request handle, release the slot and deliver one `ActionSettled { operation, stamp, result }` per accepted operation while the session lives. Never coalesce settlements. Deliver a successful `CloseOverlay` once if the stamp is still current; the UI rechecks it before closing. A later edit can suppress the effect without undoing completed work.

### Commit exactly once

An edit can race with the moment an action reaches the OS. A single atomic `CommitGate` per operation decides the winner:

```mermaid
stateDiagram-v2
    [*] --> Open: selection accepted
    Open --> Closed: invalidation, refusal or deadline
    Open --> Committed: adapter takes the permit
    Closed --> [*]: nothing happened
    Committed --> [*]: success, failure or outcome_unknown
```

The [adapter deadline](PROTOCOL.md#desktop-adapters) is the earlier of the parent deadline and two seconds including queueing. The adapter verifies the originating desktop and exact target, then takes a single-use `CommitPermit` immediately before the OS call. Recheck deadline, grants, availability, stamp and binding at commit. Only the winner of the atomic `Open → Committed` transition may call the OS.

Serialize validation and gate registration with invalidation. An edit, drop, disable, revocation or binding change closes affected open gates before exposing the change. Serialize the final checks and transition the same way. Release the lock before queueing, calling handlers or entering the OS. Never replay a committed operation.

| Gate at the deadline | Report |
|---|---|
| `Open`: successfully closed by the timer | `timeout`. It did not run and can no longer start. |
| Already `Closed` | Preserve the original reason. |
| `Committed`, no reply | `outcome_unknown`. Ignore a later reply, including for history. |

Return [typed errors](PROTOCOL.md#action-validation-and-errors) with display-safe messages: `cancelled` on edit or dismissal, `stale_view` on changed target, `permission_denied` on denial, `ui_unavailable` without the desktop, `unsupported_platform` without support and `launch_failed` on definite OS refusal.

Copy succeeds on clipboard acknowledgement. Launch succeeds on [OS submission](plugins/APP-LAUNCHER.md#launch-handoff), ending the submission deadline. The operation tracker retains the completion even after dismissal. `Opened` may train ranking, `Failed` becomes a menu-bar notice and `Unobservable` does neither. Focus is independent. A late completion never affects a later session.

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

On startup, load off the input path and rank without history until ready. Serialize learning with the load so a late load cannot overwrite a new success. Drop rows whose decayed weight is below 0.05 (*proposed*; one launch lasts about 60 days). If the file is corrupt or has a newer `user_version`, leave it untouched, run without history and report it. Allow Clear to recreate it.

Disabling history advances the epoch, cancels pending learning and removes history from active searches. With `history_enabled = false`, skip loads and updates. Existing data remains until explicitly cleared. Clear still works while disabled.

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
| 14 | A stamp alone cannot admit a reply | Replace the matching job at the same revision, then deliver the original success and timeout. Neither changes the new slot. |
| 15 | Retired work stays retired | Disable during a scan, re-enable, then publish through the old handle. No old rows return. Disable Calculator and verify `= ` never falls through. |

## What comes later

Add these with their first consumer. Do not reserve fields or variants for them in 1a.

### Phase 1b: policy, activation and history

- **Caller scope.** Check caller, declaration, grants, consent and resource limits before discovery, matching, dispatch and delivery, even for cached data. Capture a policy generation with each job. On reload retire affected jobs, results and open gates.
- **CLI.** [Direct invocations](PLUGINS.md#commands-views-and-host-operations) validate input and output schemas. Mutations resolve their own target and declared `invoke_action`. Callers receive data, never palette effects. CLI catalog search may read history; no CLI operation trains it.
- **Activation.** Resolve primary and secondary slots before filtering. Leave a denied shortcut empty. Bind Paste to the desktop target captured on open. [Pending Enter](PALETTE.md#fast-typing-and-activation) holds one stamp for up to 100 ms; only an eligible local launch or Copy can consume it at `local_complete`.
- **Affinity.** Add a second table keyed by item, matched field ID and normalized prefix length. Invalidate on field change. Clear both stores together. [Explain](SEARCH.md#explaining-a-ranking) uses the actual permitted catalog scoring pass and generation, without live queries.

### Phase 2: discovery and search contributions

Keep three different inputs to Root Search:

| Input | Identity and lifetime | On a root edit |
|---|---|---|
| Static command metadata | `CommandId`, while enabled; keep command keys distinct from `ItemKey` even in history | Match titles, aliases and keywords locally without starting a plugin. Selection opens a view or collects invocation inputs. A match never authorizes a mutation. |
| Published catalog | `ItemKey` in an authorized source snapshot | Match locally. Only registered linked sources can publish. |
| Live `query` reply | `ItemKey` in an accepted job result for this stamp | Request a bounded read when eligible. Never index replies, previews or entered text. |

Static discovery is independent of `[commands.root]`. Omission means static only, as for File Manager and GIF Picker. Key item slots by `(CommandId, contribution)`: `catalog` requires a linked source, `live` a view-capable handler, `hybrid` both. Native plugins initially support static discovery and live queries. Dedicated views use `scope = "command"` independently.

**Routing and scheduling.** Resolve the longest explicit prefix first. Strip it for both paths and restrict both to that command. Apply [mode and consent](PLUGINS.md#root-search-strategies) separately: `off` (default) sends no text, `prefix` sends only the remainder and `live` also allows unprefixed edits. Disabling live calls preserves permitted catalog matches. Recheck scope and grapheme minimum at dispatch. Apply [debounce, deadlines and caps](SEARCH.md#scheduling-live-providers) in configured order regardless of arrival order.

**Merge.** Recompute from validated, scope-filtered sets on each change. Keep at most one `answer` hero (live-only, Calculator first), then `host` matches, labeled `provider` sections in configured order and fallbacks. Explicit aliases outrank learned preferences. Preserve provider order without comparing provider scores. Only eligible apps and non-sensitive static commands can train ranking.

### Example: hybrid rows and a late reply

1. A linked project picker publishes two pins. For `dwi`, both slots capture catalog generation 8. Local matching never waits for live work.
2. The catalog matches `A, B`; live returns `B, C, D` with `ranking = "provider"`. With a combined limit of three, [deduplicate by `ItemKey` before limiting](SEARCH.md#merging-hybrid-results): take catalog matches first, then unique live rows in order. Either arrival order yields `A, B, C` if both bindings for `B` agree. Keep the catalog row and preserve `B`'s generation. On conflict suppress `B`, close its open gate and require a fresh consistent result. Never splice labels and actions.
3. If generation 9 replaces 8 **before** the live reply, retire both old jobs and the old live set. Invalidate affected bindings, rematch and replace eligible live work within the original deadline. A late reply for 8 fails the slot check even with identical text and stamp. On timeout retain permitted catalog hits and mark the live part incomplete.

### Further boundaries

| Phase | Addition |
|---|---|
| 2 | [Native v2](PLUGINS.md#host-requirements) uses the same validation after trust and negotiation. Resolve any [confirmation](PROTOCOL.md#action-validation-and-errors) before calling the handler. For an independently mutating child, dispatch to the child is the commit point. |
| 2–3 | Fresh `ViewId` on every activation, including return. From Phase 3 apply `view.patch` atomically. Bind previews to selection, generation and request ID; use `view_generation` for view-wide actions. |
| 3 | [File Search](plugins/FILE-SEARCH.md#persistent-filename-index) owns its private index, watchers, backend, ranking and paging. The core tracks a bounded page, job, opaque generation and cursor. On invalidation retire affected jobs, bindings, previews and cursors. File count never increases the core catalog. [File Manager](plugins/FILE-MANAGER.md#review-and-apply-changes) binds a reviewed plan and uses one permit per entry. |
| 4 | [MCP](MCP.md#default-access) neither reads nor trains ranking history. Restrict default app matching and output to names and IDs. Enforce peer and headless consent checks for protected data. |
| 5 | `PublishMetadata` replaces desktop-only opted-in IDs, titles and keywords for Snippets and Quicklinks. Withdraw on opt-out. Keep bodies and templates private. Streaming adds ordered `append_text` and cancellation-only actions; [GIF media handles](plugins/GIF-PICKER.md#media-and-session-contract) stay local. |
