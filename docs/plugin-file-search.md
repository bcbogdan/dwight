# File Search

[Dwight docs](README.md) · [Plugin SDK](plugins.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Planned · `@builtin/file-search`

File Search finds files and folders by name, searches file contents when you ask and browses directories. This page covers its commands, search tools, previews, file actions and headless reads.

Find the source file that defines `LayoutEngine`. Type `fs LayoutEngine` in Root Search. If the filename gives no clue, choose **Search File Contents**, narrow the search to `~/projects` and inspect the matching code before opening the file.

| At a glance | |
|---|---|
| Source | `plugins/file-search` |
| Layouts | `compact` for `fs ` in Root Search. Dedicated search: `preview` (default), `list`, `compact`. Directory browsing: `miller`, `list`. |
| Capabilities | `fs:index`, `fs:read`, `fs:write`, `fs:trash`, `os:open`, `clipboard:write` |
| [Filters](../design/dwight-ui-design.md#44-badges-and-filters) | All, Folders, Code, Documents, Images, where supported |
| [Actions](#act-on-the-selected-file) | Open (`Enter`, or enter a folder in `miller`), Reveal in file manager (`Shift+Enter`), Open in File Manager, Open With…, Open in Terminal/Editor, Copy Path, Copy File, Quick Rename, Move to Trash, cycle layouts (`Mod+L`) |
| [CLI](#terminal-and-mcp) | `dwight files <query> [--content] [--dir <path>] --json` |
| [MCP](#terminal-and-mcp) | `dwight_file_search`, `dwight_file_preview` |

## What runs where

**Delegate discovery and matching to existing tools.** On macOS, `fd` lists names, Nucleo fuzzy-matches them and ripgrep searches contents. File Search has no Spotlight dependency, custom walker, persistent index or filesystem watchers. A match can outlive the file or the user's permission to access it.

- **`plugins/file-search`** contains the [platform integrations](#system-search-providers). It selects the tool for the requested mode, manages its lifetime and returns bounded pages of verified hits.
- **`dwight-core`** indexes the command declarations, checks scope, schedules bounded work and owns request stamps, private bindings and action policy. It injects scoped services backed by [`dwight-os`](architecture.md#os-ownership). Its catalog stays the same size as files are added.
- **`dwight-os`** implements private `ListNames` and `SearchContents` operations for scoped helper launch, cancellation and cleanup. Share [directory, selection, preview and mutation services](plugin-file-manager.md#shared-file-services) with File Manager.
- **`dwight-ui`** owns draft text, focus, selection, layout, scrolling and rendering. It calls the [Rust session](core.md#sessions-and-snapshots) directly. Local adapters handle approved clipboard writes and desktop dialogs.

[File Search tasks](implementation/engine-tasks.md#file-search) start with `fd` and ripgrep on macOS. File clipboard formats and the Quick Rename input control still need qualification.

## Command registration

Register these [commands](plugins.md#command-registration) under `@builtin/file-search`. The core indexes their titles, aliases and keywords. No filenames, snippets, directory counts or preview data enter its catalog.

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
    Core->>Files: search-files, readme, limit and scope
    Core-->>UI: Loading if still listing at 50 ms
    Files->>Tools: Start or reuse scoped listing; match readme
    Tools-->>Files: Ordered candidates
    Files->>Files: Verify top-K scope and entry identity
    loop While current and before navigation
        Files-->>Core: Up to 20 verified rows with scoped Open targets
        Core-->>UI: Newer snapshot for the same request
    end
    UI->>Core: Activate the displayed Open handle
    Core->>Core: Revalidate and commit the bound Open at the adapter
```

## Find a name or search inside files

1. **Type `fs La` in Root Search.** Under [prefix routing](search.md#routing-a-query), only `search-files` receives `La`. Keep the compact layout, include each parent folder and offer `Space` for Quick Preview with results focused. Show up to 20 verified matches.
2. **Or select a file command.** Enter its dedicated view immediately, normally in `preview`. Start with a blank filter unless the user chose “Search Files for …”. Each `Rows` snapshot carries stable keys, child indicators and optional preview references. Publish bindings atomically with the snapshot.
3. **Search by name.** With `fs:index`, match names and relative paths without reading file contents. File selections do not train [catalog ranking](search.md#learning-from-selections).
4. **Narrow the results in the dedicated view.** Offer supported filters from **All**, **Folders**, **Code**, **Documents** and **Images**. Defer **Recent** until a provider supplies modification times without extra per-entry reads. Use `load_more(cursor)` only on a stable result set. Preserve earlier bindings and the highlight.
5. **Turn on content search** to find `LayoutEngine` inside a differently named file. Require `fs:read`. Explain which tool reads the selected folders and how coverage varies by desktop. If unavailable, keep filename search usable. A name miss never initiates a content query.

## Browse a directory

1. **Enter a path beginning with `~/` or `/` in the dedicated name view** to browse. Require `fs:read` for live directory pages. Resolve paths including symlinks before checking allowed roots and exclusions. A typed absolute path cannot expand scope. For a denied directory or a missing folder, show the problem and let the user edit the path or go back.
2. **From a folder result, focus results and press `→`**, or choose the same action via `Mod+.`. Validate the bound folder, preserve the source query and enter `browse-dir` locally in [Miller layout](ui.md#layout-resolution). Load the authorized directory asynchronously. Accept edits here immediately; on read failure offer Retry or Back.
3. **Navigate [Miller columns](ui.md#miller).** The plugin supplies parent rows and current entries, with an empty parent at the hierarchy root. Search filters the current column. With results focused, `←` ascends, `→` or `Enter` descends into a folder or opens a leaf. In search, horizontal arrows move the caret. [Vim `l`](ui.md#vim-navigation) enters a folder but never opens a leaf.
4. **Change presentation.** `Mod+L` cycles `preview`, `list` and `compact` for search results, or `miller` and `list` for a directory. Keep the same rows, filter, selection and grants. `Mod+[` restores the preceding view with a fresh request and bindings. Reuse its permitted picker. A [narrow window](../design/dwight-ui-design.md#52-responsive-collapse) can hide panes without changing the saved layout.

## Inspect a match

![Changing the selection cancels preview 41. Only the result of request 42 for the newly selected file can update the preview.](images/preview-selection.svg)

1. **Move the highlight.** Inline details render immediately. For a lazy preview, wait for the [preview dwell](ui.md#preview) on the same item, then request one bounded `preview` for that selection. The host resolves the private entry reference and checks `fs:read` before reading contents. When panes collapse, `Space` in results opens Quick Preview; `Space` or `Escape` closes it.
2. **Read the preview.** Validate type and size first; default to metadata above 16 MiB. Read at most 64 KiB of text from the start or around a verified match. Return the excerpt offset and truncation flag; highlight only validated ranges in the same version. The UI highlights syntax [viewport-first](ui.md#preview) to meet the [lazy preview target](ui.md#performance). Bound directory, archive, image and PDF previews separately. Scope caches to caller, item, version, excerpt and renderer settings; recheck access on reuse and evict on change, revocation or session end.
3. **Move again.** Moving from A to B retires A's [preview request](core.md#sessions-and-snapshots) immediately. Cancel the read and discard late results even if B is still loading. Deliver B's preview whole, and only for the current request, selection, file version and grants, even on cache hits. Defer chunks until media size or measured cost requires them.
4. **If the file vanished,** remove stale content and invalidate its actions. Refresh the dedicated view as needed. In Root Search, leave remaining rows in order and wait for an edit or explicit refresh.

## Act on the selected file

Press `Enter`, `Shift+Enter` or choose an action from `Mod+.`. Require a [fresh press](ui.md#fast-typing-and-activation) once results arrive. Pass only the displayed action's `SelectionHandle` to `activate`. Its private [binding](core.md#action-validation-and-errors) retains the exact entry, version and resolved location. Reject a replacement at the same path. Recheck identity, scope and [grants](core.md#permissions) before dispatch and again at the filesystem operation.

| Choice | Behavior after validation |
|---|---|
| Open (`Enter` outside Miller, or on a leaf) | Bind `Open(target)` directly. Require `os:open` and grants for the resolved target. Respect desktop focus handoff. Miller folder descent stays inside Dwight. |
| Reveal (`Shift+Enter`) | Select the entry in Finder or the system file manager with `os:open` and target grants. Where unavailable, offer **Open containing folder** by name and check that folder's scope. |
| Open in File Manager | Desktop only. `open-in-file-manager` hands a [single-use selection](plugin-file-manager.md#start-here-or-from-file-search) to `@builtin/file-manager:manage-files`. The manager checks its own scope and `fs:read`. Omit this action when disabled. |
| Open With…, Open in Terminal/Editor | Let the user choose a supported destination. Require an authorized open operation for that destination and file. Adapter details remain open; omit unsupported choices. The plugin has no `shell:exec` grant. |
| Copy Path / Copy File | Bind `Copy(text)` to the displayed, resolved path with `clipboard:write`. Offer Copy Path only when the path is representable as text. Copy File needs a supported file clipboard format, write permission and applicable source grants, including `fs:read` for content reads. Never substitute path text. |
| Quick Rename | Collect one new basename and [plan the rename](plugin-file-manager.md#review-and-apply-changes). Require `fs:write` and confirmation of both names. Reject collisions without overwriting. On success refresh the directory; on failure leave the original result available if still valid. |
| Move to Trash | Require `fs:trash` and fresh desktop confirmation naming the exact target before `run` applies the reviewed plan. Focus Cancel first. Cancellation makes no change. Never fall back to permanent deletion. |

Use the [commit checks](core.md#commit-at-most-once) for each mutation. Wait for acknowledgement before reporting success or refreshing. The UI applies [approved effects](core.md#action-effects-and-navigation) only to the current view. Report `outcome_unknown` for an interrupted mutation whose result cannot be established; ask the user to verify it and never replay it.

## System search providers

Keep provider selection, matching, result interpretation and picker lifetime inside `plugins/file-search`. The host supplies scoped OS operations. Start with macOS; qualify the other desktops as they ship.

| Desktop | Provider | Integration |
|---|---|---|
| macOS | [`fd`](https://github.com/sharkdp/fd), [Nucleo](https://docs.rs/nucleo/latest/nucleo/) and [ripgrep](https://github.com/BurntSushi/ripgrep) | Stream files and directories into one temporary picker. Reuse it across edits. Run `rg` separately for explicit text searches. |
| GNOME | [LocalSearch](https://gnome.pages.gitlab.gnome.org/localsearch/endpoint.html) | Query the local `org.freedesktop.LocalSearch3` endpoint via TinySPARQL. Restrict results to approved directory descendants. Keep filesystem metadata and full-text requests separate. |
| KDE Plasma | [Baloo](https://api.kde.org/baloo-query.html) | Use `Baloo::Query` with folder scope, specific search fields and a result limit. Check whether content indexing is available. |
| Windows | [Windows Search](https://learn.microsoft.com/en-us/windows/win32/search/-search-sql-folderdepth) | Query the local `SystemIndex` with `SCOPE` restricted to approved file URLs. Select filenames or explicitly request indexed contents. |

On Linux probe the installed services independently of Wayland or X11. Prefer the active desktop's provider. If ambiguous, let the user choose one available service during setup. [Identify the tools and obtain local approval](configuration.md#settings-and-local-data) before use. Never fan out or silently switch providers.

### macOS picker

[Telescope](https://github.com/nvim-telescope/telescope.nvim/blob/1e1bab730218eaf97fce743be3f56e51075928ac/lua/telescope/builtin/__files.lua#L282-L407) separates a one-shot `rg --files` or `fd` job from its sorter. [Snacks](https://github.com/folke/snacks.nvim/blob/b7ad0b6936caf42f8b62602db05b13dcad749783/lua/snacks/picker/source/files.lua#L6-L20) prefers `fd`. [OpenCode](https://github.com/anomalyco/opencode/blob/47172f6fcebd04c282eb96129657e99b3de056f0/packages/core/src/filesystem/search.ts#L230-L245) uses FFF for eligible local repositories and ripgrep with `fuzzysort` elsewhere. Dwight needs arbitrary approved folders, including empty directories. `fd` enumerates both files and folders in one pass. A temporary picker avoids a long-lived repository index and watcher.

1. **Start on demand.** On the first eligible name query, launch one `fd` job over approved local roots. Request regular files and directories (`--type f --type d --print0 --show-errors`) under `fd`'s root, exclusion, no-symlink and `--one-file-system` flags. Do not pass the query to `fd`. Parse NUL-delimited native paths, including names with newlines, with **zero per-entry `realpath` or `lstat` syscalls during ingestion**. Keep root and relative entry identity separate from display text.
2. **Reuse while typing.** `fs re` → `fs readme` changes the request stamp and pattern without starting another walk. Match basenames, or root-relative paths for terms containing `/`. Use Nucleo's `Pattern::new` with fuzzy words and no operators: `layout engine` can match `layout_engine.rs`; `2+2` retains both plus signs. Filter folders before limiting. Verify **only the top-K displayed Nucleo candidates** through `dwight-os` before returning a page (and reverify the selected entry on preview or open). Preserve Nucleo order.
3. **Show progress.** Within 50 ms of the edit, including queueing, publish verified rows or **Still listing…**. Coalesce incoming batches and rematch the latest pattern on workers. Publish newer whole snapshots under the same stamp, including a final pass. A hit arriving at 500 ms must appear without another edit. Never declare a miss while coverage is incomplete.
4. **Keep navigation stable.** On user selection, scrolling, paging or opening Actions or Quick Preview, call `hold(sequence)` to freeze the displayed order. Continue to withdraw invalid entries immediately. Signal new matches without moving the highlight. **Update results** rematches the existing listing; **Rescan** replaces it. Both retire the old request and cursors.
5. **Keep the picker warm.** Keep it on its view-stack entry while browsing a child. Retain the bounded `fd` + Nucleo picker across palette dismissals for a short idle TTL (e.g., 5 minutes), so repeat `⌘Space → fs …` invocations reuse the listing. Stop publication for hidden entries. Dispose of the picker immediately on revocation, provider, root or exclusion change, memory-cap pressure, explicit **Rescan**, idle TTL expiry or app quit.
6. **Bound discovery.** Proposed starting limits per picker, including while idle: four `fd` threads, 250,000 entries and 64 MiB retained data including matcher storage. Allow 10 s per listing including startup. At the first cap stop ingestion, reap the helper, finish matching retained entries and mark coverage limited. Offer a narrower root; narrowing the term alone cannot discover omitted files. Bound the active query by the remaining listing time plus 2 s for its final matching and verification, subject to any earlier caller deadline.

### macOS content search

Only an explicit content request starts `rg --no-config --fixed-strings --json --max-count 1 -- <term> <roots…>`. Keep one verified result per file with its line number, byte offset and match range. Decode JSON path bytes losslessly. Verify the match against the file version before highlighting. Sort each bounded page by root and relative path before publication. Parallel discovery can change which files arrive before a cap; offer no cursor for unstable results.

Start with a separate 2 s deadline including queueing, four threads, at most 100 files or the smaller requested limit and 4 MiB of output per request. Stop at the first limit. Label verified partial results, distinguish errors from a completed miss and return `timeout` on expiry without usable results. Retire and stop superseded jobs; keep only the latest pending request.

### macOS helper policy

Ship pinned, signed helpers and their licenses. `dwight-os` uses absolute bundle paths, separate arguments, a minimal environment and no shell or user flags. The plugin needs no `shell:exec` grant. Terminate and reap cancelled children off the input thread.

Use approved local roots, `--one-file-system --no-ignore-parent --no-require-git`, default dotfile and symlink skipping, and local ignore rules even outside repositories. Isolate global ignore configuration. Apply exclusions during traversal (`fd --exclude`, negative `rg --glob` patterns). Exclude `~/Library` by default: Finder's hidden flag alone doesn't hide a path from these tools. Withhold a mode if its scope cannot be enforced.

### Query contract

1. **Scope.** The host supplies authorized roots, exclusions, mode, limit, deadline and cancellation. Intersect requested roots with grants before querying. Use structured parameters or escaped literals, including for `fs 2+2`. If the provider cannot restrict the query to the permitted roots and fields, withhold that mode. Never issue an unrestricted query and filter it afterward.
2. **Verify.** On macOS, [ingestion relies on `fd`'s flags](#macos-picker) without per-entry checks. Resolve only the top-K displayed candidates through the scoped `dwight-os` file service before returning a page, and reverify the selected entry on preview or open. Check exclusions, type, current identity and grants before counting or displaying any returned row. Drop duplicates, stale entries and unverifiable hits. Preserve provider order. Never persist hits or rerank them in the core.
3. **Deliver.** Check the current request, registration and policy. Return up to the requested limit. For dedicated views and headless reads, bind any cursor to the provider result set, caller, roots, scope, text, filters and order. When stable continuation is unavailable, label a capped page as limited and offer to narrow the search.
4. **Report coverage.** Describe incomplete listings, unreadable directories and known gaps in system indexes. Distinguish a completed miss from an unavailable tool (`plugin_unavailable`). Offer Retry and setup guidance. Keep explicit directory browsing and previews available under their own grants. Never start a fallback search.

## Keep results current

- Retire a request before cancelling its match or tool job. Discard obsolete replies. Only the current request can publish. The filename feedback target never expires its listing. An actual request timeout without usable results gives `timeout`.
- Invalidate affected results on observed changes, including changes reported by File Manager. Recheck identity at preview and dispatch even without notifications. Disabling File Search leaves File Manager usable.
- On revocation, provider change or new exclusions, immediately withdraw affected rows, previews, bindings and cursors. Cancel affected reads and uncommitted actions. Discard any affected picker.

## Terminal and MCP

For roots covered by Dwight's OS consent, require mutually verified peers and [headless consent](configuration.md#headless-consent) for `protected_files` before exposing even cached filenames, counts or previews. A root grant alone cannot authorize this access.

- **[CLI](cli.md#planned-commands):** `dwight files "LayoutEngine" --dir ~/projects --content --limit 20 --json` requests a scoped read. Omit `--content` for names. File queries require the resident app, even when the terminal has no display. Return validated data on stdout or diagnostics on stderr with nonzero status. `dwight ui open --plugin @builtin/file-search --layout miller --arg ~/projects` explicitly requests a desktop view.
- **[MCP](mcp.md#default-access):** `dwight_file_search` and `dwight_file_preview` are off by default. Require separate grants and [explicit roots](configuration.md#granting-file-search-to-mcp); content search requires both. Apply scope to counts, paths, preview bodies and follow-up actions. `dwight_search` never queries a file backend, even with those grants. Keep queries, paths and preview bodies out of default logs.
- **Control API:** Keep the three palette commands interactive. Add fixed read-only resident methods for file search and preview as needed. Require explicit MCP exposure for each. Never simulate a selection or expose the palette's private preview references.

Proposed inputs and outputs for those reads:

| Read | Input | Result |
|---|---|---|
| File search | Query string, authorized root, `content` boolean (default `false`), bounded positive `limit` and optional opaque cursor | Permitted matches with root-relative paths, file versions, coverage status and optional next cursor. Return snippets only with content access. |
| File preview | Authorized root, relative path and file version returned by search | Bounded UTF-8 excerpt and truncation flag, or metadata for unsupported formats. Reject changed versions with `stale_view`. |

Recheck the resolved path, caller scope and grants on every page and preview. A path or version from a prior search grants no authority. Validate inputs, outputs and byte limits for each method.

## Glossary

### Finding files

**Search root**:
An approved directory that bounds the search, such as `~/projects`. Exclusions narrow that area, and a link inside it cannot extend access beyond it.

**System search provider**:
The tools File Search uses to find matches. On macOS `fd` lists files and folders, Nucleo matches names and ripgrep searches contents. Linux uses LocalSearch or Baloo and Windows uses Windows Search.

**Filename search**:
Asking the provider to match names without searching contents. **Search Files** or `fs LayoutEngine` can find `LayoutEngine.rs`.

**Folder search**:
A name search restricted to directories. **Search Folders** finds matching folders across approved roots; browsing opens one directory at a time.

**Content search**:
An explicit search of permitted file contents. **Search File Contents** can find `LayoutEngine` in `layout.rs` even when the filename gives no clue.

**Traversal**:
Browsing a directory one level at a time. In Miller columns the filter applies to the current directory, while the other columns show its parent and a preview.

### Acting on a match

**Directory entry**:
A particular name in a particular folder and the object it refers to. Replacing a file at the same path makes the old choice stale; two hard links to the same file remain distinct entries.

**Open in File Manager**:
A handoff of one entry to [Dwight's File Manager](plugin-file-manager.md#start-here-or-from-file-search) for organizing files. Reveal selects the entry in the system file manager instead.

**Copy File**:
Putting a file on the clipboard in a format that supports files. Copy Path puts only the path text there.

Also used here:

- [Core terms](core.md#glossary): Snapshot, Request stamp, Action binding, Stale selection, Capability and Unknown outcome.
- [UI terms](ui.md#glossary): Highlight, Preview and Reveal.
- [Trigger prefix](search.md#glossary), here `fs `, and [Headless consent](configuration.md#glossary), here for `protected_files`.

## Performance

Use the [shared benchmark protocol](performance.md#benchmark-protocol) with a fixed query set. These are unmeasured proposals.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Fresh picker, 25,000-file local fixture with known matches | First eligible edit → first presented verified hit, including `fd` helper startup | < 100 ms |
| Same edit, initial feedback | Edit → verified rows or **Still listing…**, including queueing. Required separately from the first hit. | Within 50 ms |
| Warm picker, up to 20 names | Core receives query → first matching page ready for display, including matching, queueing and verification | < 20 ms |
| Warm picker, same fixture, dedicated filename search | UI commits edit → first frame presenting a verified matching filename for that request, excluding content search and preview | < 50 ms |
| 64 KiB local UTF-8 code file, uncached preview | Stable highlight → first readable frame presented, including the dwell and viewport-first syntax highlighting | Meets the [lazy preview target](ui.md#performance) |

Use disposable roots with known early and late hits, including trees larger than the caps. Record OS, tool versions, fixture size and observed coverage. Measure startup, first paths, complete listing, matching, verification, peak memory and timeouts. Report initial feedback separately from first hit and missing expected hits. Measure `rg` independently.

## Testing

- Search `readme`, `search file`, `fs` and `fs a`, then pause. Zero file queries. Type `fs readme`: one name query, at most 20 matches, zero content reads. Replace with `term` before completion and discard the late page.
- Select each catalog command independently. Verify its mode and grants, that **Search Folders** excludes files and that a name miss never starts a content query.
- With Spotlight disabled, type `fs re` through `fs readme`. Expect one `fd` launch, fresh matches per edit and no `rg` process. Check empty folders, hidden and excluded paths, ignored files and newline-containing names. Verify limited coverage at the cap, warm picker reuse across prompt dismiss-and-reopen within the idle TTL, and immediate disposal on revocation, provider/root/exclusion change, memory cap, explicit Rescan, idle TTL expiry or app quit.
- Delay the only match by 500 ms. Verify automatic delivery. Repeat with navigation before a better match arrives: keep order, update on request, browse a folder and go Back with one `fd` launch in total. Rescan starts one more.
- Test `src/layout/`, Finder-hidden `~/Library` and a `.gitignore` outside a repository. Search contents for `2+2` and a term beginning with `-`. Verify line and range, no reads under excluded directories and no surviving child after cancellation.
- Inject duplicate, stale and out-of-scope hits. Return only verified entries in provider order. Remove the tool and verify an explicit error and no fallback.
- With only `fs:index`, find a filename, then request its contents. Show the denial without losing the name match.
- Revoke a root during a query and deliver a delayed page. No revoked or cached rows, counts, cursors or previews survive. Unaffected searches continue.
- Switch from file A to B after A's read begins. Deliver A late, then replace B's read without changing the selection. Only the latest complete preview of B appears.
- Replace a selected file before confirming trash. Reject the old action. Cancel a fresh confirmation and verify neither file was trashed.
- Grant MCP filename search only under `~/projects`. Reject content search, preview and a symlink escaping that root. Verify `dwight_search` leaks no excluded counts.
- Run the [load and navigation checks](performance.md#responsiveness-under-load), including 15 ms selection changes. Only the final stable selection starts a lazy preview.
