# File Search

[Plugin specs](README.md) · [Plugin terms](file-search/domain.md) · Planned · `@builtin/file-search` · [Product summary](../SEARCH.md#file-search)

Find the source file that defines `LayoutEngine`. Type `fs LayoutEngine` in Root Search. If the filename gives no clue, choose **Search File Contents**, narrow the search to `~/projects` and inspect the matching code before opening the file.

## What runs where

Think of the filename index as a directory of possible matches. Reading a file, opening it and changing it are separate decisions. A result can outlive the file or the user's permission to access it.

- **`plugins/file-search`** owns the persistent filename index, watcher subscriptions, reconciliation, backend selection, matching, paging and content search. It searches only on an explicit request. Background indexing is independent of palette input.
- **`dwight-core`** indexes the command declarations, checks scope, schedules bounded work and owns request stamps, private bindings and action policy. It injects scoped services backed by [`dwight-os`](../ARCHITECTURE.md#os-ownership). Its catalog stays the same size as files are added.
- **`dwight-os`** supplies scoped filesystem access, change notifications and optional OS index adapters. Share [directory, selection, preview and mutation services](FILE-MANAGER.md#shared-file-services) with File Manager. Neither plugin needs direct access to the other's state.
- **`dwight-ui`** owns draft text, focus, selection, layout, scrolling and rendering. It calls the [Rust session](../PROTOCOL.md#session-state-and-streaming) directly. Local adapters handle approved clipboard writes and desktop dialogs.

File Search is planned for [Phase 3](../ROADMAP.md#phase-3-file-navigation-and-previews). It will be the first consumer of the shared file services. File clipboard formats and the Quick Rename input control still need qualification.

## Command registration

Register these [commands](../PLUGINS.md#root-search-strategies) under `@builtin/file-search`. The core indexes their titles, aliases and keywords. No filenames, snippets, directory counts or preview data enter its catalog.

| Title | Command | When explicitly opened |
|---|---|---|
| Search Files | `search-files` | Find names with `fs:index`. Register `prefix = "fs "` and `min_chars = 2` for the shortcut. |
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
    Core->>Files: search-files, readme, limit and deadline
    Files->>Index: Search permitted roots
    Index-->>Files: Candidate names and identities
    Files->>Files: Check scope and rank
    Files-->>Core: Up to 20 ordered rows with scoped Open targets
    Core-->>UI: Current snapshot after stamp, source and grant checks
    UI->>Core: Activate the displayed file by identity
    Core->>Core: Revalidate and commit the bound Open at the adapter
```

## Find a name or search inside files

1. **Type `fs La` in Root Search.** Under [prefix routing](../SEARCH.md#routing-a-query), only `search-files` receives `La`. Show one bounded page in provider order.
2. **Or select a file command.** Enter the dedicated view immediately, normally in `preview`. Start with a blank filter unless the user chose an explicit “Search Files for …” action. Load data asynchronously with read-only `query`. Publish one `Rows` snapshot of shared `Row` values with stable keys, child indicators and optional preview references together with their private bindings. Cancel obsolete reads on edit.
3. **Search by name.** With `fs:index`, search one plugin-owned snapshot per authorized root. Use [`nucleo-matcher`](../SEARCH.md#matching-a-large-catalog) in cancellable batches. Keep content reads and media decoding out of this pass. File selections do not train [catalog ranking](../SEARCH.md#learning-from-selections).
4. **Narrow the results in the dedicated view.** Choose **All**, **Folders**, **Code**, **Documents**, **Images** or **Recent**. Call `Session::query` with validated filters or the opaque cursor for more rows. Restart paging if the query, order, directory generation or caller scope changes.
5. **Turn on content search** to find `LayoutEngine` inside a differently named file. Require `fs:read` for the scoped `grep-searcher` scan. Stop superseded work and report partial results on timeout. On denial explain the missing permission and keep filename search available. Never start a content scan merely because name matching found nothing.

## Browse a directory

1. **Type `~/` or `/` in File Search**, or switch to `miller`, to enter traversal mode. Require `fs:read` for live directory pages. Resolve paths including symlinks before checking allowed roots and exclusions. A typed absolute path cannot expand scope. For a denied directory or a missing folder, show the problem and let the user edit the path or go back.
2. **From a folder result, focus results and press `→`**, or choose the same action via `Mod+.`. Validate the bound folder, preserve the source query and enter `browse-dir` locally in [Miller layout](../PALETTE.md#layout-resolution). Load the authorized directory asynchronously. Accept edits here immediately; on read failure offer Retry or Back.
3. **Navigate [Miller columns](../PALETTE.md#miller).** The plugin supplies parent rows and current entries, with an empty parent at the hierarchy root. Search filters the current column. With results focused, `←` ascends, `→` or `Enter` descends into a folder or opens a leaf. In search, horizontal arrows move the caret. [Vim `l`](../PALETTE.md#vim-navigation) enters a folder but never opens a leaf.
4. **Change the view.** `Mod+L` cycles supported `preview`, `miller`, `list` and `compact` layouts locally. Preserve text and the selected key where present. Request only missing data, such as hierarchy and parent rows for Miller. `Mod+[` pops a nested view and restores its predecessor's query and layout. A [narrow window](../../design/dwight-ui-design.md#52-responsive-collapse) can hide panes without changing the saved layout.

## Inspect a match

![Changing the selection cancels preview 41. Only the result of request 42 for the newly selected file can update the preview.](../images/preview-selection.svg)

1. **Move the highlight.** Inline details render immediately. For a lazy preview, wait 25 ms on the same item before requesting `preview` for that selection. The host resolves the private entry reference and checks `fs:read` before reading contents. When panes collapse, `Space` in results opens Quick Preview; `Space` or `Escape` closes it.
2. **Read the preview.** Return one bounded preview: code, Markdown, directory summary, archive listing, supported image or PDF rendering, or metadata. Validate type and size before decoding; default to metadata above 16 MiB. Scope decoded caches to caller, item, content version and renderer settings; recheck access on reuse and evict on change, revocation or session end.
3. **Move again.** Cancel unfinished work. Accept a complete preview only for the current request, selection, version and grants. If the file vanished, remove stale content and invalidate its actions. Refresh the dedicated view as needed. In Root Search, leave remaining rows in order and wait for an edit or explicit refresh.

## Act on the selected file

Press `Enter`, `Shift+Enter` or choose an action from `Mod+.`. Require a [fresh press](../PALETTE.md#fast-typing-and-activation) once results arrive. `Session::activate` selects the displayed action by identity. Its private [binding](../PROTOCOL.md#action-validation-and-errors) retains the exact entry, version and resolved location. Reject a replacement at the same path. Recheck identity, scope and [grants](../README.md#permissions) before dispatch and again at the filesystem operation.

| Choice | Behavior after validation |
|---|---|
| Open (`Enter` outside Miller, or on a leaf) | Bind `Open(target)` directly. Require `os:open` and grants for the resolved target. Respect desktop focus handoff. Miller folder descent stays inside Dwight. |
| Reveal (`Shift+Enter`) | Select the entry in Finder or the system file manager with `os:open` and target grants. Where unavailable, offer **Open containing folder** by name and check that folder's scope. |
| Open in File Manager | Desktop only. `open-in-file-manager` hands a [single-use selection](FILE-MANAGER.md#start-here-or-from-file-search) to `@builtin/file-manager:manage-files`. The manager checks its own scope and `fs:read`. Omit this action when disabled. |
| Open With…, Open in Terminal/Editor | Let the user choose a supported destination. Require an authorized open operation for that destination and file. Adapter details remain open; omit unsupported choices. The plugin has no `shell:exec` grant. |
| Copy Path / Copy File | Bind `Copy(text)` to the displayed, resolved path with `clipboard:write`. Offer Copy Path only when the path is representable as text. Copy File needs a supported file clipboard format, write permission and applicable source grants, including `fs:read` for content reads. Never substitute path text. |
| Quick Rename | Collect one new basename and [plan the rename](FILE-MANAGER.md#review-and-apply-changes). Require `fs:write` and confirmation of both names. Reject collisions without overwriting. On success refresh the directory; on failure leave the original result available if still valid. |
| Move to Trash | Require `fs:trash` and fresh desktop confirmation naming the exact target before `run` applies the reviewed plan. Focus Cancel first. Cancellation makes no change. Never fall back to permanent deletion. |

Use the [commit checks](../CORE-DATA-MODEL.md#commit-exactly-once) for each mutation. Wait for acknowledgement before reporting success or refreshing. The UI applies [approved effects](../PROTOCOL.md#action-effects-and-navigation) only to the current view. Report `outcome_unknown` for an interrupted mutation whose result cannot be established; ask the user to verify it and never replay it.

## Persistent filename index

The default `portable` backend works without an OS search service. Use one plugin-owned SQLite cache per approved root under `data/@builtin/file-search/` in [local data](../CONFIGURATION.md#settings-and-local-data). Use opaque filenames and user-only permissions. Never share the ranking database.

| Private data | Purpose |
|---|---|
| Header: schema version, root identity, exclusion rules version, generation, completion marker | Reject an incompatible, incomplete or relocated cache. A root path alone cannot establish identity. |
| Entry: root-relative native path bytes, object identity, type, change version and searchable name | Rebuild the in-memory matcher without a full directory walk. Distinguish hard links by directory entry. Never use a display string as a path. |
| In memory: immutable name snapshot, pending change set, cursor state | Readers retain one generation during replacement. Keep queries, contents, snippets, action handles and previews out of SQLite. |

1. **Start or re-enable.** Obtain a scoped `fs:index` job. Validate the root, exclusions and current OS grants before opening a cache. Subscribe to changes before loading or walking. Load the last complete compatible generation off the input thread. Reconcile changes missed while Dwight was stopped. Until caught up, verify cached candidates against the filesystem before exposing names, counts or actions; skip unverifiable entries.
2. **Build.** With no valid cache, show indexing status. Walk permitted roots with `ignore`, applying exclusions before descent. Never follow a link outside scope. Build a replacement separately, reconcile concurrent changes and commit the complete generation atomically. Disk failure leaves the authorized in-memory index usable; report that the next launch needs a rebuild.
3. **Query.** Palette and headless reads share the plugin search path. Intersect requested roots with the host's scope before touching a backend. Search normalized names and relative paths in memory. Keep the best `limit` matches, breaking ties by root ID and native relative path. Preserve that order in the returned page. Never run a recursive walk or a full database load for a keystroke.
4. **Return a page.** Give each attempt a fresh `RequestStamp`, even a replacement with unchanged text. Check the stamp, live registration, source snapshot and caller scope before delivery. Keep absolute locators inside the scoped file service. For dedicated views and headless reads, bind paging cursors to caller, backend, roots, policy, generations, filter, text and ordering. On invalidation discard the cursor and require a new first-page request. Cancel obsolete jobs between batches.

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

- **Portable:** Coalesce `notify` events by entry in a bounded queue. On Linux bound `inotify` watches; on `ENOSPC` or budget exhaustion show degraded coverage and reconcile uncovered subtrees on demand or periodically. During a [rebuild](../SEARCH.md#rebuilding-an-index), serve the last permitted generation. On queue overflow discard the incomplete replacement and retry with backoff.
- **System:** Cancel the OS query on supersession or deadline. Discard replies that race cancellation. Invalidate affected results on observed changes; recheck identity at preview and dispatch even without notifications.
- **Both:** Notify the session owner of generation changes without transferring the index. Retire affected jobs, bindings and cursors. File Manager can send scoped invalidations after mutations even when watcher delivery lags. Disabling File Search stops jobs and watchers and withdraws results without disabling File Manager.
- **Revocation:** Immediately remove affected rows and previews, cancel pending actions and deny cache access. Purge revoked root caches and sidecars, retrying failed cleanup before reuse. Rebuild under a new scope after exclusions change. Never rely on a cached grant.

## Terminal and MCP

For roots covered by Dwight's OS consent, require mutually verified peers and [headless consent](../CONFIGURATION.md#headless-consent) for `protected_files` before exposing even cached filenames, counts or previews. A root grant alone cannot authorize this access.

- **[CLI](../CLI.md#planned-commands):** `dwight files "LayoutEngine" --dir ~/projects --content --limit 20 --json` requests a scoped read. Omit `--content` for names. Index queries require the resident app, even when the terminal has no display. Return validated data on stdout or diagnostics on stderr with nonzero status. `dwight ui open --plugin @builtin/file-search --layout miller --arg ~/projects` explicitly requests a desktop view.
- **[MCP](../MCP.md#default-access), Phase 4:** `dwight_file_search` and `dwight_file_preview` are off by default. Require separate grants and [explicit roots](../CONFIGURATION.md#granting-file-search-to-mcp); content search requires both. Apply scope to counts, paths, preview bodies and follow-up actions. `dwight_search` never queries a file backend, even with those grants. Keep queries, paths and preview bodies out of default logs.
- **Control API:** Keep the three palette commands interactive. Add fixed read-only resident methods for file search and preview as needed. Require explicit MCP exposure for each. Never simulate a selection or expose the palette's private preview references.

Proposed inputs and outputs for those reads:

| Read | Input | Result |
|---|---|---|
| File search | Query string, authorized root, `content` boolean (default `false`), bounded positive `limit` and optional opaque cursor | Permitted matches with root-relative paths, file versions and optional next cursor. Return snippets only with content access. |
| File preview | Authorized root, relative path and file version returned by search | Bounded UTF-8 excerpt and truncation flag, or metadata for unsupported formats. Reject changed versions with `stale_view`. |

Recheck the resolved path, caller scope and grants on every page and preview. A path or version from a prior search grants no authority. Validate inputs, outputs and byte limits for each method.

## Performance

Use the [shared benchmark protocol](../PERFORMANCE.md#benchmark-protocol) with a fixed query set. These are proposals; the presentation targets come from the [shared budgets](../PERFORMANCE.md#latency-and-resource-targets).

| Workload | Measurement | Proposed P95 |
|---|---|---|
| 100,000 indexed paths, first page of 20 names | Core receives query → first matching page ready for display, including queueing and policy | < 20 ms |
| Same fixture, dedicated filename search | UI commits edit → first frame presenting a matching filename for that request | < 50 ms |
| 64 KiB local UTF-8 code file, uncached preview | Stable highlight → first readable frame presented, including 25 ms dwell | < 75 ms |

Use the portable backend for the warm fixture. Repeat during a full rescan with creates, deletes and renames. Compare the replacement to a clean walk. Measure cold indexing, restart from cache, content scans and OS backend coverage and latency separately. The `fs ` shortcut has a 50 ms query deadline including queueing. Measure dedicated view presentation separately.

## Acceptance cases

- Load 100,000 filenames. Search `readme`, `search file`, `fs` and `fs a`, then pause. Zero file queries. Type `fs readme`: one name query, at most 20 matches, zero content reads. Replace with `term` before completion and discard the late page.
- Select each catalog command independently. Verify the starting mode and grants, that **Search Folders** excludes files and that a name miss never starts a content scan.
- Restart with a valid cache after deleting a file and moving another. Verify the first page before rescan completion, then compare reconciled results with a clean walk. Repeat with a corrupt cache, changed root identity and new exclusions.
- Select `system` with a fake index containing duplicates, stale entries and out-of-scope paths. Return only permitted current candidates. Remove the service and verify an explicit error, no automatic walk and no second provider call.
- With only `fs:index`, find a filename, then request its contents. Show the denial without losing the name match. Revoke the root mid-rescan and verify no cached result survives.
- Switch from file A to B after A's read begins. Deliver A late, then replace B's read without changing the selection. Only the latest complete preview of B appears.
- Replace a selected file before confirming trash. Reject the old action. Cancel a fresh confirmation and verify neither file was trashed.
- Grant MCP filename search only under `~/projects`. Reject content search, preview and a symlink escaping that root. Verify `dwight_search` leaks no excluded counts.
- Run the [load and navigation checks](../PERFORMANCE.md#responsiveness-under-load), including 15 ms selection changes. Only the final stable selection starts a lazy preview.
