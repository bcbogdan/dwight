# Core data model

[Dwight docs](README.md) · [Domain glossary](domain.md) · [Product specification](../spec.md) · Planned

Type `term`, select Terminal and press `Enter`. A background scan might replace that installation or find a second copy. **The key identifies the item. The binding fixes what can run.** Only the selected installation may open.

[Boundaries](#data-boundaries) · [Identities](#identities) · [Ownership](#ownership-and-lifetimes) · [Registry](#command-registration) · [Catalog](#app-catalog) · [Sessions](#sessions-and-snapshots) · [Actions](#actions) · [History](#ranking-history) · [Tests](#invariants-to-test) · [Consumers](#consumer-requirements)

The [current objective](ROADMAP.md#current-objective) uses App Launcher publications and explicit File Search queries. Root Search opens in `compact`. Dedicated file views support filtering, paging and lazy previews. Calculator examples illustrate the planned `Answer` variant.

## Data boundaries

`dwight-ui` assembles the [resident app](ARCHITECTURE.md#shared-code-and-native-adapters), linking first-party built-in modules (`app-launcher`, `file-search`, etc.) and injecting typed `dwight-os` adapters. Built-in modules consume typed `dwight-os` adapters directly while sharing `dwight-sdk` view, row and action types; `dwight-core` depends on `dwight-sdk` for shared types, with no dependency on Rune, `dwight-os` or a particular plugin. Capability and policy enforcement concentrates at real trust boundaries (OS/TCC permissions, user-configured roots and exclusions, external CLI/MCP over `control.sock`, destructive confirmations and future unsandboxed third-party native plugins) rather than capability-checking trusted first-party Rust code against itself. Pure `dwight calc` calls the shared evaluator directly.

| Boundary | What crosses it |
|---|---|
| [Linked plugins](PLUGINS.md#sdk-consumers) | Command registrations, shared rows and declared actions. Plugins keep feature state, watchers and private indexes. |
| [Internal services](PLUGINS.md#typed-host-operations) | Scoped catalog publication and typed OS requests and results. Native locators, window handles and Rune objects stay with their adapters. |
| [Local data](CONFIGURATION.md#settings-and-local-data) | Validated startup settings and [ranking rows](#ranking-history). Sessions, indexes of published items and executable bindings stay in memory. |
| [Control API](PROTOCOL.md#connection-and-initialization) (planned) | Fixed methods with validated arguments and bounded results. External callers cannot supply a session, selection or binding. |

### Relationships

An `Item` is a [shared `Row` or an `Answer`](PLUGINS.md#view-model). Only rows enter the catalog. A session has at most one current request, which can publish several view snapshots.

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

Use [canonical IDs](CLI.md#command-and-action-ids) for registration, grants and stored references. Only the CLI expands shorthand.

| Type | Example | Meaning |
|---|---|---|
| `PluginId` | `@builtin/app-launcher` | Stable owner, independent of a particular enablement |
| `CommandId` | `@builtin/app-launcher:open` | Plugin ID plus command name |
| `ActionName` | `launch` | Local to the command; canonical ID `@builtin/app-launcher:open:launch` |
| `ItemKey` | (`@builtin/app-launcher:open`, `mac-7f3a…`) | `CommandId` plus opaque item ID |

Two commands may both return `terminal`. A plugin defines the stability of its item IDs. An [installation](plugins/APP-LAUNCHER.md#macos-catalog) keeps its key across restarts and in-place updates; replacement changes its opaque `version`, moving it changes its key. A live answer can reuse an item ID across queries without granting access to any earlier value. The UI uses `ItemKey` only to keep its highlight and scroll position.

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

Grants can change independently. Recheck live policy even for cached results.

## Ownership and lifetimes

| Owner | State it alone changes | Lifetime |
|---|---|---|
| Command registry | Validated registrations and prefix reservations | Resident app, including while hidden |
| Local search catalog | Discoverable command fields, source snapshots, matching data and a separate running-status map | Resident app, including while hidden |
| Linked App Launcher | Installations, watchers, observed running status and rescans | While enabled and authorized |
| File Search picker | One listing and its match state | One view entry, until pop, dismissal, leaving the route, a scope change or revocation |
| Core `Session` | Live view entries (validated view stack), current request, latest snapshot, private bindings and one action slot | `open_session` until close or drop |
| Core operation tracker | Accepted operations, late completions and undelivered outcomes | Until settled and any completion observed, or quit |
| History owner | Frecency, epoch and pending writes | Resident app |
| `dwight-ui` | Per-view presentation and input state (layout, draft, IME, caret, highlight, scroll and focus) | [Defined by the palette](PALETTE.md) |

Owners publish immutable snapshots (`Arc`). Old snapshots live until their last reader exits; retaining one confers no right to publish or execute. Hold no lock across an `await`, plugin call, scan, filesystem check, OS call or SQLite write.

## Command registration

One registry maps each `CommandId` to its owner, discovery fields, prefixes, actions, permissions and any source or handlers. Apply the [SDK registration rules](PLUGINS.md#root-search-strategies) before exposure. Declarations confer no grants.

| Linked command | Contribution | Primary action |
|---|---|---|
| `@builtin/app-launcher:open` | Published installation rows. No query handler or view, so its title is not searchable. | `launch` → internal `LaunchApp(app_id, version)` |
| `@builtin/file-search:search-files` | `fs ` or explicit view, scoped system search | Open the bound result |
| `@builtin/file-search:search-folders` | Explicit folder-only search | Open or browse the selected directory |
| `@builtin/file-search:search-file-contents` | Explicit scoped content search | Open the bound file |

Disable retires the registration. Stop producers, cancel reads, withdraw discovery entries and results, invalidate bindings and cancel uncommitted actions. Keep prefixes reserved even on denial. Reject retired publications and replies; track committed operations to completion. Exercise revocation through a test hook and configuration reload.

## App catalog

App Launcher publishes into the local catalog independently of typing. The core holds only rows needed for matching, display and binding.

1. **Register.** Give the linked producer a private `PublishCatalog` handle scoped to its source and command. The host sets visibility, grants, item and byte limits.
2. **Prepare.** [Watch before scanning](plugins/APP-LAUNCHER.md#catalog-publication). Debounce and coalesce watcher events before starting a rescan. Mark a small catalog dirty on changes during a scan and rescan before publishing. Serialize the final dirty check with publication. Consider incremental reconciliation if churn delays publication or makes scans expensive. Keep one build and the latest pending replacement per source. [Validate the full batch](#when-a-row-changes-meaning) and build matching data (including pre-encoded `Utf32String` haystacks) on a bounded worker.
3. **Publish.** Recheck registration, read grants and latest submission. Atomically swap changed content and matching data, invalidating affected bindings before exposure. On failure retain the last permitted snapshot. Distinguish initial indexing, a successful empty batch and a failed first load.
4. **Withdraw.** On disable or lost read access retire the source and remove its rows and badges immediately. Loss of launch permission alone leaves authorized search available.

**Running status** lives in a separate map from `ItemKey` and version to badge. Join it when publishing a view snapshot. `PublishStatus` updates the map in memory and skips UI snapshot updates while the palette is hidden (zero idle wakeups). A change never rebuilds the catalog or matching data, restarts a search or retires a binding. Drop status for an unknown item or version.

## Sessions and snapshots

`core.open_session()` synchronously constructs a concrete Rust `Session` over ready memory with empty text and no rows. The UI can type and navigate immediately. Dropping the session cancels its reads and uncommitted work.

| Call | Effect |
|---|---|
| `query(ViewRequest { destination, text, filters })` | Retire the previous request and its bindings, then start one with a fresh `RequestStamp`. `destination` names a live view entry. |
| `hold(sequence)` | Freeze automatic changes to the displayed order when the user interacts. |
| `load_more(cursor)` | Append a page under the same stamp with its own read identity. Allow one page read at a time. |
| `preview(selection)` | Read a preview into a separate slot with its own read identity. Never change rows, bindings or the stamp. |
| `recover(control)` | Run one recovery control offered by the current snapshot. |
| `activate(selection)` | [Accept one action](#dispatch) by its `SelectionHandle`. |
| `pop(destination)` | Release a view entry with its reads and picker. |

These calls never wait for I/O, a worker or an adapter. Local catalog matching (within an inline threshold, e.g. ≤ 2,000 rows) and pure bounded arithmetic run synchronous inline by default on `query`, offloading to a bounded worker only above that threshold or if real-Mac [stress profiling](PERFORMANCE.md#scheduling-decisions) breaches budget. Opening a command or folder creates a validated view entry; navigate to it immediately and load its data asynchronously. Returning to an entry repeats its last `ViewRequest` with a fresh stamp and handles. Its picker, if any, is still available.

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
| `Failed` | No usable content, with a [typed error](PROTOCOL.md#action-validation-and-errors) |

Publish each whole immutable snapshot and its private bindings together. Include badges. The UI sees display fields, action labels and opaque handles: one `SelectionHandle` per available action and one for a supported preview.

**Recovery controls stay separate from content.** `Message` remains inert. The host offers controls from the fixed set above and scopes each to its snapshot's request. Retrying a query, Update results and Rescan start a fresh stamp and deadline. Retrying a failed page or preview replaces just that read. Update results searches the current catalog or existing picker again; Rescan replaces the listing. Opening settings or the folder chooser grants nothing.

**Waking the UI.** Signal that a newer snapshot exists and let the UI read `session.snapshot()`. Signals and redraws may coalesce because only the latest value matters. Deliver action settlements through a separate queue that never drops or merges them. Notify the UI separately when a current preview is ready; moving the selection cancels that read immediately, even during the next dwell.

The UI chooses a [supported layout](PALETTE.md#layout-resolution) for the content. Changing layout preserves text and highlight and never issues a query. Miller columns are a directory destination reached by explicit navigation, not another layout for name matches.

### Running a query

Give each attempt a fresh `RequestStamp`, cancellation token and monotonic deadline. Retire old bindings immediately, even while old rows remain on screen. Dedicated views may query with empty text.

In [Root Search](SEARCH.md#routing-a-query), empty input clears results. Route each nonempty committed edit once:

- **Catalog:** filter sources, items and searchable fields by caller scope before matching. Reuse a single `Matcher` instance over `Utf32String` haystacks pre-encoded when building catalog snapshots, score candidates with `fuzzy_match`, cap displayed Root Search catalog rows (e.g., top 50), and compute `fuzzy_indices` only for those top-K displayed rows. Rank locally with permitted snapshots, history and a fixed clock; run synchronously inline within the threshold (e.g., ≤ 2,000 rows) and offload to a bounded worker only above it or if real-Mac stress profiling breaches budget. No plugin receives text.
- **Command:** check registration, prefix approval, scope, availability and minimum length before dispatch. Send the routed argument and bounded data requirements to that command alone. Preserve its order or display its answer directly. A blocked or incomplete route stays exclusive.

Serialize publication with invalidation, checking the stamp, route, registration, policy, deadline and any history epoch used in scoring. Discard obsolete successes and errors. Synchronous inline matching eliminates the artificial local worker race on `term` + `Enter`; for async routes (File Search, I/O views, native plugins, oversized catalogs) and unseen frames, `Enter` without a displayed actionable result requires a [fresh press](PALETTE.md#fast-typing-and-activation).

**Progressive results.** A linked command may publish several snapshots under one stamp with rising sequences. The route still runs once. For filename search:

1. Publish a first state within 50 ms, including queueing: matches so far, or `Loading`. This is not a failure deadline while the listing runs.
2. Add verified late matches automatically, reordering as needed. The listing has its own limits and never publishes by itself.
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

Keep at most one replacement pending per busy sequential provider. An expired read loses publication rights even if it still occupies a [worker](ARCHITECTURE.md#keeping-work-off-the-input-path).

### When a row changes meaning

Apply [SDK validation](PLUGINS.md#view-model) to the whole contribution. Check effect types and target scope. Reject an invalid batch as a unit.

Keep a binding only while the same registration continuously offers the same item, action, shortcut assignment, input contract and exact payload, including any target version. A badge, position change, appended page or unrelated catalog update preserves it. If no payload identifies the work, compare all noncosmetic content.

Withdrawal ends the binding and cancels uncommitted use. Because opaque per-offer `SelectionHandle`s are never reused across withdrawals, withdrawal invalidates old handles naturally without extra value-revival tracking—even if identical values return between redraws. In Root Search, clear an invalidated pin and wait for a fresh search to offer a replacement. Never transfer selection to a neighbor.

## Actions

On keydown the UI calls `session.activate(selection)` with one opaque `SelectionHandle`, taken from the last displayed frame. Never adopt a newer, unseen snapshot to satisfy a key press. If newer state has withdrawn that binding, return `stale_view`. Later, [view-wide actions](PLUGINS.md#view-model) use the same kind of handle without an item.

The core privately binds the handle to the registration, stamp, `ItemKey`, action and exact payload: displayed text for `Copy(text)`, a resolved, scoped resource for `Open(target)` or one installation for internal `LaunchApp(app_id, version)`. Reserve custom `run` for plugin work such as applying a reviewed plan.

### Dispatch

1. **Accept.** Suppress repeats and reject overlap with `busy` before queueing. Require the current stamp and live binding, including continued presence in the source for published rows. Reject stale selections with `stale_view`.
2. **Authorize.** Check declaration, caller scope, [support, grants and availability](ARCHITECTURE.md#operation-availability) before offering an action and again on use. Check `os:apps:read` for discovery and publication, `os:apps:launch` for launch, and [target-specific grants](README.md#permissions) for file operations and Reveal. Queries are read-only.
3. **Reserve.** Serialize acceptance and authorization with invalidation. In that same step reserve the session slot and record the `OperationId`, binding and optional [history ticket](#learn-save-and-clear).
4. **Confirm if required.** Resolve [confirmation](PROTOCOL.md#action-validation-and-errors) for the exact operation before dispatch.
5. **Dispatch.** Send declared effects directly to the typed adapter. Only custom actions call `run`.
6. **Settle.** Release the slot and deliver one settlement per accepted `OperationId` with its originating stamp. Report host errors directly. Dismiss once on clipboard acknowledgement or [OS launch submission](plugins/APP-LAUNCHER.md#launch-handoff) only if the UI still shows that request. A later edit suppresses dismissal without undoing completed work.

Confirmation and adapter work have separate deadlines. An external caller's earlier request deadline caps both.

| Window | Limit | On expiry |
|---|---|---|
| Confirmation | 60 s from the request, including time behind another prompt | `timeout`. Nothing ran. |
| [Adapter](PROTOCOL.md#desktop-adapters) | 2 s from dispatch, including queueing and the target check. It starts after approval. | `timeout` before commit, `outcome_unknown` after |

<a name="commit-exactly-once"></a>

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
2. **Commit in memory.** In one short serialized step, recheck the live request and binding, target check, declaration, grants, confirmation, originating desktop, availability and deadline. Consume a single-use `CommitPermit`. Perform no I/O, `await` or OS call here.
3. **Act immediately.** Release the lock, then call the OS with the checked handle or target. Only the permit holder may mutate. For an independently mutating native handler, commit at dispatch to the child.

- **Invalidation wins:** an edit, navigation, dismissal, request or binding replacement, disable, revocation, cancellation or caller disconnect closes affected open operations before the change is visible. It never waits for a target check. A queued adapter cannot start them.
- **Commit wins:** later invalidation cannot undo the operation. Track its outcome.

**Lean vs. full commit path.** Keep simple non-destructive effects (`Copy`, `LaunchApp`, `Open`) on a lean commit path: verify the live `SelectionHandle`, perform the off-lock target check and run the brief zero-I/O `Open -> Committed` transition immediately before calling the OS. Reserve full two-phase reviewed plans, confirmation prompts and per-entry `CommitPermit` machinery for genuinely destructive or multi-step mutations (File Manager batches, Trash, Rename, Force Quit, Power).

**What this cannot prevent.** Another process can replace a target after the check. Use parent-relative operations on verified handles for file changes where possible, and withhold an operation if its safety depends on a guarantee the OS lacks. Launch, Open, Reveal and Trash may accept only a path or URL. Keep that gap short, compare the reported result with the binding where available and never claim the gap is closed.

Never replay a mutation. Reauthorize subsequent work separately.

| State at the adapter deadline | Report |
|---|---|
| `Open`: successfully closed by the timer | `timeout`. It did not run and can no longer start. |
| Already `Closed` | Preserve the original reason. |
| `Committed`, no reply | `outcome_unknown`. Ignore a later reply, including for history. |

Return [typed errors](PROTOCOL.md#action-validation-and-errors) with display-safe messages: `cancelled` on edit or dismissal, `stale_view` on changed target, `permission_denied` on denial, `ui_unavailable` without the desktop, `unsupported_platform` without support and `launch_failed` when a launch fails before submission or in its completion.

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

## Ranking history

Store [frecency](SEARCH.md#learning-from-selections) as one decaying number per entry, with no list of past launches.

```text
weight(now) = weight × 0.5 ^ (max(0, now − updated_at) / 14 days)
on success:   weight = weight(now) + 1, updated_at = now
bonus       = floor(64 × weight(now) / (weight(now) + 3))
sort by       explicit alias match first;
              then matcher score + bonus, descending;
              then normalized display title (and subtitle for duplicates), ascending;
              then canonical key (CommandId / ItemKey), ascending
```

An explicit alias match means the whole query equals a declared alias after the matcher's normalization. History never outranks it. The 14-day half-life and both bonus constants are *proposed* and calibrated empirically against `nucleo-matcher`'s raw score scale (`16+` per matched character plus consecutive and boundary bonuses). An unseen entry gets `0`, one launch just now adds `16`, and the bonus is capped at `63`. Add it in a widened integer type. Sorting ties by normalized display title (and subtitle for duplicates) before the canonical key avoids pseudo-random `mac-<sha256>` ordering while keeping the final tie-break deterministic. Keep the alias class, score and tie-break keys for [`dwight explain`](SEARCH.md#explaining-a-ranking).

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

1. **Capture a ticket** with the entry key (`ItemKey` or eligible `CommandId`) and current `HistoryEpoch` when a launch is accepted. Only explicit desktop selections while history is enabled can create one.
2. **On `Opened`,** consume the ticket once. [`Opened`](plugins/APP-LAUNCHER.md#launch-handoff) covers a new launch and a verified existing instance. Discard the ticket if history is off or the epoch has changed. Otherwise update memory and publish a new history snapshot for the next search.
3. **Save asynchronously.** Keep one pending batch: a `clear` flag plus the latest complete row per key. Write it in one transaction on the dedicated SQLite worker, deletion first. On failure merge it under any newer batch; a newer `clear` discards the older rows. A crash may lose the last few updates.
4. **Clear** by advancing the epoch immediately, which makes every older ticket, pending load and snapshot invalid. Rerank active searches without history. Replace pending rows with `clear`. Serialize deletion behind any in-flight write on the dedicated SQLite worker. Report success only after the deletion commits and `PRAGMA wal_checkpoint(TRUNCATE)` returns a zero busy flag. On failure keep ranking unpersonalized, keep the flag pending and offer Retry.

On startup, load off the input path and rank without history until ready. Serialize learning with the load so a late load cannot overwrite a new success. Drop rows whose decayed weight is below 0.05 (*proposed*; one launch lasts about 60 days). If the file is corrupt or the schema is unrecognized, leave it untouched, run without history and report it. Allow Clear to recreate it.

Disabling history advances the epoch, cancels pending learning and removes history from active searches. With `history_enabled = false`, skip loads and updates. Existing data remains until explicitly cleared. Clear still works while disabled.

## Invariants to test

Use fake adapters, paused Tokio time and an injected wall clock. No test needs a display.

| # | Invariant | Test |
|---|---|---|
| 1 | Only the current request can publish or activate | Finish attempts 1–5 in every order. Only 5 appears. Select a row from 4: `stale_view`, zero adapter calls. |
| 2 | Withdrawal ends a binding | Replace an app at the same path, remove it, then restore it between redraws. No launch or transferred pin. A fresh search can offer it again. |
| 3 | Refresh preserves completed catalog order | Toggle the running dot and publish a higher-scoring app. Only the dot changes. Keep order, highlight and binding until the next search. |
| 4 | An operation commits at most once | Race commit against edit, close, binding change, revocation and deadline. Exactly one OS call if commit wins, zero otherwise. |
| 5 | Timeouts are honest | Expire while queued: `timeout`, then release the adapter and see zero calls. Expire after commit: `outcome_unknown`, no replay. Approve a prompt at 59 s: the adapter still gets its own deadline. |
| 6 | Late work stays in its session | Close after submission, reopen, then deliver success or failure. The new session receives nothing. A failed or unknown file change reaches the menu bar without its path. |
| 7 | Catalog publication is all or nothing | Install, move and delete during a scan. Fail a rescan, then retry. Readers see the old or the complete new snapshot. |
| 8 | File access stays scoped | Search `fs readme`, revoke the root and deliver a delayed page and preview. No revoked names, counts, actions or contents appear. |
| 9 | Learning happens once, after confirmed success | Deliver `Opened` once, after a clear and after `outcome_unknown`. Only the first changes a weight. Select an app that is already running: a verified success trains, observed focus alone does not. |
| 10 | Clear survives failure and restart | Clear with a launch and a write in flight, fail the first deletion, retry and reopen the file. No rows return. |
| 11 | Ranking is reproducible | Repeat with the same catalog, history and time. Order matches, including ties. A heavily used app never outranks an explicit alias. |
| 12 | The core stays portable | On Linux CI, `cargo tree -p dwight-core` contains no Rune or `dwight-os`. Run core tests without a display server. |
| 13 | Item keys include the owner | Publish identical item IDs from two commands. Match both without calling either plugin. Activate only the selected binding, then disable its owner. The other result survives. |
| 14 | A repeated search gets a fresh stamp | Retry, Update results and return to a view with unchanged text. Deliver the earlier success and timeout. Neither changes the current result. |
| 15 | Prefix ownership survives disable or denial | Disable File Search and try assigning `fs ` to another command. Reject the conflict. Submit `fs abc`: no handler or catalog search runs. Repeat with access denied. |
| 16 | Guidance cannot activate an earlier or future result | Edit `fs ab` to `fs a` and press Enter. The message has no binding. Type `b`; the new result requires a fresh press. Repeat with `2+3`, `2+` and `2+4` when Calculator ships. |
| 17 | Only snapshots and redraws coalesce | Delay rendering across badge updates and two successive settlements. Observe each settlement once. A stale one cannot dismiss the palette. |
| 18 | Late matches appear until the user interacts | Emit the only hit 500 ms after `fs readme`. It appears without an edit, under the same stamp. Move the highlight, then emit a better hit. Order stays fixed and Update results is offered. |
| 19 | Pages and previews stay independent | Hold a row while page two and a slow preview arrive in either order, then fail page three. The row, its binding and the current pages survive. |
| 20 | Target checks never block typing | Stall a target check for 500 ms, then edit. `query` returns immediately, the action reports `cancelled` and no OS call runs. |
| 21 | `Enter` uses what was displayed | Publish a reordered snapshot without drawing it, then press `Enter`. The displayed item is selected. Withdraw it instead: `stale_view`. |
| 22 | Catalog churn does not restart a search | Replace the catalog and toggle running status during matching. Scoring runs once. Removed or replaced apps never appear. |

## Consumer requirements

Add these with their first consumer. Do not reserve fields or variants for unused features.

### Policy, activation and history

- **Caller scope.** The current objective has one caller, the desktop. Add `cli` and `mcp` scopes with those clients. Check declaration, grants, consent and limits before discovery, matching, dispatch and delivery, including caches. On reload retire affected work, results and bindings immediately.
- **CLI.** Fixed control methods resolve their own targets and return data, never palette effects. CLI search may read history; no CLI operation trains it.
- **Activation.** Resolve primary and secondary slots before filtering. Leave a denied shortcut empty. Bind Paste to the desktop target captured on open. Revisit pending Enter only if [measurements](PERFORMANCE.md#benchmark-protocol) show repeated presses remain a problem.
- **Query affinity.** Out of scope. Before adding it, define its formula, cap and decay and include it in Clear.
- **[Explain](SEARCH.md#explaining-a-ranking).** Use the actual scoring pass without querying plugins. The catalog generation labels the permitted snapshot for diagnostics only. It grants no authority.

### Discovery and search contributions

Index titles, aliases and keywords for enabled commands that open a view or collect input, including native manifest metadata without starting a child. A command that only publishes items contributes those items, not its own title. Keep `CommandId` distinct from `ItemKey` even in history. Only eligible apps and non-sensitive static commands can train ranking. Never index query replies, previews or entered text.

Bind a selected command to its live registration. Open its dedicated view or collect inputs locally. A title match supplies neither a query argument nor approval to mutate.

### Example: leaving a file search

`fs abc` sends `abc` only to File Search under stamp 62. Replacing it with `term` retires 62 and searches the catalog under stamp 63. Discard any late rows or errors for 62. No file can appear under the highlight or receive `Enter`.

### Further boundaries

| Consumer | Boundary |
|---|---|
| Native hosting | [Native plugins](PLUGINS.md#host-requirements) follow the same validation after trust approval. Require local approval for each third-party command and prefix before routing private text. |
| Files | [File Search](plugins/FILE-SEARCH.md#system-search-providers) owns tool integration, matching and temporary picker state. The core receives bounded pages in provider order and an optional scoped cursor. Bind each preview attempt to the selection and entry version. Retire affected reads, bindings, previews, cursors and pickers on invalidation. [File Manager](plugins/FILE-MANAGER.md#review-and-apply-changes) binds a reviewed plan and uses one permit per entry. |
| External clients | [MCP](MCP.md#default-access) neither reads nor trains ranking history. Restrict default app matching and output to names and IDs. Enforce peer and headless consent checks for protected data. |
| Desktop utilities | Restrict `PublishCatalog` for Snippets and Quicklinks to desktop-only, opted-in IDs, titles and keywords. Enforce this in the host and withdraw on opt-out. Keep bodies, templates and [GIF media handles](plugins/GIF-PICKER.md#media-and-session-contract) private. |

Add patches, preview chunks or ordered text deltas only when measured copy costs, media size or streaming require them.
