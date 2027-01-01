# Core data model

[Dwight docs](README.md) · [Domain glossary](domain.md) · [Product specification](../spec.md) · Planned

Type `term`, select Terminal and press `Enter`. A background scan might replace that installation or find a second copy. **The key identifies the item. The binding fixes what can run.** Only the selected installation may open.

[Boundaries](#data-boundaries) · [Identities](#identities) · [Ownership](#ownership-and-lifetimes) · [Registry](#command-registration) · [Catalog](#app-catalog) · [Sessions](#sessions-and-snapshots) · [Actions](#actions) · [History](#ranking-history) · [Tests](#invariants-to-test) · [Later](#what-comes-later)

This proposed model starts in [Phase 1a](ROADMAP.md#phase-1a-daily-driver-mvp) with App Launcher, Calculator, one `compact` Root Search view per opening and primary actions only. [Later phases](#what-comes-later) add static command discovery and explicit searches of plugin-owned indexes.

## Data boundaries

`dwight-ui` assembles the [resident app](ARCHITECTURE.md#shared-code-and-native-adapters), injecting plugins and adapters. `dwight-core` depends on shared SDK and protocol contracts. It has no dependency on Rune, `dwight-os` or a particular plugin. Pure `dwight calc` calls Calculator directly, even when the resident is running.

| Boundary | What crosses it |
|---|---|
| [Command registration](PLUGINS.md#root-search-strategies) | Command IDs, titles, aliases, keywords and optional routing rules. Private indexes stay with their plugins. |
| [Linked handlers](PLUGINS.md#sdk-scope-by-phase), 1a | `dwight_protocol` holds data; `dwight_sdk` supplies handlers and a request-local `Context`. Normalize returned views to core rows and bindings in process. |
| [Internal services](PLUGINS.md#typed-host-operations), 1a | Private calls for linked modules, including catalog publication. Core-defined adapters exchange plain requests and results. OS locators, window handles and Rune objects stay with their adapters. |
| [Local data](CONFIGURATION.md#settings-and-local-data), 1a | Validated startup settings and [ranking rows](#ranking-history). Sessions, indexes of published items and executable bindings stay in memory. |
| [Control API](PROTOCOL.md#connection-and-initialization), 1b | Scoped requests and bounded data. External callers cannot supply a session, selection or binding. |

### Relationships

The diagram shows current state for an open session. A catalog can serve many sessions. Each activation has at most one current search job. Only a command route needs a handler.

```mermaid
erDiagram
    Plugin ||--|{ Command : registers
    Command ||--o{ ActionDeclaration : declares
    Command ||--o| CatalogSource : registers
    CatalogSource ||--o| CatalogSnapshot : publishes
    CatalogSnapshot ||--o{ CatalogItem : contains
    Command o|--o{ SearchJob : handles
    Session ||--|| ActiveView : owns
    ActiveView ||--o| SearchJob : schedules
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
| `ItemKey` | (`@builtin/app-launcher:open`, `mac-7f3a…`) | `CommandId` plus opaque item ID. |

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
| Command registry | Command registrations, including reserved prefixes, and source registrations | Resident app, including while hidden |
| Local search catalog | Discoverable command fields, accepted `CatalogSnapshot`s and matching data | Resident app, including while hidden |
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

`CoreError` pairs a [canonical error kind](PROTOCOL.md#action-validation-and-errors) shared through `dwight_protocol` with a display-safe message.

## Command registration

The registry records each command's `CommandId`, owner, validated declaration and actions by name. The declaration fixes kind, supported layouts, required capabilities and any Root Search rules, including optional literal and host-supplied variable prefixes. Each enabled command has one active registration with its handler. The host resolves actions, routing and grants; a result can only reference actions of its own command.

| Phase 1a command | Kind | Root contribution | Primary action |
|---|---|---|---|
| `@builtin/app-launcher:open` | `view` | `catalog`: host matches published items | `launch` with installation ID and version |
| `@builtin/calculator:calculate` | `both` | `triggered`: `= ` or number followed by `+`, `-`, `*` or `/` | `copy` only for a complete answer, with the exact displayed value |

Validate before making a registration visible. Reject duplicate plugin, command or action IDs in their respective scopes, unknown capabilities, missing required handlers and invalid [strategy declarations](PLUGINS.md#root-search-strategies). A declared capability grants nothing by itself.

**Prefix ownership.** Reject a prefix already assigned to another command. The registry keeps both literal and variable prefixes reserved even when disabled or denied. A matching edit then reports the blocked route without dispatch or catalog search.

**Disable** retires the active registration. Stop its producers, cancel its jobs, withdraw discovery entries and results, invalidate its bindings and close uncommitted gates. Other plugins stay available. Re-enabling creates a fresh registration even for identical IDs. Reject publications and replies from retired registrations, but track committed operations by `OperationId` to completion.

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
    status: ViewStatus,         // catalog state, local_complete, guidance or errors
}
struct Row {
    key: ItemKey,
    generation: ItemGeneration,
    title: Arc<str>, subtitle: Option<Arc<str>>, icon: Option<IconRef>,
    badge: Option<Badge>,
    actions: Vec<ActionLabel>,  // name and title only
}
```

Publish the complete `ViewSnapshot` and corresponding private binding map together. The UI receives only the snapshot. It can read the latest one directly and coalesce redraws. Root Search keeps the published order until another edit or explicit refresh. Track the highlighted `ItemKey` and never substitute a neighbor on activation. In 1a, `Enter` before a current result requires a fresh press.

### Running a query

Capture the [route](SEARCH.md#routing-a-query) once per committed edit. The root view has **one search slot**, either idle, awaiting a job, or holding a settled result. A job carries `JobId`, stamp, cancellation token, monotonic deadline and one of:

- **Catalog:** text, permitted catalog snapshots, history snapshot and ranking clock. Match all indexed fields locally, with no plugin call.
- **Command:** one registration, routed argument, layout, limit and relevant generation. Check scope, availability and minimum length. Only the chosen `query` receives the argument. An empty or blocked route needs no job.

**Accept only the expected job.** Check the stamp, job ID, route, registration, relevant generations, grants and deadline. Retire it before publishing. Drop obsolete replies and errors. A replacement before first publication gets a fresh `JobId` within the original deadline.

| Event | Session owner does |
|---|---|
| New committed text | Cancel the obsolete read, drop old bindings and route the new text. |
| Expected result | Publish one validated snapshot and bindings. Preserve its order until the next edit or explicit refresh. |
| Failure or expiry | Retire the job and report the issue. No secondary search. |
| New catalog | Immediately withdraw revoked rows, invalidate changed or missing bindings and close their gates. Replace an affected unfinished catalog job only. Defer additions and reordering until the next search. Never restart a triggered command. |
| Badge changes | Update indicators. Keep generations and bindings. |
| History cleared or disabled | Drop old scoring jobs and history; restart unfinished catalog matching without history. A user-requested clear or disable explicitly refreshes a displayed catalog view. |
| Close or drop | Cancel jobs and uncommitted work, then discard the view. |

`local_complete` marks settlement of the selected local route (catalog or Calculator), including guidance, failure or expiry. Only those routes accept [pending Enter](PALETTE.md#fast-typing-and-activation). A Calculator hint settles the revision with a status message, no hero and no bindings. Cancel pending activation immediately. Other triggered commands have their own loading state and always require a fresh selection. Initial indexing has its own status.

Cancel down the session → view → revision → job tree. Bound [worker capacity](ARCHITECTURE.md#keeping-work-off-the-input-path); retain at most one replacement query per busy sequential provider. An uncooperative read still occupies its worker after expiry but loses publication rights.

### When a row changes meaning

Validate a whole contribution before use: unique item IDs across hero and sections, distinct declared action references per item, and optional UTF-8 `target`, `version` and `value` strings of at most 64 KiB each. Normalize the item's target and version together with each action's value. Reject an invalid batch as a unit.

Compare each row with the previously published row of the same key and stamp:

- **Same registration, ordered actions, input contracts, target, version and values:** keep its generation across cosmetic changes such as a running indicator. Dedicated views may also reorder rows without changing the generation. For an item without binding fields compare all content except position.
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

Session 9, view 31, revision 4 contains `term`. Terminal is published with generation 12, bound to installation state `A`.

| Step | State | Result |
|---|---|---|
| Terminal starts elsewhere | Running set changes | Dot appears. Generation stays 12. |
| `Enter` selects generation 12 | Operation 57, gate `Open` | Accepted against catalog 8 |
| The adapter checks the bundle and commits | Gate `Committed` | One OS call |
| Catalog 9 replaces Terminal with installation state `B` | Row gets generation 13 | Operation 57 is unaffected |
| The OS accepts the launch | Operation settles | `CloseOverlay`, applied once |
| `Opened` arrives five seconds later | Session 9 is gone | One history update. A newer palette is untouched. |

If catalog 9 is published before the adapter commits, the owner closes the gate and reports `stale_view`. If the bundle changed on disk before the watcher noticed, the adapter's own check returns the same error.

### Example: type while copying

The hero for `= 32% of 540` binds `value = "172.8"`. Press `Enter`, then type `0`.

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
-- history.sqlite3
CREATE TABLE ranking_item (
  command_id    TEXT    NOT NULL,
  item_id       TEXT    NOT NULL,
  weight        REAL    NOT NULL CHECK (weight > 0.0),
  updated_at_ms INTEGER NOT NULL,            -- Unix time
  PRIMARY KEY (command_id, item_id)
) STRICT, WITHOUT ROWID;
```

The primary key is the `ItemKey`. Store no app name, path, query or launch log. Bundle SQLite so `STRICT` is always available. Use WAL with `synchronous = NORMAL` and `secure_delete = ON`. Create the file with user-only permissions.

### Learn, save and clear

1. **Capture a ticket** with the `ItemKey` and current `HistoryEpoch` when a launch is accepted. Only explicit desktop selections while history is enabled can create one.
2. **On `Opened`,** consume the ticket once. Discard it if history is off or the epoch has changed. Otherwise update memory and publish a new history snapshot, used from the next revision.
3. **Save asynchronously.** Keep one pending batch: a `clear` flag plus the latest complete row per key. Write it in one transaction, deletion first. On failure merge it under any newer batch; a newer `clear` discards the older rows. A crash may lose the last few updates.
4. **Clear** by advancing the epoch immediately, which makes every older ticket, pending load and snapshot invalid. Rerank active searches without history. Replace pending rows with `clear`. Serialize deletion behind any in-flight write. Report success only after the deletion commits and `wal_checkpoint(TRUNCATE)` returns a zero busy flag. On failure keep ranking unpersonalized, keep the flag pending and offer Retry.

On startup, load off the input path and rank without history until ready. Serialize learning with the load so a late load cannot overwrite a new success. Drop rows whose decayed weight is below 0.05 (*proposed*; one launch lasts about 60 days). If the file is corrupt or the schema is unrecognized, leave it untouched, run without history and report it. Allow Clear to recreate it.

Disabling history advances the epoch, cancels pending learning and removes history from active searches. With `history_enabled = false`, skip loads and updates. Existing data remains until explicitly cleared. Clear still works while disabled.

## Invariants to test

Use fake adapters, paused Tokio time and an injected wall clock. No test needs a display.

| # | Invariant | Test |
|---|---|---|
| 1 | Only the current revision can publish or execute | Finish jobs for revisions 1–5 in every order. Only 5 appears. Execute a row from 4: `stale_view`, zero adapter calls. |
| 2 | A binding means what the user saw | Replace an app at the same path, remove it, and remove then restore it. The old selection never launches. |
| 3 | Background changes preserve Root Search order | Toggle the running dot and publish a new, higher-scoring app. The dot changes in place; order, highlight, generation and binding stay equal. The new app can appear after the next edit. |
| 4 | An operation commits at most once | Race `commit` against an edit, close and deadline across threads. One winner; the OS call count is 1 only if commit won. |
| 5 | Timeouts are honest | Expire while queued: `timeout`, then release the adapter and see zero calls. Expire after commit: `outcome_unknown`, no replay. |
| 6 | Late work stays in its session | Close after submission, reopen, then deliver success or failure. The new session receives nothing. |
| 7 | Catalog publication is all or nothing | Install, move and delete during a scan, then overflow the queue. Readers see the old or the complete new generation. |
| 8 | Copied text equals displayed text | Run the [arithmetic vectors](plugins/CALCULATOR.md#phase-1a-arithmetic) through hero, binding and fake clipboard. |
| 9 | Learning happens once, after confirmed success | Deliver `Opened` once, after a clear and after `outcome_unknown`. Only the first changes a weight. |
| 10 | Clear survives failure and restart | Clear with a launch and a write in flight, fail the first deletion, retry and reopen the file. No rows return. |
| 11 | Ranking is reproducible | Repeat with the same catalog, history and time. Order matches, including ties. |
| 12 | The core stays portable | On Linux CI, `cargo tree -p dwight-core` contains no Rune or `dwight-os`. Run core tests without a display server. |
| 13 | Routing depends on registration alone | Publish identical item IDs from two fake commands. Match both without calling either plugin, dispatch only to the selected owner, then disable it. The other result survives. |
| 14 | A stamp alone cannot admit a reply | Replace the matching job at the same revision, then deliver the original success and timeout. Neither changes the new slot. |
| 15 | Retired work stays retired | Disable during a scan, re-enable, then publish through the old handle. No old rows return. |
| 16 | Prefix ownership survives disable or denial | Disable Calculator, then try assigning `= ` to another command. Reject the conflict. Submit `= 2+2` and `2+`: no handler runs and no catalog search starts. Repeat with Calculator denied. |
| 17 | Guidance cannot activate an earlier or future answer | Edit `2+3` to `2+` and press Enter. The hint settles the revision with no binding. Type `4`; the new answer requires a fresh press. |

## What comes later

Add these with their first consumer. Do not reserve fields or variants for them in 1a.

### Phase 1b: policy, activation and history

- **Caller scope.** Check caller, declaration, grants, consent and resource limits before discovery, matching, dispatch and delivery, even for cached data. Capture a policy generation with each job. On reload retire affected jobs, results and open gates.
- **CLI.** [Direct invocations](PLUGINS.md#commands-views-and-host-operations) validate input and output schemas. Mutations resolve their own target and declared `invoke_action`. Callers receive data, never palette effects. CLI catalog search may read history; no CLI operation trains it.
- **Activation.** Resolve primary and secondary slots before filtering. Leave a denied shortcut empty. Bind Paste to the desktop target captured on open. [Pending Enter](PALETTE.md#fast-typing-and-activation) holds one stamp for up to 100 ms; only an eligible local launch or Copy can consume it at `local_complete`.
- **Affinity.** Add a second table keyed by item, matched field ID and normalized prefix length. Invalidate on field change. Clear both stores together. [Explain](SEARCH.md#explaining-a-ranking) uses the actual permitted catalog scoring pass and generation without querying plugins.

### Phase 2: discovery and search contributions

Root Search can display three kinds of results:

| Input | Identity and lifetime | On a root edit |
|---|---|---|
| Static command metadata | `CommandId`, while enabled; keep command keys distinct from `ItemKey` even in history | Match titles, aliases and keywords locally without starting a plugin. Selection opens a view or collects invocation inputs. A match never authorizes a mutation. |
| Published catalog | `ItemKey` in an authorized source snapshot | Match locally. Only registered linked sources can publish. |
| Triggered `query` reply | `ItemKey` in the selected command's result for this stamp | Request one bounded read instead of matching the catalog. Never index replies, previews or entered text. |

Static discovery is independent of `[commands.root]`. Omission means selection only, as for File Manager and GIF Picker. [Root Search](SEARCH.md#routing-a-query) checks literal prefixes before the resident's variable prefix. Never loop over plugin handlers to ask which one wants an edit.

**Selection.** Opening a matched view command creates a new activation with `scope = "command"`. Bind the selected `CommandId` to its registration; never use the matched title as a query or execute a command simply because its alias matched. Only eligible apps and non-sensitive static commands can train ranking.

### Example: leaving a file search

1. `fs abc` starts job 62 for `@builtin/file-search:search-files` at revision 7. Only File Search receives `abc`.
2. Replace the text with `term`. Revision 8 cancels job 62 and starts catalog job 63. Its only publication shows local results including Terminal.
3. Job 62 finishes late. Its stamp and ID no longer match. Discard its rows and actions. No file can appear under the highlight or receive `Enter`.

### Further boundaries

| Phase | Addition |
|---|---|
| 2 | [Native plugins](PLUGINS.md#host-requirements) use the same validation after trust approval and initialization. Resolve any [confirmation](PROTOCOL.md#action-validation-and-errors) before calling the handler. For an independently mutating child, dispatch to the child is the commit point. |
| 2–3 | Fresh `ViewId` on every activation, including return. From Phase 3 apply `view.patch` atomically. Bind previews to selection, generation and request ID; use `view_generation` for view-wide actions. |
| 3 | [File Search](plugins/FILE-SEARCH.md#persistent-filename-index) owns its private index, watchers, backend, ranking and paging. The core tracks a bounded page, job, opaque generation and cursor. On invalidation retire affected jobs, bindings, previews and cursors. File count never increases the core catalog. [File Manager](plugins/FILE-MANAGER.md#review-and-apply-changes) binds a reviewed plan and uses one permit per entry. |
| 4 | [MCP](MCP.md#default-access) neither reads nor trains ranking history. Restrict default app matching and output to names and IDs. Enforce peer and headless consent checks for protected data. |
| 5 | `PublishMetadata` replaces desktop-only opted-in IDs, titles and keywords for Snippets and Quicklinks. Withdraw on opt-out. Keep bodies and templates private. Streaming adds ordered `append_text` and cancellation-only actions; [GIF media handles](plugins/GIF-PICKER.md#media-and-session-contract) stay local. |
