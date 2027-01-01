# File Search

[Plugin specs](README.md) · Planned · `@builtin/file-search` · [Product summary](../SEARCH.md#file-search)

Find the source file that defines `LayoutEngine`. Type `f LayoutEngine` in Root Search. If the filename gives no clue, open File Search, narrow the search to `~/projects`, turn on content search and inspect the matching code before opening the file.

## What runs where

Think of the filename index as a directory of possible matches. Reading a file, opening it and changing it are separate decisions. A result can outlive the file or the user's permission to access it.

- **`dwight-core`** owns the published index, watcher and rescan workers, caller scope, navigation stack, committed query, layout, result keys and preview content. It runs file operations through [`dwight-os`](../ARCHITECTURE.md#os-ownership).
- **`plugins/file-search`** is an in-process module using the [shared view and action model](../PLUGINS.md#commands-views-and-host-operations). It requests scoped reads through the core’s internal index and file services.
- **`dwight-ui`** owns draft text, focus, selection, scrolling and rendering. It calls the [session API](../PROTOCOL.md#session-state-and-streaming) directly. Local adapters handle approved clipboard writes and desktop dialogs.

File Search is planned for [Phase 3](../ROADMAP.md#phase-3-file-navigation-and-previews). Implement the [shared file services](FILE-MANAGER.md#shared-file-services) here first for scoped directory pages, selections, previews, rename and trash. **Open contracts:** Define indexed and content search requests, file clipboard operations and the Quick Rename input control before shipping.

## Find a name or search inside files

1. **Type `f La` in Root Search.** The UI sends the full committed text with `session.query`. The core strips `f ` and checks the remaining two-grapheme minimum, grants and provider availability. It calls read-only `query` with `scope = "root"`, the root layout and remaining budget. A blocked prefix never forwards the text elsewhere. Ordinary searches can include top files and folders only when live access is enabled and eligible under [Root Search routing](../SEARCH.md#root-search).
2. **Open File Search** from the command catalog or choose a configured “Search Files for …” fallback. On `session.push` the core calls `query` with `scope = "command"` and the resolved layout, normally `preview`. The plugin returns a complete `View` with stable items, child indicators, action references and optional preview tokens. The core merges snapshots into ordered `view.patch` updates. A newer edit cancels obsolete reads; stale rows cannot run.
3. **Search by name.** With `fs:index`, match names against one published generation. Apply the [bounded `nucleo` matcher](../SEARCH.md#matching-a-large-catalog) in cancellable batches. Keep content reads and media decoding out of this pass. File selections do not train [catalog ranking](../SEARCH.md#learning-from-selections).
4. **Narrow the results.** Choose **All**, **Folders**, **Code**, **Documents**, **Images** or **Recent**. A negotiated filter change starts a new revision with validated values. For more rows, pass the opaque cursor back through `query`. Restart paging if the query, order, directory generation or caller scope changes.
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
3. **Move again.** Immediately stop accepting the old request and cancel unfinished work. Accept ordered `preview.chunk` events only for the current request and selection. On a gap discard incomplete content and refetch only if still selected. If the file vanished, remove stale content and refresh the results without opening a neighbor.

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

## Keep results current

- Start with an `ignore`-aware walker and `notify` watchers. Reconcile missed changes by rescanning. On Linux, enforce a bounded `inotify` watch budget; if watch registration hits `ENOSPC` or the budget limit, surface the degraded watch state and fall back to scoped periodic/on-demand rescans for uncovered subtrees rather than failing indexing. Linux needs no desktop indexer. Spotlight `MDQuery` on macOS and Windows Search on Windows may supplement the same scoped index. Apply [exclusions](../CONFIGURATION.md#example-configuration) to every source.
- During the first scan, show progress and let other providers answer. During a [rebuild](../SEARCH.md#rebuilding-an-index), serve the last valid generation under current policy. Reconcile queued changes before atomic publication. On overflow, failure or scope change, discard the replacement and rescan with backoff.
- Drop late results from retired generations and refresh affected views. On revocation immediately remove affected rows and previews, invalidate tokens and cursors and cancel pending actions, even during a scan.

## Terminal and MCP

For roots covered by Dwight's OS consent, require [headless consent](../CONFIGURATION.md#headless-consent) for `protected_files` before exposing even cached filenames, counts or previews. A root grant alone cannot authorize this access.

- **[CLI](../CLI.md#planned-commands):** `dwight files "LayoutEngine" --dir ~/projects --content --limit 20 --json` requests a scoped read. Omit `--content` for names. Index queries require the resident app, even when the terminal has no display. Return validated data on stdout or diagnostics on stderr with nonzero status. `dwight ui open --plugin @builtin/file-search --layout miller --arg ~/projects` explicitly requests a desktop view.
- **[MCP](../MCP.md#default-access), Phase 4:** `dwight_file_search` and `dwight_file_preview` are off by default. Require separate grants and [explicit roots](../CONFIGURATION.md#granting-file-search-to-mcp); content search requires both. Apply scope before fan-out and to counts, paths, preview bodies and follow-up actions, including through `dwight_search`. Keep queries, paths and preview bodies out of default logs.
- **Control API:** Keep `search-files` view-only. Route dedicated file reads through `command.invoke` with separate read-only commands. Require `expose_to_mcp = true` for MCP publication. Never simulate a selection or expose the palette's `preview.fetch` tokens.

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

Repeat during a full rescan with creates, deletes and renames. Compare the published replacement to a clean walk. Measure initial indexing, content scans, cold disk reads and OS action completion separately. Record unobservable presentation as unmeasured.

## Acceptance cases

- With only `fs:index`, find a filename, then request its contents. Show the denial without losing the name match. Revoke the root mid-rescan and verify no cached result survives.
- Switch from file A to B after A's fetch begins. Deliver A's last chunk late, then skip a chunk for B. Display no mixed preview and refetch B alone.
- Replace a selected file before confirming trash. Reject the old action. Cancel a fresh confirmation and verify neither file was trashed.
- Grant MCP filename search only under `~/projects`. Reject content search, preview and a symlink escaping that root. Verify `dwight_search` leaks no excluded counts.
- Run the [load and navigation checks](../PERFORMANCE.md#responsiveness-under-load), including 15 ms selection changes. Only the final stable selection starts a lazy preview.
