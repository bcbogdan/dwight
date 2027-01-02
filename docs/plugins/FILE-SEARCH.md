# File Search

[Plugin specs](README.md) · [Plugin terms](file-search/domain.md) · Planned · `@builtin/file-search` · [Product summary](../SEARCH.md#file-search)

Find the source file that defines `LayoutEngine`. Type `fs LayoutEngine` in Root Search. If the filename gives no clue, choose **Search File Contents**, narrow the search to `~/projects` and inspect the matching code before opening the file.

## What runs where

**Delegate discovery and matching to existing tools.** On macOS, `fd` lists names, Nucleo fuzzy-matches them and ripgrep searches contents. File Search has no Spotlight dependency, custom walker, persistent index or filesystem watchers. A match can outlive the file or the user's permission to access it.

- **`plugins/file-search`** contains the [platform integrations](#system-search-providers). It selects the tool for the requested mode, manages its lifetime and returns bounded pages of verified hits.
- **`dwight-core`** indexes the command declarations, checks scope, schedules bounded work and owns request stamps, private bindings and action policy. It injects scoped services backed by [`dwight-os`](../ARCHITECTURE.md#os-ownership). Its catalog stays the same size as files are added.
- **`dwight-os`** supplies scoped filesystem access for validating hits, browsing one directory, previews and actions. Share [directory, selection, preview and mutation services](FILE-MANAGER.md#shared-file-services) with File Manager.
- **`dwight-ui`** owns draft text, focus, selection, layout, scrolling and rendering. It calls the [Rust session](../PROTOCOL.md#session-state-and-streaming) directly. Local adapters handle approved clipboard writes and desktop dialogs.

[File Search tasks](../implementation/engine-tasks.md#file-search) start with `fd` and ripgrep on macOS. File clipboard formats and the Quick Rename input control still need qualification.

## Command registration

Register these [commands](../PLUGINS.md#root-search-strategies) under `@builtin/file-search`. The core indexes their titles, aliases and keywords. No filenames, snippets, directory counts or preview data enter its catalog.

| Title | Command | When explicitly opened |
|---|---|---|
| Search Files | `search-files` | Find names with `fs:index`. Register `prefix = "fs "` and `min_chars = 2` for the shortcut. |
| Search File Contents | `search-file-contents` | Require a permitted root, nonempty term and `fs:read`. On macOS, run ripgrep only for this explicit mode. |
| Search Folders | `search-folders` | Ask for directory names only with `fs:index`. Verify the type before returning a row. |

`search` can find supported commands without querying the service. Highlighting a command never loads a sample of private results. `browse-dir` remains a navigation destination for a selected directory.

```mermaid
sequenceDiagram
    participant UI as Palette
    participant Core as Dwight core
    participant Files as File Search
    participant Tools as fd + Nucleo (macOS)
    UI->>Core: Commit search file
    Core-->>UI: Local command titles only
    UI->>Core: Replace with fs readme
    Core->>Files: search-files, readme, limit and deadline
    Files->>Tools: Start or reuse scoped listing; match readme
    Tools-->>Files: Ordered candidates
    Files->>Files: Verify scope and entry identity
    Files-->>Core: Up to 20 ordered rows with scoped Open targets
    Core-->>UI: Current snapshot after stamp, source and grant checks
    UI->>Core: Activate the displayed file by identity
    Core->>Core: Revalidate and commit the bound Open at the adapter
```

## Find a name or search inside files

1. **Type `fs La` in Root Search.** Under [prefix routing](../SEARCH.md#routing-a-query), only `search-files` receives `La`. Show one bounded page in provider order.
2. **Or select a file command.** Enter the dedicated view immediately, normally in `preview`. Start with a blank filter unless the user chose an explicit “Search Files for …” action. Load data asynchronously with read-only `query`. Publish one `Rows` snapshot of shared `Row` values with stable keys, child indicators and optional preview references together with their private bindings. Cancel obsolete reads on edit.
3. **Search by name.** With `fs:index`, match filenames only. Request no contents or snippets. File selections do not train [catalog ranking](../SEARCH.md#learning-from-selections).
4. **Narrow the results in the dedicated view.** Offer supported filters from **All**, **Folders**, **Code**, **Documents**, **Images** and **Recent**. Pass filters to the service. Offer another page only with a valid continuation.
5. **Turn on content search** to find `LayoutEngine` inside a differently named file. Require `fs:read`. Explain which tool reads the selected folders and how coverage varies by desktop. If unavailable, keep filename search usable. A name miss never initiates a content query.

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

## System search providers

Keep platform code and dependencies inside `plugins/file-search`. Start with macOS; qualify the other desktops as they ship.

| Desktop | Provider | Integration |
|---|---|---|
| macOS | [`fd`](https://github.com/sharkdp/fd), [Nucleo](https://docs.rs/nucleo/latest/nucleo/) and [ripgrep](https://github.com/BurntSushi/ripgrep) | Stream files and directories into one temporary picker. Reuse it across edits. Run `rg` separately for explicit text searches. |
| GNOME | [LocalSearch](https://gnome.pages.gitlab.gnome.org/localsearch/endpoint.html) | Query the local `org.freedesktop.LocalSearch3` endpoint via TinySPARQL. Restrict results to approved directory descendants. Keep filesystem metadata and full-text requests separate. |
| KDE Plasma | [Baloo](https://api.kde.org/baloo-query.html) | Use `Baloo::Query` with folder scope, specific search fields and a result limit. Check whether content indexing is available. |
| Windows | [Windows Search](https://learn.microsoft.com/en-us/windows/win32/search/-search-sql-folderdepth) | Query the local `SystemIndex` with `SCOPE` restricted to approved file URLs. Select filenames or explicitly request indexed contents. |

On Linux probe the installed services independently of Wayland or X11. Prefer the active desktop's provider. If ambiguous, let the user choose one available service during setup. [Identify the tools and obtain local approval](../CONFIGURATION.md#settings-and-local-data) before use. Never fan out or silently switch providers.

### macOS picker

[Telescope](https://github.com/nvim-telescope/telescope.nvim/blob/1e1bab730218eaf97fce743be3f56e51075928ac/lua/telescope/builtin/__files.lua#L282-L407) separates a one-shot `rg --files` or `fd` job from its sorter. [Snacks](https://github.com/folke/snacks.nvim/blob/b7ad0b6936caf42f8b62602db05b13dcad749783/lua/snacks/picker/source/files.lua#L6-L20) prefers `fd`. [OpenCode](https://github.com/anomalyco/opencode/blob/47172f6fcebd04c282eb96129657e99b3de056f0/packages/core/src/filesystem/search.ts#L230-L245) uses FFF for eligible local repositories and ripgrep with `fuzzysort` elsewhere. Dwight needs arbitrary approved folders, including empty directories. `fd` enumerates both files and folders in one pass. A temporary picker avoids a long-lived repository index and watcher.

1. **Start on demand.** On the first eligible name query, launch one `fd` job over approved local roots. Request regular files and directories (`--type f --type d --print0 --show-errors`). Do not pass the query to `fd`. Parse NUL-delimited native paths, including names with newlines. Keep root and relative entry identity separate from display text.
2. **Reuse while typing.** Feed permitted basenames to Nucleo on bounded workers. Use a literal fuzzy pattern without query operators. Keep the listing scoped to the current view, roots, grants and exclusions. `fs re` → `fs readme` changes the pattern and request stamp without starting another walk. Filter folders before limiting. Use Nucleo's order and verify hits before display.
3. **Bound the work.** Limit tool threads, elapsed listing time, candidate count and retained bytes. Stop ingestion at the first limit. A query may return one limited page while discovery continues. Label partial coverage and offer Refresh. Freeze published Root Search order until the next edit or refresh. Never report a definitive miss from an unfinished listing. Drop the picker and stop its producer on exit from name search, scope change, revocation or dismissal. Explicit refresh starts a new listing.
4. **Search contents separately.** Use `rg --no-config --fixed-strings --files-with-matches --null -- <term> <roots…>` with separate arguments. Return matching paths. Request bounded `--json` match records instead when line context is needed. Stop superseded content jobs and keep only the latest pending request. Distinguish no matches from errors. Discard output beyond the result or byte budget.
5. **Package and constrain the tools.** Ship pinned, signed helpers with the app and include their licenses. Use private, typed operations for these two tools under host policy. The plugin receives no general `shell:exec` grant. Invoke by absolute path with a minimal environment, no shell and no user-supplied flags. Restrict both tools to approved roots, stay on the same filesystem, skip symlinks and hidden entries, disable parent ignore discovery and honor local ignore rules. Apply explicit exclusions during traversal (`fd --exclude`, `rg --glob` with negative patterns). Withhold a mode if its access limits cannot be enforced. On cancellation terminate and reap the child off the input thread.

### Query contract

1. **Scope.** The host supplies authorized roots, exclusions, mode, limit, deadline and cancellation. Intersect requested roots with grants before querying. Use structured parameters or escaped literals, including for `fs 2+2`. If the provider cannot restrict the query to the permitted roots and fields, withhold that mode. Never issue an unrestricted query and filter it afterward.
2. **Verify.** Resolve returned entries through the scoped file service. Check exclusions, type, current identity and grants before counting or displaying anything. Drop duplicates, stale entries and unverifiable hits. Preserve provider order. Never persist hits or rerank them in the core.
3. **Deliver.** Check the current request, registration and policy. Return up to the requested limit. For dedicated views and headless reads, bind any cursor to the provider result set, caller, roots, scope, text, filters and order. When stable continuation is unavailable, label a capped page as limited and offer to narrow the search.
4. **Report coverage.** Describe incomplete listings, unreadable directories and known gaps in system indexes. Distinguish a completed miss from an unavailable tool (`plugin_unavailable`). Offer Retry and setup guidance. Keep explicit directory browsing and previews available under their own grants. Never start a fallback search.

## Keep results current

- Retire a request before cancelling its match or tool job. Discard late replies. Publish partial rows only before the host deadline, with explicit status. Expiry without a usable reply gives `timeout`. A shared `fd` listing has its own bounded lifetime; it cannot publish results by itself.
- Invalidate affected results on observed changes, including changes reported by File Manager. Recheck identity at preview and dispatch even without notifications. Disabling File Search leaves File Manager usable.
- On revocation, provider change or new exclusions, immediately withdraw affected rows, previews, bindings and cursors. Cancel affected reads and uncommitted actions. Discard any affected picker.

## Terminal and MCP

For roots covered by Dwight's OS consent, require mutually verified peers and [headless consent](../CONFIGURATION.md#headless-consent) for `protected_files` before exposing even cached filenames, counts or previews. A root grant alone cannot authorize this access.

- **[CLI](../CLI.md#planned-commands):** `dwight files "LayoutEngine" --dir ~/projects --content --limit 20 --json` requests a scoped read. Omit `--content` for names. File queries require the resident app, even when the terminal has no display. Return validated data on stdout or diagnostics on stderr with nonzero status. `dwight ui open --plugin @builtin/file-search --layout miller --arg ~/projects` explicitly requests a desktop view.
- **[MCP](../MCP.md#default-access):** `dwight_file_search` and `dwight_file_preview` are off by default. Require separate grants and [explicit roots](../CONFIGURATION.md#granting-file-search-to-mcp); content search requires both. Apply scope to counts, paths, preview bodies and follow-up actions. `dwight_search` never queries a file backend, even with those grants. Keep queries, paths and preview bodies out of default logs.
- **Control API:** Keep the three palette commands interactive. Add fixed read-only resident methods for file search and preview as needed. Require explicit MCP exposure for each. Never simulate a selection or expose the palette's private preview references.

Proposed inputs and outputs for those reads:

| Read | Input | Result |
|---|---|---|
| File search | Query string, authorized root, `content` boolean (default `false`), bounded positive `limit` and optional opaque cursor | Permitted matches with root-relative paths, file versions, coverage status and optional next cursor. Return snippets only with content access. |
| File preview | Authorized root, relative path and file version returned by search | Bounded UTF-8 excerpt and truncation flag, or metadata for unsupported formats. Reject changed versions with `stale_view`. |

Recheck the resolved path, caller scope and grants on every page and preview. A path or version from a prior search grants no authority. Validate inputs, outputs and byte limits for each method.

## Performance

Use the [shared benchmark protocol](../PERFORMANCE.md#benchmark-protocol) with a fixed query set. These are proposals; the presentation targets come from the [shared budgets](../PERFORMANCE.md#latency-and-resource-targets).

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Warm picker, up to 20 names | Core receives query → first matching page ready for display, including matching, queueing and verification | < 20 ms |
| Same fixture, dedicated filename search | UI commits edit → first frame presenting a matching filename for that request | < 50 ms |
| 64 KiB local UTF-8 code file, uncached preview | Stable highlight → first readable frame presented, including 25 ms dwell | < 75 ms |

Use disposable roots with known early and late hits. Record OS, tool versions, fixture size and observed coverage. Measure first use separately from subsequent edits, including process startup, first paths, complete listing, matcher time, verification, peak memory and timeouts. The `fs ` shortcut has a 50 ms query deadline including queueing. Count a missing expected hit separately from a fast partial page. Measure `rg` independently.

## Acceptance cases

- Search `readme`, `search file`, `fs` and `fs a`, then pause. Zero file queries. Type `fs readme`: one name query, at most 20 matches, zero content reads. Replace with `term` before completion and discard the late page.
- Select each catalog command independently. Verify its mode and grants, that **Search Folders** excludes files and that a name miss never starts a content query.
- With Spotlight disabled, type `fs re` through `fs readme`. Expect one `fd` launch, fresh matches per edit and no `rg` process. Check empty folders, hidden and excluded paths, ignored files and newline-containing names. Verify limited coverage at the cap and release all resources on dismissal.
- Search contents for `2+2` and a term beginning with `-`. Verify literal matches, no reads under excluded directories and no surviving child after cancellation.
- Inject duplicate, stale and out-of-scope hits. Return only verified entries in provider order. Remove the tool and verify an explicit error and no fallback.
- With only `fs:index`, find a filename, then request its contents. Show the denial without losing the name match. Revoke the root during a query and verify no cached result survives.
- Switch from file A to B after A's read begins. Deliver A late, then replace B's read without changing the selection. Only the latest complete preview of B appears.
- Replace a selected file before confirming trash. Reject the old action. Cancel a fresh confirmation and verify neither file was trashed.
- Grant MCP filename search only under `~/projects`. Reject content search, preview and a symlink escaping that root. Verify `dwight_search` leaks no excluded counts.
- Run the [load and navigation checks](../PERFORMANCE.md#responsiveness-under-load), including 15 ms selection changes. Only the final stable selection starts a lazy preview.
