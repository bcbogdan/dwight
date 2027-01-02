# Core data model

[Dwight docs](README.md) · [Domain glossary](domain.md) · [Product specification](../spec.md) · Planned

Type `term`, select Terminal and press `Enter`. A background scan might replace that installation or find a second copy. **The key identifies the item. The binding fixes what can run.** Only the selected installation may open.

[Boundaries](#data-boundaries) · [Identities](#identities) · [Ownership](#ownership-and-lifetimes) · [Registry](#command-registration) · [Catalog](#app-catalog) · [Sessions](#sessions-and-snapshots) · [Actions](#actions) · [History](#ranking-history) · [Tests](#invariants-to-test) · [Consumers](#consumer-requirements)

The [current objective](ROADMAP.md#current-objective) uses App Launcher publications and explicit File Search queries. Root Search opens in `compact`. Dedicated file views support filtering, paging and lazy previews. Calculator examples illustrate the planned `Answer` variant.

## Data boundaries

`dwight-ui` assembles the [resident app](ARCHITECTURE.md#shared-code-and-native-adapters), injecting plugins and adapters. `dwight-core` depends on `dwight-sdk` for shared types, with no dependency on Rune, `dwight-os` or a particular plugin. Pure `dwight calc` calls the shared evaluator directly.

| Boundary | What crosses it |
|---|---|
| [Linked plugins](PLUGINS.md#sdk-consumers) | Command registrations, shared rows and declared actions. Plugins keep feature state, watchers and private indexes. |
| [Internal services](PLUGINS.md#typed-host-operations) | Scoped catalog publication and typed OS requests and results. Native locators, window handles and Rune objects stay with their adapters. |
| [Local data](CONFIGURATION.md#settings-and-local-data) | Validated startup settings and [ranking rows](#ranking-history). Sessions, indexes of published items and executable bindings stay in memory. |
| [Control API](PROTOCOL.md#connection-and-initialization) (planned) | Fixed methods with validated arguments and bounded results. External callers cannot supply a session, selection or binding. |

### Relationships

An `Item` is a [shared `Row` or an `Answer`](PLUGINS.md#view-model). Only rows enter the catalog. A session holds at most one current search attempt.

```mermaid
erDiagram
    Plugin ||--|{ Registration : owns
    Registration ||--o{ ActionDeclaration : declares
    Registration ||--o| CatalogSource : registers
    CatalogSource ||--o| SourceSnapshot : publishes
    SourceSnapshot o|--o{ Item : contains
    Registration ||--o{ Item : supplies
    Session ||--o| Request : owns
    Request }o--o{ Item : displays
    Request ||--o{ Binding : retains
    Item ||--o{ Binding : offers
    ActionDeclaration ||--o{ Binding : describes
```

Each binding fixes one declared action on a displayed item. An accepted selection creates an operation that can outlive both item and session.

## Identities

Use [canonical IDs](CLI.md#command-and-action-ids) for registration, grants and stored references. Only the CLI expands shorthand.

| Type | Example | Meaning |
|---|---|---|
| `PluginId` | `@builtin/app-launcher` | Stable owner, independent of a particular enablement |
| `CommandId` | `@builtin/app-launcher:open` | Plugin ID plus command name |
| `ActionName` | `launch` | Local to the command; canonical ID `@builtin/app-launcher:open:launch` |
| `ItemKey` | (`@builtin/app-launcher:open`, `mac-7f3a…`) | `CommandId` plus opaque item ID. |

Two commands may both return `terminal`. A plugin defines the stability of its item IDs. An [installation](plugins/APP-LAUNCHER.md#macos-catalog) keeps its key across restarts and in-place updates; replacement changes its opaque `version`, moving it changes its key. A live answer can reuse an item ID across queries without granting access to any earlier value.

Use process-local identities for independent lifetimes. Never reuse a retired identity, persist it or accept it as external authority.

| Identity | What it protects |
|---|---|
| Registration handle | One enablement of a command and its optional publisher. Re-enabling creates new handles. |
| Source snapshot | One accepted replacement from a live source. A reader must still hold the current snapshot to publish search results. |
| `RequestStamp` | One attempt, including a retry or replacement for unchanged text. Fresh across openings, navigation and returns. |
| Binding handle | One uninterrupted offer of an immutable action within that request. A badge can change without retiring it. |
| `OperationId` | One accepted activation through settlement and any later completion. |
| `HistoryEpoch` | Learning and ranking since the last clear or history setting change. |

Grants can change independently. Recheck live policy even for cached results.

## Ownership and lifetimes

| Owner | State it alone changes | Lifetime |
|---|---|---|
| Command registry | Validated registrations and prefix reservations | Resident app, including while hidden |
| Local search catalog | Discoverable command fields, source snapshots and matching data | Resident app, including while hidden |
| Linked App Launcher | Installations, watchers, running status and rescans | While enabled and authorized |
| Core `Session` | Current request, snapshot, private bindings and one action slot | `open_session` until close or drop |
| Core operation tracker | Accepted operations and late launch completions | Until settled and any completion observed, or quit |
| History owner | Frecency and affinity, epoch, pending writes | Resident app |
| `dwight-ui` | Navigation, layout, draft, IME, caret, highlight, scroll and focus | [Defined by the palette](PALETTE.md) |

Owners publish immutable snapshots (`Arc`). Old snapshots live until their last reader exits; retaining one confers no right to publish or execute. Hold no lock across an `await`, plugin call, scan or SQLite write.

## Command registration

One registry maps each `CommandId` to its owner, discovery fields, prefixes, actions, permissions and any source or handlers. Apply the [SDK registration rules](PLUGINS.md#root-search-strategies) before exposure. Declarations confer no grants.

| Linked command | Contribution | Primary action |
|---|---|---|
| `@builtin/app-launcher:open` | Published installation rows; no query handler needed | `launch` → internal `LaunchApp(app_id, version)` |
| `@builtin/file-search:search-files` | `fs ` or explicit view, scoped system search | Open the bound result |
| `@builtin/file-search:search-folders` | Explicit folder-only search | Open or browse the selected directory |
| `@builtin/file-search:search-file-contents` | Explicit scoped content search | Open the bound match |

Disable retires the registration. Stop producers, cancel reads, withdraw discovery entries and results, invalidate bindings and cancel uncommitted actions. Keep prefixes reserved even on denial. Reject retired publications and replies; track committed operations to completion. Exercise revocation through a test hook and configuration reload.

## App catalog

App Launcher publishes into the local catalog independently of typing. The core holds only rows needed for matching, display and binding.

1. **Register.** Give the linked producer a private `PublishCatalog` handle scoped to its source and command. The host sets visibility, grants, item and byte limits.
2. **Prepare.** [Watch before scanning](plugins/APP-LAUNCHER.md#catalog-publication). Mark a small catalog dirty on changes during a scan and rescan before publishing. Serialize the final dirty check with publication. Consider incremental reconciliation if churn delays publication or makes scans expensive. Keep one build and the latest pending replacement per source. [Validate the full batch](#when-a-row-changes-meaning) and build matching data on a bounded worker.
3. **Publish.** Recheck registration, read grants and latest submission. Atomically swap changed content and matching data, invalidating affected bindings before exposure. On failure retain the last permitted snapshot. Distinguish initial indexing, a successful empty batch and a failed first load.
4. **Withdraw.** On disable or lost read access retire the source and remove its rows and badges immediately. Loss of launch permission alone leaves authorized search available.

## Sessions and snapshots

`core.open_session()` synchronously constructs a concrete Rust `Session` over ready memory with empty text and no rows. The UI can type and navigate immediately. Dropping the session cancels its reads and uncommitted work.

Publish the whole immutable snapshot and private binding map together. Each result carries its `RequestStamp` and exactly one of ordered `Rows`, an `Answer` with its actions, or a non-actionable `Message` for guidance, status or errors. Include badges in the snapshot. The UI sees display fields, action labels and opaque selection identities. **Coalesce redraws only.** Deliver every action settlement separately.

The UI reads `session.snapshot()` and chooses a [supported layout](PALETTE.md#layout-resolution). Preserve text and highlight on a presentation change. Request more data only when needed, such as parent rows for Miller columns. On navigation, retire the previous request immediately and load the destination asynchronously.

### Running a query

`session.query(text)` synchronously retires the previous attempt and its bindings, even while old rows remain on screen. Give each attempt a fresh `RequestStamp`, cancellation token and monotonic deadline. Dedicated views may query with empty text.

In [Root Search](SEARCH.md#routing-a-query), empty input clears results. Route each nonempty committed edit once:

- **Catalog:** filter sources, items and searchable fields by caller scope before matching. Rank locally with permitted snapshots, history and a fixed clock. No plugin receives text.
- **Command:** check registration, prefix approval, scope, availability and minimum length before dispatch. Send the routed argument and bounded data requirements to that command alone. Preserve its order or display its answer directly. A blocked or incomplete route stays exclusive.

Root Search accepts one result per attempt. Serialize publication with invalidation, checking the stamp, route, registration, relevant source snapshots, policy, deadline and any history epoch used in scoring. Discard obsolete successes and errors. Failure or expiry ends this search. `Enter` without a current actionable result requires a [fresh press](PALETTE.md#fast-typing-and-activation).

| Change | Session response |
|---|---|
| Catalog replaced during matching | Replace only an affected unfinished catalog attempt. Use a fresh stamp even for identical text, keeping the original deadline. Never restart a triggered command. |
| Catalog replaced after publication | Withdraw revoked rows and changed or missing bindings immediately. Defer additions, replacement actions and reordering to the next edit or explicit refresh. |
| Running status changes | Verify the source snapshot and item. Drop stale updates. Publish a whole replacement snapshot with the new badge and unchanged bindings. |
| History cleared or disabled | Restart unfinished scoring without history and explicitly refresh displayed catalog matches. |

Keep at most one replacement pending per busy sequential provider. An expired read loses publication rights even if it still occupies a [worker](ARCHITECTURE.md#keeping-work-off-the-input-path).

### When a row changes meaning

Apply [SDK validation](PLUGINS.md#view-model) to the whole contribution. Check effect types and target scope. Reject an invalid batch as a unit.

Keep a binding only while the same registration continuously offers the same item, action, shortcut assignment, input contract and exact payload, including any target version. A badge, position change or unrelated catalog update preserves it. If no payload identifies the work, compare all noncosmetic content.

Withdrawal ends the binding and cancels uncommitted use. Even identical values returning between redraws cannot revive it. In Root Search, clear an invalidated pin and wait for a fresh search to offer a replacement. Never transfer selection to a neighbor.

## Actions

On keydown the UI calls `session.activate(selection)` with the displayed `RequestStamp`, `ItemKey`, action name and binding handle. Later, [view-wide actions](PLUGINS.md#view-model) can use a view binding without an `ItemKey`.

The core privately binds the action to the registration and exact payload: displayed text for `Copy(text)`, a resolved, scoped resource for `Open(target)` or one installation for internal `LaunchApp(app_id, version)`. Reserve custom `run` for plugin work such as applying a reviewed plan.

### Dispatch

1. **Accept.** Suppress repeats and reject overlap with `busy` before queueing. Require the current stamp and live binding, including continued presence in the source for published rows. Reject stale selections with `stale_view`.
2. **Authorize.** Check declaration, caller scope, [support, grants and availability](ARCHITECTURE.md#operation-availability) before offering an action and again on use. Check `os:apps:read` for discovery and publication, `os:apps:launch` for launch, and [target-specific grants](README.md#permissions) for file operations and Reveal. Queries are read-only.
3. **Dispatch.** Serialize acceptance and authorization with invalidation. In that same step reserve the session slot and record the `OperationId`, binding, deadline and optional [history ticket](#learn-save-and-clear). Resolve required [confirmation](PROTOCOL.md#action-validation-and-errors) for the exact operation before dispatch. Send declared effects directly to the typed adapter. Only custom actions call `run`.
4. **Settle.** Release the slot and deliver one result per accepted `OperationId` with its originating stamp. Report host errors directly. Dismiss once on clipboard acknowledgement or [OS launch submission](plugins/APP-LAUNCHER.md#launch-handoff) only if the UI still shows that request. A later edit suppresses dismissal without undoing completed work.

### Commit exactly once

An accepted action remains cancellable until commit. Serialize registration, invalidation and the final check and transition for each mutation:

```mermaid
stateDiagram-v2
    [*] --> Open: selection accepted
    Open --> Closed: invalidation, refusal or deadline
    Open --> Committed: consume CommitPermit
    Closed --> [*]: no mutation
    Committed --> [*]: success, failure or outcome_unknown
```

- **Invalidation wins:** an edit, navigation, dismissal, request or binding replacement, disable, revocation, cancellation or caller disconnect closes affected open operations before the change is visible. A queued adapter cannot start them.
- **Commit wins:** immediately before the OS call or write, revalidate the live request and binding where applicable, exact target, declaration, grants, confirmation, originating desktop, availability and deadline. Verify the installation on disk even if the catalog is unchanged. Consume a single-use `CommitPermit` in that same serialized decision. Only the winner may mutate. Release the lock before entering the OS. For an independently mutating native handler, commit at dispatch to the child.

The [adapter deadline](PROTOCOL.md#desktop-adapters) is the earlier of the parent deadline and two seconds including queueing. Never replay a mutation. Reauthorize subsequent work separately.

| State at the deadline | Report |
|---|---|
| `Open`: successfully closed by the timer | `timeout`. It did not run and can no longer start. |
| Already `Closed` | Preserve the original reason. |
| `Committed`, no reply | `outcome_unknown`. Ignore a later reply, including for history. |

Return [typed errors](PROTOCOL.md#action-validation-and-errors) with display-safe messages: `cancelled` on edit or dismissal, `stale_view` on changed target, `permission_denied` on denial, `ui_unavailable` without the desktop, `unsupported_platform` without support and `launch_failed` on definite OS refusal.

Known submission ends the launch deadline. Track completion after dismissal: `Opened` may train ranking, `Failed` becomes a menu-bar notice and `Unobservable` does neither. Focus is independent. A late completion never affects a later session.

### Example: launch during a refresh

`term` shows Terminal version `A`. Its running dot appears. `Enter` still selects `A`. A scan then replaces it with version `B`. Withdraw the binding immediately; `B` cannot be selected until a fresh search.

- **Before commit:** report `stale_view`, including if the bundle changed on disk ahead of the watcher. No OS call.
- **After commit:** track the one launch of `A`. Submission can dismiss the current palette. `Opened` five seconds later can train once without touching a newer palette.

### Example: type while copying

The answer to `= 32% of 540` binds `Copy("172.8")`. Press `Enter`, then type `0`.

- **The edit wins:** the clipboard is untouched and the action reports `cancelled`.
- **Copy wins:** the clipboard receives exactly `172.8`. Another `Enter` before acknowledgement returns `busy`. The newer request keeps the palette open.

## Ranking history

Store [frecency](SEARCH.md#learning-from-selections) as one decaying number per item, with no list of past launches.

```text
weight(now) = weight × 0.5 ^ (max(0, now − updated_at) / 14 days)
on success:   weight = weight(now) + 1, updated_at = now
bonus       = floor(32 × weight(now) / (weight(now) + 3))
sort by       matcher score + bonus, descending; then ItemKey, ascending
```

The 14-day half-life and both bonus constants are *proposed*. An unseen item gets zero, one launch just now adds 8, and the bonus is capped at 31. Add it in a widened integer type. Keep the score and tie-break key for [`dwight explain`](SEARCH.md#explaining-a-ranking).

### Schema

The table below stores frecency. Store [affinity](SEARCH.md#learning-from-selections) separately by item, matched field ID and normalized prefix length. Clear both stores together.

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
2. **On `Opened`,** consume the ticket once. Discard it if history is off or the epoch has changed. Otherwise update memory and publish a new history snapshot for the next search.
3. **Save asynchronously.** Keep one pending batch: a `clear` flag plus the latest complete row per key. Write it in one transaction, deletion first. On failure merge it under any newer batch; a newer `clear` discards the older rows. A crash may lose the last few updates.
4. **Clear** by advancing the epoch immediately, which makes every older ticket, pending load and snapshot invalid. Rerank active searches without history. Replace pending rows with `clear`. Serialize deletion behind any in-flight write. Report success only after the deletion commits and `wal_checkpoint(TRUNCATE)` returns a zero busy flag. On failure keep ranking unpersonalized, keep the flag pending and offer Retry.

On startup, load off the input path and rank without history until ready. Serialize learning with the load so a late load cannot overwrite a new success. Drop rows whose decayed weight is below 0.05 (*proposed*; one launch lasts about 60 days). If the file is corrupt or the schema is unrecognized, leave it untouched, run without history and report it. Allow Clear to recreate it.

Disabling history advances the epoch, cancels pending learning and removes history from active searches. With `history_enabled = false`, skip loads and updates. Existing data remains until explicitly cleared. Clear still works while disabled.

## Invariants to test

Use fake adapters, paused Tokio time and an injected wall clock. No test needs a display.

| # | Invariant | Test |
|---|---|---|
| 1 | Only the current request can publish or activate | Finish attempts 1–5 in every order. Only 5 appears. Select a row from 4: `stale_view`, zero adapter calls. |
| 2 | Withdrawal ends a binding | Replace an app at the same path, remove it, then restore it between redraws. No launch or transferred pin. A fresh search can offer it again. |
| 3 | Background changes preserve Root Search order | Toggle the running dot and publish a higher-scoring app. Only the dot changes. Keep order, highlight and binding until the next search. |
| 4 | An operation commits at most once | Race commit against edit, close, binding change, revocation and deadline. Exactly one OS call if commit wins, zero otherwise. |
| 5 | Timeouts are honest | Expire while queued: `timeout`, then release the adapter and see zero calls. Expire after commit: `outcome_unknown`, no replay. |
| 6 | Late work stays in its session | Close after submission, reopen, then deliver success or failure. The new session receives nothing. |
| 7 | Catalog publication is all or nothing | Install, move and delete during a scan. Fail a rescan, then retry. Readers see the old or the complete new snapshot. |
| 8 | File access stays scoped | Search `fs readme`, revoke the root and deliver a delayed page and preview. No revoked names, counts, actions or contents appear. |
| 9 | Learning happens once, after confirmed success | Deliver `Opened` once, after a clear and after `outcome_unknown`. Only the first changes a weight. |
| 10 | Clear survives failure and restart | Clear with a launch and a write in flight, fail the first deletion, retry and reopen the file. No rows return. |
| 11 | Ranking is reproducible | Repeat with the same catalog, history and time. Order matches, including ties. |
| 12 | The core stays portable | On Linux CI, `cargo tree -p dwight-core` contains no Rune or `dwight-os`. Run core tests without a display server. |
| 13 | Item keys include the owner | Publish identical item IDs from two commands. Match both without calling either plugin. Activate only the selected binding, then disable its owner. The other result survives. |
| 14 | Replacement gets a fresh stamp | Replace an unfinished search for unchanged text. Deliver the original success and timeout. Neither changes the current result. |
| 16 | Prefix ownership survives disable or denial | Disable File Search and try assigning `fs ` to another command. Reject the conflict. Submit `fs abc`: no handler or catalog search runs. Repeat with access denied. |
| 17 | Guidance cannot activate an earlier or future result | Edit `fs ab` to `fs a` and press Enter. The message has no binding. Type `b`; the new result requires a fresh press. |
| 17 | Guidance cannot activate an earlier or future answer | Edit `2+3` to `2+` and press Enter. The message has no binding. Type `4`; the new answer requires a fresh press. |
| 18 | Only redraws coalesce | Delay rendering across badge updates and two successive settlements. Observe each settlement once. A stale one cannot dismiss the palette. |

## Consumer requirements

Add these with their first consumer. Do not reserve fields or variants for unused features.

### Policy, activation and history

- **Caller scope.** Check declaration, grants, consent and limits before discovery, matching, dispatch and delivery, including caches. On reload retire affected work, results and bindings immediately.
- **CLI.** Fixed control methods resolve their own targets and return data, never palette effects. CLI search may read history; no CLI operation trains it.
- **Activation.** Resolve primary and secondary slots before filtering. Leave a denied shortcut empty. Bind Paste to the desktop target captured on open. Revisit pending Enter only if [measurements](PERFORMANCE.md#benchmark-protocol) show repeated presses remain a problem.
- **Affinity.** Key a second table by item, matched field ID and normalized prefix length. Invalidate on field change. Clear both stores together.
- **[Explain](SEARCH.md#explaining-a-ranking).** Use the actual scoring pass without querying plugins. The catalog generation labels the permitted snapshot for diagnostics only. It grants no authority.

### Discovery and search contributions

Index enabled command titles, aliases and keywords locally, including native manifest metadata without starting a child. Keep `CommandId` distinct from `ItemKey` even in history. Only eligible apps and non-sensitive static commands can train ranking. Never index query replies, previews or entered text.

Bind a selected command to its live registration. Open its dedicated view or collect inputs locally. A title match supplies neither a query argument nor approval to mutate.

### Example: leaving a file search

`fs abc` sends `abc` only to File Search under stamp 62. Replacing it with `term` retires 62 and searches the catalog under stamp 63. Discard any late rows or errors for 62. No file can appear under the highlight or receive `Enter`.

### Further boundaries

| Consumer | Boundary |
|---|---|
| Native hosting | [Native plugins](PLUGINS.md#host-requirements) follow the same validation after trust approval. Require local approval for each third-party command and prefix before routing private text. |
| Files | [File Search](plugins/FILE-SEARCH.md#system-search-providers) owns tool selection and temporary picker state. The core receives a bounded page in provider order and an optional scoped cursor. Bind each preview attempt to the selection and entry version. Retire affected reads, bindings, previews and cursors on invalidation. [File Manager](plugins/FILE-MANAGER.md#review-and-apply-changes) binds a reviewed plan and uses one permit per entry. |
| External clients | [MCP](MCP.md#default-access) neither reads nor trains ranking history. Restrict default app matching and output to names and IDs. Enforce peer and headless consent checks for protected data. |
| Desktop utilities | Restrict `PublishCatalog` for Snippets and Quicklinks to desktop-only, opted-in IDs, titles and keywords. Enforce this in the host and withdraw on opt-out. Keep bodies, templates and [GIF media handles](plugins/GIF-PICKER.md#media-and-session-contract) private. |

Add patches, preview chunks or ordered text deltas only when measured copy costs, media size or streaming require them.
