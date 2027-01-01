# File Search

[Plugin specs](README.md) · [Plugin terms](file-search/domain.md) · Planned · `@builtin/file-search` · [Product summary](../SEARCH.md#file-search)

Find the source file that defines `LayoutEngine`. Type `fs LayoutEngine` in Root Search. If the filename gives no clue, choose **Search File Contents**, narrow the search to `~/projects` and inspect the matching code before opening the file.

## What runs where

Think of the filename index as a directory of possible matches. Reading a file, opening it and changing it are separate decisions. A result can outlive the file or the user's permission to access it.

- **`plugins/file-search`** owns the persistent filename index, watcher subscriptions, reconciliation, backend selection, matching, paging and content search. It searches only on an explicit request. Background indexing is independent of palette input.
- **`dwight-core`** indexes the command declarations, checks scope, schedules bounded work and owns navigation, revisions, bindings and action policy. It routes authorized operations through [`dwight-os`](../ARCHITECTURE.md#os-ownership). Its catalog stays the same size as files are added.
- **`dwight-os`** supplies scoped filesystem access, change notifications and optional OS index adapters. Share [directory, selection, preview and mutation services](FILE-MANAGER.md#shared-file-services) with File Manager. Neither plugin needs direct access to the other's state.
- **`dwight-ui`** owns draft text, focus, selection, scrolling and rendering. It calls the [session API](../PROTOCOL.md#session-state-and-streaming) directly. Local adapters handle approved clipboard writes and desktop dialogs.

File Search is planned for [Phase 3](../ROADMAP.md#phase-3-file-navigation-and-previews). It will be the first consumer of the shared file services. File clipboard formats and the Quick Rename input control still need qualification.

## Command registration

Register these [view commands](../PLUGINS.md#root-search-strategies) under `@builtin/file-search`. The core indexes their titles, aliases and keywords. No filenames, snippets, directory counts or preview data enter its catalog.

| Title | Command | When explicitly opened |
|---|---|---|
| Search Files | `search-files` | Find names with `fs:index`. The `fs ` shortcut also starts this command directly. |
| Search File Contents | `search-file-contents` | Open content mode. Require a permitted root, nonempty term and `fs:read` before scanning. |
| Search Folders | `search-folders` | Match indexed directory names only with `fs:index`. Apply the directory filter before limiting. |

`search` can find all three commands without touching the filename index. Highlighting a command never loads a sample of private results. `browse-dir` remains a navigation destination for a selected directory.

```mermaid
sequenceDiagram
    participant UI as Palette
    participant Core as Dwight core
    participant Files as File Search
    participant Index as Selected index
    UI->>Core: Commit search file
    Core-->>UI: Local command titles only
    UI->>Core: Replace with fs readme
    Core->>Files: search-files, readme, scope, limit and deadline
    Files->>Index: Search permitted roots
    Index-->>Files: Candidate names and identities
    Files->>Files: Check scope and rank
    Files-->>Core: Up to 20 versioned rows
    Core-->>UI: File results only if revision and grants still match
    UI->>Core: Enter on a file
    Core->>Files: Execute the bound Open action
    Files->>Core: Request a verified OS open
```

## Find a name or search inside files

1. **Type `fs La` in Root Search.** The core strips `fs `, checks the remaining two-grapheme minimum, grants and availability, then calls only `search-files` with `scope = "root"`, the root layout and remaining budget. Show only that command's page. A blocked prefix never forwards the text elsewhere.
2. **Or select a file command.** On `session.push` the core calls `query` with `scope = "command"` and the resolved layout, normally `preview`. Start with a blank filter unless the user chose an explicit “Search Files for …” action. The plugin returns a complete `View` with stable items, child indicators, action references and optional preview tokens. A newer edit cancels obsolete reads; stale rows cannot run.
3. **Search by name.** With `fs:index`, search one plugin-owned snapshot per authorized root. Apply the [bounded `nucleo` matcher](../SEARCH.md#matching-a-large-catalog) in cancellable batches. Keep content reads and media decoding out of this pass. File selections do not train [catalog ranking](../SEARCH.md#learning-from-selections).
4. **Narrow the results in the dedicated view.** Choose **All**, **Folders**, **Code**, **Documents**, **Images** or **Recent**. A filter change starts a new revision with validated values. For more rows, pass the opaque cursor back through `query`. Restart paging if the query, order, directory generation or caller scope changes. The `fs ` shortcut displays a single bounded page.
5. **Turn on content search** to find `LayoutEngine` inside a differently named file. Require `fs:read` for the scoped `grep-searcher` scan. Stop superseded work and report partial results on timeout. On denial explain the missing permission and keep filename search available. Never start a content scan merely because name matching found nothing.

## Browse a directory

1. **Type `~/` or `/` in File Search**, or switch to `miller`, to enter traversal mode. Require `fs:read` for live directory pages. Resolve paths including symlinks before checking allowed roots and exclusions. A typed absolute path cannot expand scope. For a denied directory or a missing folder, show the problem and let the user edit the path or go back.
2. **From a folder result, focus results and press `→`**, or choose the same action via `Mod+.`. The [layout example](../PALETTE.md#layout-resolution) uses a `PushView` for `browse-dir` with the selected path and `miller`. The host validates the destination, preserves the source query and sends the new snapshot via `session.effects`. Apply edits made during the transition once to the destination, or to the source if it fails.
3. **Navigate [Miller columns](../PALETTE.md#miller).** The plugin supplies parent rows and current entries, with an empty parent at the hierarchy root. Search filters the current column. With results focused, `←` ascends, `→` or `Enter` descends into a folder or opens a leaf. In search, horizontal arrows move the caret. [Vim `l`](../PALETTE.md#vim-navigation) enters a folder but never opens a leaf.
4. **Change the view.** `Mod+L` cycles supported `preview`, `miller`, `list` and `compact` layouts. `session.set_layout` creates a fresh activation and requeries the existing text; retain the selected key when present. `Mod+[` pops a nested view and restores its predecessor's query and layout. A [narrow window](../../design/dwight-ui-design.md#52-responsive-collapse) can hide panes without changing the saved layout.

## Inspect a match

![Changing the selection cancels preview 41. Only ordered chunks from request 42 for the newly selected file can update the preview.](../images/preview-selection.svg)

1. **Move the highlight.** Inline details render immediately. For a lazy preview, wait 25 ms on the same item before `preview.fetch` with session, view, revision and item key. The core resolves the item-bound token for `preview(ctx, token)` and checks `fs:read` before reading contents. When panes collapse, `Space` in results opens Quick Preview; `Space` or `Escape` closes it.
2. **Read the preview.** The UI renders code, Markdown, directory summaries, archive listings or metadata. Negotiate `preview_media` for images and PDFs. Validate type and size before decoding; default to metadata above 16 MiB. Scope decoded caches to caller, item, content version and renderer settings; evict on change, revocation or session end.
3. **Move again.** Immediately stop accepting the old request and cancel unfinished work. Accept ordered `preview.chunk` events only for the current request and selection. On a gap discard incomplete content and refetch only if still selected. If the file vanished, remove stale content and invalidate its actions. Refresh the dedicated view as needed. In Root Search, leave remaining rows in order and wait for an edit or explicit refresh.

## Act on the selected file

Press `Enter`, `Shift+Enter` or choose an action from `Mod+.`. File actions never qualify for [queued Enter](../PALETTE.md#fast-typing-and-activation). `action.execute` identifies the session, view, revision, stable key, item generation and action. The [binding](../PROTOCOL.md#action-validation-and-errors) retains the file identity and resolved location. Reject a replacement at the same path. Recheck identity, scope and [grants](../README.md#permissions) before dispatch and again at the filesystem operation.

| Choice | Behavior after validation |
|---|---|
| Open (`Enter` outside Miller, or on a leaf) | `Open { target }` needs `os:open` and grants for the resolved target. Respect desktop focus handoff. Miller folder descent stays inside Dwight. |
| Reveal (`Shift+Enter`) | Select the entry in Finder or the system file manager with `os:open` and target grants. Where unavailable, offer **Open containing folder** by name and check that folder's scope. |
| Open in File Manager | Desktop only. `open-in-file-manager` hands a [single-use selection](FILE-MANAGER.md#start-here-or-from-file-search) to `@builtin/file-manager:manage-files` via `PushView`. The manager checks its own scope and `fs:read`. Omit this action when disabled. |
| Open With…, Open in Terminal/Editor | Let the user choose a supported destination. Require an authorized open operation for that destination and file. Adapter details remain open; omit unsupported choices. The plugin has no `shell:exec` grant. |
| Copy Path / Copy File | Copy Path sends the resolved path to `CopyText { text }` with `clipboard:write`. Copy File needs a supported file clipboard format, write permission and applicable source grants, including `fs:read` for content reads. Never substitute path text. |
| Quick Rename | Collect one new basename and [plan the rename](FILE-MANAGER.md#review-and-apply-changes). Require `fs:write` and confirmation of both names. Reject collisions without overwriting. On success refresh the directory; on failure leave the original result available if still valid. |
| Move to Trash | Require `fs:trash` and fresh desktop confirmation naming the exact target before `execute`. Focus Cancel first. Cancellation makes no change. Never fall back to permanent deletion. |

Wait for the operation result before returning success or requesting a refresh in `ActionOutcome`. The UI applies only [core-approved effects](../PROTOCOL.md#action-effects-and-navigation). Report `outcome_unknown` for an interrupted mutation whose result cannot be established; ask the user to verify it.

## Persistent filename index

The default `portable` backend works without an OS search service. Use one plugin-owned SQLite cache per approved root under `data/@builtin/file-search/` in [local data](../CONFIGURATION.md#settings-and-local-data). Use opaque filenames and user-only permissions. Never share the ranking database.

| Private data | Purpose |
|---|---|
| Header: schema version, root identity, exclusion rules version, generation, completion marker | Reject an incompatible, incomplete or relocated cache. A root path alone cannot establish identity. |
| Entry: root-relative native path bytes, object identity, type, change version and searchable name | Rebuild the in-memory matcher without a full directory walk. Distinguish hard links by directory entry. Never use a display string as a path. |
| In memory: immutable name snapshot, pending change set, cursor state | Readers retain one generation during replacement. Keep queries, contents, snippets, action handles and previews out of SQLite. |

1. **Start or re-enable.** Obtain a scoped `fs:index` job. Validate the root, exclusions and current OS grants before opening a cache. Subscribe to changes before loading or walking. Load the last complete compatible generation off the input thread. Reconcile changes missed while Dwight was stopped. Until caught up, verify cached candidates against the filesystem before exposing names, counts or actions; skip unverifiable entries.
2. **Build.** With no valid cache, show indexing status. Walk permitted roots with `ignore`, applying exclusions before descent. Never follow a link outside scope. Build a replacement separately, reconcile concurrent changes and commit the complete generation atomically. Disk failure leaves the authorized in-memory index usable; report that the next launch needs a rebuild.
3. **Query.** Both `query` and read-only `invoke` call the same plugin search path. Intersect requested roots with the host's scope before touching a backend. Search normalized names and relative paths in memory. Keep the best `limit` matches, breaking ties by root ID and native relative path. Preserve that order in the returned page. Never run a recursive walk or a full database load for a keystroke.
4. **Return a page.** Carry the job ID and plugin generation with the linked result. Rows include a stable entry key, display fields, opaque target and version. Keep absolute locators inside the scoped file service. For dedicated views and headless reads, bind paging cursors to caller, backend, roots, policy, generations, filter, text and ordering. On invalidation discard the cursor and require a new first-page request. Cancel obsolete jobs between batches.

## Existing OS indexes

Allow an explicit `system` backend for users who already have a desktop index. Use the same query and result contract. In this mode skip the portable database and full walk. Request bounded pages of filename candidates from the selected local service through `dwight-os`.

| Platform | Candidate source | Qualification |
|---|---|---|
| macOS first | Spotlight `MDQuery` | Restrict search scopes to approved directories. Test disabled indexing, excluded volumes and delayed metadata. |
| Linux next | LocalSearch (Tracker) or Baloo | Probe the running service and supported query API independently of Wayland/X11. Test missing services and partial coverage. |
| Windows later | Windows Search | Restrict by folder and test locations outside the indexed set. |

Explain which local service will receive search terms before enabling it. Enable an adapter only if it can restrict requests to allowed roots and metadata. Use structured or safely escaped literal terms. Never send content queries, protected paths outside caller scope or raw query-language expressions. Apply the same exclusions, current permissions and resolved entry checks to each candidate before counting, scoring or returning it.

OS indexes can omit fuzzy matches or lag behind the filesystem. Deduplicate verified candidates by entry identity and apply the same local scorer to the bounded candidate set. Report incomplete coverage and timeouts explicitly. If a service is unavailable, offer a switch to `portable`; never silently broaden scope, start a full scan or present an error as zero matches. Explicit content search remains a separate `fs:read` operation.

## Keep results current

- **Portable:** Consume `notify` events and coalesce changes by entry. On Linux bound `inotify` watches; on `ENOSPC` or budget exhaustion show degraded coverage and reconcile uncovered subtrees on demand or periodically. During a [rebuild](../SEARCH.md#rebuilding-an-index), serve the last permitted generation. On queue overflow discard the incomplete replacement and retry with backoff.
- **System:** Cancel the OS query on supersession or deadline. Discard replies that race cancellation. Invalidate affected results on observed changes; recheck identity at preview and dispatch even without notifications.
- **Both:** Notify the session owner of generation changes without transferring the index. Retire affected jobs, bindings and cursors. File Manager can send scoped invalidations after mutations even when watcher delivery lags. Disabling File Search stops jobs and watchers and withdraws results without disabling File Manager.
- **Revocation:** Immediately remove affected rows and previews, cancel pending actions and deny cache access. Purge revoked root caches and sidecars, retrying failed cleanup before reuse. Rebuild under a new scope after exclusions change. Never rely on a cached grant.

## Terminal and MCP

For roots covered by Dwight's OS consent, require [headless consent](../CONFIGURATION.md#headless-consent) for `protected_files` before exposing even cached filenames, counts or previews. A root grant alone cannot authorize this access.

- **[CLI](../CLI.md#planned-commands):** `dwight files "LayoutEngine" --dir ~/projects --content --limit 20 --json` requests a scoped read. Omit `--content` for names. Index queries require the resident app, even when the terminal has no display. Return validated data on stdout or diagnostics on stderr with nonzero status. `dwight ui open --plugin @builtin/file-search --layout miller --arg ~/projects` explicitly requests a desktop view.
- **[MCP](../MCP.md#default-access), Phase 4:** `dwight_file_search` and `dwight_file_preview` are off by default. Require separate grants and [explicit roots](../CONFIGURATION.md#granting-file-search-to-mcp); content search requires both. Apply scope to counts, paths, preview bodies and follow-up actions. `dwight_search` never queries a file backend, even with those grants. Keep queries, paths and preview bodies out of default logs.
- **Control API:** Keep the three palette commands view-only. Route dedicated file reads through `command.invoke` with separate read-only commands. Require `expose_to_mcp = true` for MCP publication. Never simulate a selection or expose the palette's `preview.fetch` tokens.

Proposed inputs and outputs for those invocations:

| Command | Input | Result |
|---|---|---|
| `@builtin/file-search:search` | Query string, authorized root, `content` boolean (default `false`), bounded positive `limit` and optional opaque cursor | Permitted matches with root-relative paths, file versions and optional next cursor. Return snippets only with content access. |
| `@builtin/file-search:preview` | Authorized root, relative path and file version returned by search | Bounded UTF-8 excerpt and truncation flag, or metadata for unsupported formats. Reject changed versions with `stale_view`. |

Recheck the resolved path, caller scope and grants on every page and preview. A path or version from a prior search grants no authority. Define the exact JSON Schemas and byte limits before enabling either command.

## Performance

Use the [shared benchmark protocol](../PERFORMANCE.md#benchmark-protocol) with a fixed query set. These are proposals; the presentation targets come from the [shared budgets](../PERFORMANCE.md#latency-and-resource-targets).

| Workload | Measurement | Proposed P95 |
|---|---|---|
| 100,000 indexed paths, first page of 20 names | Core receives query → first matching page ready for display, including queueing and policy | < 20 ms |
| Same fixture, dedicated filename search | UI commits edit → first frame presenting a matching filename for that revision | < 50 ms |
| 64 KiB local UTF-8 code file, uncached preview | Stable highlight → first readable frame presented, including 25 ms dwell | < 75 ms |

Use the portable backend for the warm fixture. Repeat during a full rescan with creates, deletes and renames. Compare the replacement to a clean walk. Measure cold indexing, restart from cache, content scans and OS backend coverage and latency separately. The `fs ` shortcut has a 50 ms query deadline including queueing. Measure dedicated view presentation separately.

## Acceptance cases

- Load 100,000 filenames. Search `readme`, `search file`, `fs` and `fs a`, then pause. Zero file queries. Type `fs readme`: one name query, at most 20 matches, zero content reads. Replace with `term` before completion and discard the late page.
- Select each catalog command independently. Verify the starting mode and grants, that **Search Folders** excludes files and that a name miss never starts a content scan.
- Restart with a valid cache after deleting a file and moving another. Verify the first page before rescan completion, then compare reconciled results with a clean walk. Repeat with a corrupt cache, changed root identity and new exclusions.
- Select `system` with a fake index containing duplicates, stale entries and out-of-scope paths. Return only permitted current candidates. Remove the service and verify an explicit error, no automatic walk and no second provider call.
- With only `fs:index`, find a filename, then request its contents. Show the denial without losing the name match. Revoke the root mid-rescan and verify no cached result survives.
- Switch from file A to B after A's fetch begins. Deliver A's last chunk late, then skip a chunk for B. Display no mixed preview and refetch B alone.
- Replace a selected file before confirming trash. Reject the old action. Cancel a fresh confirmation and verify neither file was trashed.
- Grant MCP filename search only under `~/projects`. Reject content search, preview and a symlink escaping that root. Verify `dwight_search` leaks no excluded counts.
- Run the [load and navigation checks](../PERFORMANCE.md#responsiveness-under-load), including 15 ms selection changes. Only the final stable selection starts a lazy preview.
