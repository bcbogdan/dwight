# File Manager

[Plugin specs](README.md) · [Plugin terms](file-manager/domain.md) · Planned · `@builtin/file-manager` · [Product summary](../DESKTOP.md#file-manager) · [File Search](FILE-SEARCH.md)

Move `menu.png` and `panel.png` from `Downloads` to `Design` without leaving Dwight. Mark both files, choose **Stage Move**, open `Design` in another tab and choose **Move Here**. `Design` already contains `panel.png`. Name the incoming file `panel-v2.png`, review both destinations and confirm once. Both tabs update.

## What runs where

Ship **File Manager** (`@builtin/file-manager:manage-files`, `kind = "view"`) in [Phase 3](../ROADMAP.md#phase-3-file-navigation-and-previews) after File Search can browse directories. Start on macOS, qualify Linux next. Borrow [Yazi's](https://yazi-rs.github.io/) parent/current/preview navigation and independent tabs. Use Dwight's own bindings, file services and confirmation flow. No external file manager is required.

- **`plugins/file-manager`** is a linked Rust built-in. Implement the [v2 handlers](../PLUGINS.md#commands-views-and-host-operations) `query`, `preview` and `execute` in process. Build declarative views with `dwight_sdk::v2::ui` and return `ActionOutcome`s. Only `dwight-ui` links Rune.
- **`dwight-core`** owns the session stack, committed filters, layout, tab directories, marks, staged sources, plans and immutable action bindings. It dispatches scoped file work to bounded workers and [`dwight-os`](../ARCHITECTURE.md#os-ownership). Never hold a session lock across I/O.
- **`dwight-ui`** owns draft text, IME, focus, mode, highlight, scroll anchors, rendering and `ui.confirm`. It calls the [local session API](../PROTOCOL.md#session-state-and-streaming) directly. Keep each tab's visual state by stable tab ID.

Register only the static command in desktop Root Search. No live root provider, prefix, `invoke` or pending Enter. Exclude the command, handoff and private data from CLI and MCP discovery, search, resources, invocation and targeted `ui.open`, including cold startup. [Headless file reads](FILE-SEARCH.md#terminal-and-mcp) remain with File Search.

## Start here or from File Search

1. **Open File Manager** from the palette. Start at the only granted directory, or show a chooser of authorized roots when there are several. With none, offer desktop settings. Treat each root as a navigation boundary; **Choose Root** switches explicitly. Never infer permission from the home directory or working directory.
2. **Or find a file with `fs screenshot`.** File Search owns indexed names, content search, `~/` and `/` traversal, quick actions and [`browse-dir`](FILE-SEARCH.md#browse-a-directory). Keep `→` on a folder there. From a current desktop file or folder result, choose **Open in File Manager** (`open-in-file-manager`) via `Mod+.`.
3. **Hand off one entry.** File Search resolves the bound result and requests `PushView { plugin_id: "@builtin/file-manager", command: "manage-files", args: { selection: id }, layout: miller }`. The core consumes the opaque, single-use `SelectionId` from that activation, revalidates the source and checks the manager's own grants, roots and exclusions. Enter a folder; for a file open its permitted parent and highlight that exact entry, even beyond page one. Start unfiltered, reveal a permitted hidden target explicitly and mark nothing. A missing, replaced or denied target leaves the original search intact. Never pass a path as authority, transfer a grant or reuse a preview token.
4. **Return with `Mod+[`.** Pop the manager as one view, restoring the source query, layout, focus and surviving selection under a fresh `view_id`. Directory changes and manager tabs never push palette views. Disabling either plugin leaves the other's independent entry point usable.

```mermaid
flowchart TD
    S[File Search result] -->|Open in File Manager| B[Check selection and scope]
    R[Desktop command] -->|Choose root| B
    B --> M[Browse and mark entries]
    M --> T[Stage sources and choose destination tab]
    T --> P{Plan conflicts?}
    P -->|Yes| C[Skip or change name]
    C --> P
    P -->|No| A[Review and authorize]
    A -->|Approved| X[Recheck each entry and apply once]
    X --> F[Report outcomes and refresh both tabs]
    A -->|Cancel| M
```

## Navigate and filter

Default to [Miller](../PALETTE.md#miller), with `list` as the second supported layout. Focus the current column on Miller entry and search on list entry. Show the current directory highlighted in the parent column, an empty parent at the granted root and the highlighted child's preview on the right. On ascent restore the parent's filter and highlight the directory just left if still visible. Start a newly entered child with an empty filter. On narrow windows drop the parent, then preview, without changing layout.

Use the [palette dispatch order](../PALETTE.md#keyboard-shortcuts). `Mod` is `Cmd` on macOS and `Ctrl` on Linux. Register the manager shortcuts below only in results; retain palette bindings in their normal contexts. Offer the same actions through the Action Panel if a binding conflicts.

| macOS | Linux | Effect |
|---|---|---|
| `Ctrl+K` / `Ctrl+J`, `↑` / `↓` | `Ctrl+K` / `Ctrl+J`, `↑` / `↓` | Up / down in search or results under every Vim setting. Preserve focus, text and caret. In Actions move only its highlight. |
| `←` / `→` | `←` / `→` | In Miller results ascend / enter a folder or open a leaf. In search move the caret. Offer **Parent** in Actions even in an empty list. |
| `Enter` / `Shift+Enter` | `Enter` / `Shift+Enter` | Enter a folder or open a leaf / reveal the highlighted entry in Finder or the system file manager. Never apply these to the marks. |
| `Space` | `Space` | Toggle Quick Preview in results. In search insert a space. |
| `Cmd+Enter` | `Ctrl+Enter` | Toggle the highlighted entry's mark without moving it. |
| `Cmd+T` / `Cmd+W` | `Ctrl+T` / `Ctrl+W` | New tab at this directory / close active tab. Disable Close Tab on the last tab. |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | `Ctrl+Tab` / `Ctrl+Shift+Tab` | Next / previous manager tab, wrapping. Plain `Tab` / `Shift+Tab` traverse focus. |
| `Cmd+.` / `Cmd+L` / `Cmd+[` | `Ctrl+.` / `Ctrl+L` / `Ctrl+[` | Actions / cycle layout / pop view. Preserve tab state across layout changes. |

**Typing.** Give active IME composition first use of input, including arrows, `Enter` and `Escape`. Edit by grapheme; submit only full committed text. Dialogs, rename fields and Actions own input next. Preserve text editing, including cut, copy and paste. Destructive actions have no default shortcut. Never register `Mod+K` or `Mod+J`.

- **[Vim Off](../PALETTE.md#vim-navigation) (default):** Printable input from results filters the current directory. **Results only:** intercept `j` / `k` for down / up and `h` / `l` for Miller parent / enter folder. In a list `l` on a folder enters Miller. `l` never opens a leaf. Other printable keys resume filtering.
- **Modal:** Miller starts in Normal, search in Insert. In Normal use the same navigation, `gg` / `G` for first / last loaded row and `i` or `/` to resume at the saved caret. Ignore unbound printables. Cancel a pending `g` after 500 ms or another key, focus or view change. In text fields `hjkl` is literal.
- **`Escape`:** Close the innermost transient surface first. From Insert return to Normal without clearing. Otherwise clear the query, pop the view or dismiss at root, one step per press. Announce mode, tab, mark count, progress and errors without stealing focus.

## Mark files and work across tabs

1. **Filter `Downloads`.** `session.query` sends committed text and validated filters at a new revision. Match basenames in this directory only using the [bounded matcher](../SEARCH.md#matching-a-large-catalog); keep folders first, then name, breaking ties by native name bytes. Offer **Show Hidden** (off by default); exclusions always win. Show different states for empty, no matches, loading, denied and incomplete reads.
2. **Mark two screenshots.** Press `Mod+Enter` on each row. The highlight is local; marks are versioned core state belonging to one tab and directory. Keep marks through paging and filtering. Show total and hidden marks, list all sources at review and offer **Clear Marks**. With zero marks use the highlight for staging or trash. Never fall back to it after a marked source goes stale; require a fresh selection. Rename requires one explicit row and no other marks.
3. **Stage Copy or Stage Move** in Actions. Freeze the exact ordered source selection in one manager-wide slot. Show operation, count and source folder; require explicit replacement or **Clear Staged**. Staging writes neither files nor the system clipboard. Changing directory clears that tab's marks; staged sources survive navigation and switching or closing tabs.
4. **Open a second tab** and navigate to `Design`. New tabs start without marks or a filter. Switching restores that tab's path, filter, highlight, scroll and focus after validation. Closing selects the next tab or the previous one at the end. Cap at eight tabs and 256 marked entries per tab; explain the limit without dropping entries.
5. **Choose Copy Here or Move Here** for the current directory, including an empty one. Make these view-level actions independent of the highlighted child. Inspect the proposed destinations before applying. Rename and Trash use the same review path without staging.

![Two screenshots staged in Downloads are moved to Design. A name conflict requires review before confirmation. Each outcome refreshes the source and destination tabs.](../images/plugin-file-manager.svg)

## Shared file services

These are proposed **private Rust requests** shared with File Search through the [core policy dispatcher](../PLUGINS.md#typed-host-operations). Keep them out of the public SDK, native protocol and control API. The core supplies the live parent, caller, plugin, scope, deadline and cancellation token. Derive operation availability from the adapter. Require `fs:read` for live directory access in either plugin; `fs:index` alone permits indexed name lookup only. The manager works without an index.

| Request → result | Checks and data |
|---|---|
| `ListDirectory { directory, filter, show_hidden, limit, cursor, anchor } → DirectoryPage` | `fs:read`. Return directory generation, scoped parent context, ordered `EntryRef`s with display metadata, partial status and `next_cursor`. Optional anchor centers the first page on an exact entry. Limit to 100 rows per page. |
| `ResolveFileSelection { entries } → FileSelection` | Validate 1–256 distinct, bound entries in order under their source grants (`fs:index` for indexed results, `fs:read` for live rows). Return `SelectionId`, immutable entries and selection version. An indexed selection confers no live read access. |
| `ReadFilePreview { entry, format, byte_limit } → Preview` | `fs:read`. Validate the selection's identity and content version. Return bounded text, directory summary, metadata or negotiated media. |
| `PlanFileOperation { kind, selection, destination, names, skips } → FilePlan` | Read-only preflight with the grants below. Return an expiring `PlanId`, version, exact source/destination pairs, skips and conflicts. `destination` is a directory for copy/move, the source parent for rename and absent for trash. Key name overrides and skips by source entry. |
| `ApplyFileOperation { plan_id, version } → FileReport` | Only in the declared commit action's `execute`. Consume a current, resolved plan once. Return ordered per-entry results, resulting identities where known and affected directories. |

`EntryRef` binds an opaque entry ID to root, parent identity, native basename, object identity, type and change version. Keep native names in the file service and open handles in the filesystem adapter. Escape control characters and distinguish non-UTF-8 names for display; never round-trip a display string as a path. Distinguish hard links by directory entry. Scope selections to their owning session and view stack entry. Only the explicit handoff can cross plugins. A staged selection survives a fresh activation through revalidation and new bindings.

Recheck resolved roots, [exclusions](../CONFIGURATION.md#example-configuration), OS consent and both endpoints at use. Reject symlink loops and escapes; allow traversal only to verified in-scope targets. Withhold mutations on symlinks, special files and roots. Use parent-relative operations with verified handles where supported; withhold unsafe operations when identity or containment cannot be established.

## Publish a directory and inspect a file

1. The session owner calls read-only `query` with `scope = "command"` and resolved layout. Use `ListDirectory` on workers. Bind cursors to caller scope, directory generation, filter, hidden policy and ordering. Cancel superseded work. Merge current snapshots into ordered `view.patch` updates by stable entry key. On generation change discard old pages and requery around the surviving anchor.
2. Bind row actions to `(session_id, view_id, revision, action_id, item_key, item_generation)` and view actions to `view_generation` in place of the item pair. Advance generations when targets, marks, staged sources, approved inputs or versions change. Store large selections and plans behind opaque references. The UI sends only IDs and validated control values in `action.execute`. Reject stale requests with `stale_view`.
3. For directory and tab changes, prepare the destination state privately in `execute`. Commit it with an accepted `Refresh` under the session owner, creating a fresh activation and restoring the destination's committed filter. Keep the previous state on failure. Apply buffered edits once per [navigation rules](../PROTOCOL.md#action-effects-and-navigation). Mark changes update the current snapshot without resetting the caret or scroll.
4. After **25 ms** on a row, `preview.fetch` resolves its item-bound token for `preview(ctx, token)` and `ReadFilePreview`. Use the [same preview rules](FILE-SEARCH.md#inspect-a-match) in both plugins: bounded text, scoped directory listings, `preview_media` for images/PDFs and metadata by default above 16 MiB. Never execute a file to preview it. On highlight, tab or version change cancel the old read. Accept ordered chunks only for the current activation, revision, item generation and request ID. Discard gaps and refetch only if still selected.

## Review and apply changes

| Operation | Required access and behavior |
|---|---|
| Open / Reveal | `os:open` plus scoped target access. Use `Open { target }` for a leaf; share [File Search's reveal adapter](FILE-SEARCH.md#act-on-the-selected-file). Offer **Open containing folder** by name if selection is unavailable. Respect focus handoff. |
| Copy | `fs:read` on sources and `fs:write` at destination. Copy regular files to exclusively created temporary siblings, verify the source version and completed write, then publish without replacement. Never remove an original. |
| Move / Rename | `fs:write` on both endpoints, in addition to browsing access. Use same-filesystem, no-replace rename. On cross-device move offer a separately reviewed Copy; leave the originals in place. |
| Move to Trash | `fs:trash` on every source. Use macOS Trash or a qualified Linux desktop trash implementation. If unavailable, withhold the action. Never fall back to permanent deletion. |

1. **Prepare.** Use separate non-mutating actions for staging and planning. For Rename collect one basename in a labeled field outside search. Reject empty names, `.`, `..`, separators, NUL and platform-invalid or overlong names. Preserve the draft on error. Reject duplicate destinations, source aliases, moves into descendants and writes outside scope. For directory operations require a bounded, fully authorized traversal, including hidden descendants; fail closed on excluded, unreadable or unsupported children. Start with regular files. Enable directory copies only with verified recursive staging and exclusive publication of the completed tree.
2. **Resolve conflicts.** Compare using destination filesystem case and normalization semantics. Show both names and offer **Skip**, **Choose Another Name** or **Cancel**. Replan on each submitted change. Never overwrite, merge folders or silently choose a suffix. Disable Apply if unresolved or all skipped. If a collision appears after review, fail that entry safely and require a new plan.
3. **Authorize.** Publish a review with each source, destination, operation and skip. Bind `apply-copy`, `apply-move`, `apply-rename` or `apply-trash` to the immutable plan and version. Require explicit Apply for copy. Declare move, rename and trash destructive. The host resolves the entire plan and obtains [single-use desktop confirmation](../PROTOCOL.md#action-validation-and-errors) **before** calling the commit handler. Focus Cancel first. Expire the plan and approval within 60 seconds or the earlier deadline. Changing any input voids approval. Never prompt mid-handler.
4. **Commit once.** Allow one `action.execute` per session. Suppress repeats and report `busy` on overlap. Recheck bindings, policy, identity, names and availability before each operation. Consume the plan once; issue a separate [commit permit](../CORE-DATA-MODEL.md#commit-exactly-once) per entry under that approval. Cancellation before the first commit performs no write. Show progress through `view.patch`. Check cancellation between copy chunks and before publication. Stop starting new entries on cancellation, revocation, deadline or failure. Await the current outcome where possible. Clean up only verified private staging artifacts when authorized.
5. **Reconcile.** Report `applied`, `skipped`, `failed`, `unstarted` or `outcome_unknown` per source. Keep completed work; a batch has no atomic rollback. Invalidate both directory generations, notify [index reconciliation](FILE-SEARCH.md#keep-results-current) and refresh affected tabs. Return an `ActionOutcome` with feedback and at most one final `Refresh`. Report completed OS work independently of stale view effects. Clear consumed staging. Offer fresh review of known failures and unstarted entries only. For uncertain results show where to verify; never replay, including after restart. Recover trashed items through the system Trash.

## Recover from external changes

- Watch open directories through the scoped file service, independently of File Search's private index. Respect the shared OS watch budget even when File Search is disabled. On overflow or lost coverage mark affected snapshots stale, disable unsafe actions and rescan on demand and tab activation. If the current directory disappears, offer the nearest verified ancestor or **Choose Root**. A vanished highlight may move to a neighbor; its action never does.
- On revocation immediately remove affected rows, counts, marks, previews and staged data across **all** tabs. Cancel pending reads, plans and prompts. Distinguish unavailable support from denied access; offer settings or Retry for safe reads. A refused write leaves authorized browsing available.
- Drop all manager state on pop or session close. Keep paths, filters, previews, plans and filenames out of default logs and [ranking history](../SEARCH.md#learning-from-selections). Do not persist a transfer queue.

## Staged implementation

1. **Phase 3 prerequisite:** Deliver File Search browsing, scoped directory pages, stable selections, preview cancellation and watcher recovery. Test the shared services against fake adapters before adding a second consumer.
2. **Read-only manager:** Add the desktop command, handoff, Miller/list navigation, filters and per-tab restoration. Verify with the control listener disabled. Add marks and view actions for empty directories. Use negotiated [SDK controls](../PLUGINS.md#view-model) and local session state; withhold flows missing required controls.
3. **File operations:** Share rename and trash planning with File Search. Add staged copy/move, conflict review, same-volume publication and per-entry reporting. Gate recursive operations separately on bounded traversal and recovery tests. Qualify protected folders and Trash on signed macOS builds.
4. **Linux:** Run shared tests from the first stage. Qualify real desktops on [GNOME Wayland, KDE Wayland and X11](../PERFORMANCE.md#platform-qualification) with native names, watch exhaustion, volume boundaries, focus, reveal and trash failures. Keep unqualified actions disabled. Windows is a separate future target.

## Performance

Use the [shared benchmark protocol](../PERFORMANCE.md#benchmark-protocol) on a warm desktop. These are proposals. Count only current rows; exclude loading placeholders. Record unobservable presentation as unmeasured.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Enter a warm local directory with 1,000 entries | `→` keydown in Miller results → first presented page of 100 current entries | < 50 ms |
| Filter 10,000 cached directory entries | Core receives `session.query` → first 100 matches ready for display, including policy and queueing | < 15 ms |
| Preview a 64 KiB local UTF-8 file | Stable highlight → first readable frame, including 25 ms dwell | < 75 ms |

Warm the directory snapshot and filesystem cache for the first case. Report cold enumeration, first uncached preview, confirmation time and transfer throughput separately. Repeat during a 100,000-path [index rescan](../PERFORMANCE.md#responsiveness-under-load) and a large copy. Record missed frames and cancellation delay.

## Acceptance cases

- Open a File Search hit beyond page one, change tabs and pop. Restore the original search and caret. Replace the hit before handoff or grant only `fs:index`: stay in Search. Verify CLI, MCP and targeted `ui.open` cannot reach the manager.
- Under each Vim setting, press `Ctrl+K` / `Ctrl+J` mid-filter and in results on both desktops. Preserve the caret and query. Compose `hjkl` in Rename, then cancel. No navigation or write. In Normal verify `l` leaves a file unopened and `→` opens it once.
- Mark two entries, filter one out, stage both and move to an empty folder in another tab. Switch during preview delivery. Reject late chunks, keep both marks visible in review and refresh both directories exactly once per accepted effect.
- Change a page during a rescan, exhaust Linux watches and remove the current folder. Reject the old cursor and action. Revoke a root while a tab is inactive and a prompt open. No cached names, previews or approval survive.
- Test hard links, non-UTF-8 names, symlink escapes, case-only collisions, an excluded descendant and a destination created after approval. No unauthorized entry changes or overwrite. A cross-device move leaves the source intact.
- Cancel Trash, swap a source during confirmation and remove Trash support. Verify zero destructive dispatches in each case. Fill the disk on the second copy of three: report the first applied, second failed and third unstarted. Lose a move acknowledgement and restart: no retry or duplicate dispatch.
