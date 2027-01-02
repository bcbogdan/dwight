# File Manager

[Dwight docs](README.md) · [Plugin SDK](plugins.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Planned · `@builtin/file-manager`

File Manager organizes files across folders and tabs, with a review before any change. Open it directly or start from a match in [File Search](plugin-file-search.md). This page covers navigation, marks, reviewed file operations and the file services both plugins share.

Move `menu.png` and `panel.png` from `Downloads` to `Design` without leaving Dwight. Mark both files, choose **Stage Move**, open `Design` in another tab and choose **Move Here**. `Design` already contains `panel.png`. Name the incoming file `panel-v2.png`, review both destinations and confirm once. Both tabs update.

| At a glance | |
|---|---|
| Source | `plugins/file-manager` |
| Command | `manage-files` (**File Manager**), desktop only |
| Layouts | `miller` (default), `list` |
| Capabilities | `fs:read`, `fs:write`, `fs:trash`, `os:open` |
| Entry actions | Open (`Enter`), Reveal (`Shift+Enter`), toggle mark (`Mod+Enter`), Rename, Move to Trash |
| View actions | Parent, Choose Root, Show Hidden, Stage Copy, Stage Move, Copy Here, Move Here, Clear Marks, Clear Staged, tabs |
| CLI / MCP | None |

## What runs where

Ship **File Manager** (`@builtin/file-manager:manage-files`) after File Search can browse directories. Start on macOS, qualify Linux next. Borrow [Yazi's](https://yazi-rs.github.io/) parent/current/preview navigation and independent tabs. Use Dwight's own bindings, file services and confirmation flow. No external file manager is required.

- **`plugins/file-manager`** is a linked Rust built-in. It owns tab directories and filters, watches, marks, staged sources and plans. Implement the [SDK handlers](plugins.md#commands-views-and-host-operations) `query` and `preview` for reads and `run` for manager operations such as applying a reviewed plan.
- **`dwight-core`** owns the Rust session, authorization and immutable action bindings. It injects scoped file services backed by bounded workers and [`dwight-os`](architecture.md#os-ownership). Never hold a session lock across I/O.
- **`dwight-ui`** owns layout, draft text, IME, focus, mode, highlight, scroll anchors, Rune rendering and confirmation dialogs. It calls the [local session API](core.md#sessions-and-snapshots) directly. Keep each tab's visual state by stable tab ID.

Register only the static command in desktop Root Search. No prefix, root queries or queued activation. The command, its handoff and its private data follow the [desktop-only rules](protocol.md#desktop-only-commands): no CLI, MCP or targeted `ui.open` access, including MCP resources and cold startup. [Headless file reads](plugin-file-search.md#terminal-and-mcp) remain with File Search.

## Start here or from File Search

1. **Open File Manager** from the palette. Start at the only granted directory, or show a chooser of authorized roots when there are several. With none, offer desktop settings. Treat each root as a navigation boundary; **Choose Root** switches explicitly. Never infer permission from the home directory or working directory.
2. **Or find a file with `fs screenshot`.** File Search handles name and content queries, `~/` and `/` traversal, quick actions and [`browse-dir`](plugin-file-search.md#browse-a-directory). Keep `→` on a folder there. From a current desktop file or folder result, choose **Open in File Manager** (`open-in-file-manager`) via `Mod+.`.
3. **Hand off one entry.** File Search resolves the bound result for `manage-files`. The core consumes the opaque, single-use `SelectionId` from that activation, revalidates the source and checks the manager's own grants, roots and exclusions. Enter a folder; for a file open its permitted parent and highlight that exact entry, even beyond page one. Start unfiltered, reveal a permitted hidden target explicitly and mark nothing. A missing, replaced or denied target leaves the original search intact. Never pass a path as authority, transfer a grant or reuse a preview token.
4. **Return with `Mod+[`.** Pop the manager as one view, restoring the source query, layout, focus and surviving selection. Revalidate results on return. Directory changes and manager tabs never push palette views. Disabling either plugin leaves the other's independent entry point usable.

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

Default to [Miller](ui.md#miller), with `list` as the second supported layout. Focus the current column on Miller entry and search on list entry. Show the current directory highlighted in the parent column, an empty parent at the granted root and the highlighted child's preview on the right. On ascent restore the parent's filter and highlight the directory just left if still visible. Start a newly entered child with an empty filter. On narrow windows drop the parent, then preview, without changing layout.

Use the [palette dispatch order](ui.md#keyboard-shortcuts). `Mod` is `Cmd` on macOS and `Ctrl` on Linux. Register the manager shortcuts below only in results; retain palette bindings in their normal contexts. Offer the same actions through the Action Panel if a binding conflicts.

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

- **[Vim Off](ui.md#vim-navigation) (default):** Printable input from results filters the current directory. **Results only:** intercept `j` / `k` for down / up and `h` / `l` for Miller parent / enter folder. In a list `l` on a folder enters Miller. `l` never opens a leaf. Other printable keys resume filtering.
- **Modal:** Miller starts in Normal, search in Insert. In Normal use the same navigation, `gg` / `G` for first / last loaded row and `i` or `/` to resume at the saved caret. Ignore unbound printables. Cancel a pending `g` after 500 ms or another key, focus or view change. In text fields `hjkl` is literal.
- **`Escape`:** Close the innermost transient surface first. From Insert return to Normal without clearing. Otherwise clear the query, pop the view or dismiss at root, one step per press. Announce mode, tab, mark count, progress and errors without stealing focus.

## Mark files and work across tabs

1. **Filter `Downloads`.** Call `Session::query` with committed text and validated filters. Match basenames in this directory only using the [bounded matcher](search.md#matching-a-large-catalog); keep folders first, then name, breaking ties by native name bytes. Offer **Show Hidden** (off by default); exclusions always win. Show different states for empty, no matches, loading, denied and incomplete reads.
2. **Mark two screenshots.** Press `Mod+Enter` on each row. The highlight is local; the manager tracks versioned marks for one tab and directory. Keep marks through paging and filtering. Show total and hidden marks, list all sources at review and offer **Clear Marks**. With zero marks use the highlight for staging or trash. Never fall back to it after a marked source goes stale; require a fresh selection. Rename requires one explicit row and no other marks.
3. **Stage Copy or Stage Move** in Actions. Freeze the exact ordered source selection in one manager-wide slot. Show operation, count and source folder; require explicit replacement or **Clear Staged**. Staging writes neither files nor the system clipboard. Changing directory clears that tab's marks; staged sources survive navigation and switching or closing tabs.
4. **Open a second tab** and navigate to `Design`. New tabs start without marks or a filter. Switching restores that tab's path, filter, highlight, scroll and focus after validation. Closing selects the next tab or the previous one at the end. Cap at eight tabs and 256 marked entries per tab; explain the limit without dropping entries.
5. **Choose Copy Here or Move Here** for the current directory, including an empty one. Make these view-level actions independent of the highlighted child. Inspect the proposed destinations before applying. Rename and Trash use the same review path without staging.

![Two screenshots staged in Downloads are moved to Design. A name conflict requires review before confirmation. Each outcome refreshes the source and destination tabs.](images/plugin-file-manager.svg)

## Shared file services

These are proposed **private Rust services** [injected into both file plugins](plugins.md#typed-host-operations). Keep them out of the public SDK, native protocol and control API. The core supplies the live parent, caller, plugin, scope, deadline and cancellation token. Derive operation availability from the adapter. Require `fs:read` for directory browsing in either plugin; `fs:index` alone permits scoped name discovery only. The manager works without an index.

| Request → result | Checks and data |
|---|---|
| `ListDirectory { directory, filter, show_hidden, limit, cursor, anchor } → DirectoryPage` | `fs:read`. Return directory generation, scoped parent context, ordered `EntryRef`s with display metadata, partial status and `next_cursor`. Optional anchor centers the first page on an exact entry. Limit to 100 rows per page. |
| `ResolveFileSelection { entries } → FileSelection` | Validate 1–256 distinct, bound entries in order under their source grants (`fs:index` for name results, `fs:read` for browsing or content matches). Return `SelectionId`, immutable entries and selection version. A name match confers no content access. |
| `ReadFilePreview { entry, format, byte_limit } → Preview` | `fs:read`. Validate the selection's identity and content version. Return bounded text, directory summary, metadata or supported media. |
| `PlanFileOperation { kind, selection, destination, names, skips } → FilePlan` | Read-only preflight with the grants below. Return an expiring `PlanId`, version, exact source/destination pairs, skips and conflicts. `destination` is a directory for copy/move, the source parent for rename and absent for trash. Key name overrides and skips by source entry. |
| `ApplyFileOperation { plan_id, version } → FileReport` | Only in the declared commit action's `run`. Consume a current, resolved plan once. Return ordered per-entry results, resulting identities where known and affected directories. |

`EntryRef` binds an opaque entry ID to root, parent identity, native basename, object identity, type and change version. Keep native names in the file service and open handles in the filesystem adapter. Escape control characters and distinguish non-UTF-8 names for display; never round-trip a display string as a path. Distinguish hard links by directory entry. Scope selections to their owning session and view stack entry. Only the explicit handoff can cross plugins. A staged selection survives a fresh activation through revalidation and new bindings.

Recheck resolved roots, [exclusions](configuration.md#example-configuration), OS consent and both endpoints at use. Reject symlink loops and escapes; allow traversal only to verified in-scope targets. Withhold mutations on symlinks, special files and roots. Use parent-relative operations with verified handles where supported; withhold unsafe operations when identity or containment cannot be established.

## Publish a directory and inspect a file

1. Use `ListDirectory` on workers. Bind cursors to caller scope, directory generation, filter, hidden policy and ordering. Give every read attempt, including replacements, a fresh `RequestStamp`. Cancel superseded work. On generation change discard old pages and requery around the surviving anchor.
2. Check the request, registration, directory snapshot and grants. Publish ordered `Rows` and private immutable bindings together. Bind actions to the exact entry or manager state, retaining large selections and plans by opaque reference. Invalidate affected bindings when targets, marks, staged sources, approved inputs or versions change. `Session::activate` takes only the displayed selection and any submitted controls. Reject stale actions with `stale_view`.
3. [Navigate locally](core.md#action-effects-and-navigation) to the chosen directory or tab with its saved filter. Keep the previous state available on failure. Accept typing immediately while loading. Cycle layouts locally; request missing parent or hierarchy data only when needed. Preserve the caret and scroll across mark updates.
4. After the [preview dwell](ui.md#preview) on a row, resolve its private reference for `preview` and `ReadFilePreview`. Apply [File Search's limits](plugin-file-search.md#inspect-a-match), including metadata by default above 16 MiB. Never execute a file to preview it. On highlight, tab or version change cancel the old read. Accept one bounded whole preview only for the current request, tab, entry and version.

## Review and apply changes

| Operation | Required access and behavior |
|---|---|
| Open / Reveal | `os:open` plus scoped target access. Bind `Open(target)` directly for a leaf; share [File Search's reveal adapter](plugin-file-search.md#act-on-the-selected-file). Offer **Open containing folder** by name if selection is unavailable. Respect focus handoff. |
| Copy | `fs:read` on sources and `fs:write` at destination. Copy regular files to exclusively created temporary siblings, verify the source version and completed write, then publish without replacement. Never remove an original. |
| Move / Rename | `fs:write` on both endpoints, in addition to browsing access. Use same-filesystem, no-replace rename. On cross-device move offer a separately reviewed Copy; leave the originals in place. |
| Move to Trash | `fs:trash` on every source. Use macOS Trash or a qualified Linux desktop trash implementation. If unavailable, withhold the action. Never fall back to permanent deletion. |

1. **Prepare.** Use separate non-mutating actions for staging and planning. For Rename collect one basename in a labeled field outside search. Reject empty names, `.`, `..`, separators, NUL and platform-invalid or overlong names. Preserve the draft on error. Reject duplicate destinations, source aliases, moves into descendants and writes outside scope. For directory operations require a bounded, fully authorized traversal, including hidden descendants; fail closed on excluded, unreadable or unsupported children. Start with regular files. Enable directory copies only with verified recursive staging and exclusive publication of the completed tree.
2. **Resolve conflicts.** Compare using destination filesystem case and normalization semantics. Show both names and offer **Skip**, **Choose Another Name** or **Cancel**. Replan on each submitted change. Never overwrite, merge folders or silently choose a suffix. Disable Apply if unresolved or all skipped. If a collision appears after review, fail that entry safely and require a new plan.
3. **Authorize.** Publish a review with each source, destination, operation and skip. Bind `apply-copy`, `apply-move`, `apply-rename` or `apply-trash` to the immutable plan and version. Require explicit Apply for copy. Declare move, rename and trash destructive. The host resolves the entire plan and obtains [single-use desktop confirmation](core.md#action-validation-and-errors) **before** calling the commit handler. Focus Cancel first. Expire the plan and approval within 60 seconds or the earlier deadline. Changing any input voids approval. Never prompt mid-handler.
4. **Commit once.** Allow one mutation per session; suppress repeats and report `busy` on overlap. Consume the plan once. Recheck access and identity before each entry's change. Verify disk identity, names and containment off the invalidation lock, holding a verified parent-relative open handle where supported. Then run the core's brief zero-I/O [in-memory commit](core.md#commit-at-most-once) and consume a separate `CommitPermit` for that entry. Release the lock before executing the OS filesystem mutation. Cancellation before the first commit performs no write. Show progress in current snapshots. Check cancellation between copy chunks and before publication. Stop starting new entries on cancellation, revocation, deadline or failure. Await the current outcome where possible. Clean up only verified private staging artifacts when authorized.
5. **Reconcile.** Report `applied`, `skipped`, `failed`, `unstarted` or `outcome_unknown` per source. Keep completed work; a batch has no atomic rollback. Invalidate both directory generations, withdraw [stale File Search hits](plugin-file-search.md#keep-results-current) and refresh affected tabs. Settle the `OperationId` once even after dismissal; apply feedback and at most one final refresh only to the current view. Clear consumed staging. Offer fresh review of known failures and unstarted entries only. For uncertain results show where to verify; never replay, including after restart. Recover trashed items through the system Trash.

## Recover from external changes

- Watch open directories through the scoped file service, independently of system search. Respect the shared OS watch budget. On overflow or lost coverage mark affected snapshots stale, disable unsafe actions and rescan on demand and tab activation. If the current directory disappears, offer the nearest verified ancestor or **Choose Root**. A vanished highlight may move to a neighbor; its action never does.
- On revocation immediately remove affected rows, counts, marks, previews and staged data across **all** tabs. Cancel pending reads, plans and prompts. Distinguish unavailable support from denied access; offer settings or Retry for safe reads. A refused write leaves authorized browsing available.
- Drop all manager state on pop or session close. Keep paths, filters, previews, plans and filenames out of default logs and [ranking history](search.md#learning-from-selections). Do not persist a transfer queue.

## Staged implementation

1. **Prerequisite:** Deliver File Search browsing, scoped directory pages, stable selections, preview cancellation and watcher recovery. Test the shared services against fake adapters before adding a second consumer.
2. **Read-only manager:** Add the desktop command, handoff, Miller/list navigation, filters and per-tab restoration. Verify with the control listener disabled. Add marks and view actions for empty directories. Use supported [controls](plugins.md#view-model); withhold flows missing required controls.
3. **File operations:** Share rename and trash planning with File Search. Add staged copy/move, conflict review, same-volume publication and per-entry reporting. Gate recursive operations separately on bounded traversal and recovery tests. Qualify protected folders and Trash on signed macOS builds.
4. **Linux:** Run shared tests from the first stage. Qualify real desktops on [GNOME Wayland, KDE Wayland and X11](performance.md#platform-qualification) with native names, watch exhaustion, volume boundaries, focus, reveal and trash failures. Keep unqualified actions disabled. Windows is a separate future target.

## Glossary

### Choosing sources

**Manager tab**:
An independent place to browse within one File Manager view. For example, one tab can show Downloads while another shows Design.

**Mark**:
An entry chosen for a group operation in one tab and directory. A mark survives filtering the entry out of sight, while Open and Reveal still apply only to the highlighted entry.

**Staged sources**:
The exact files chosen for a copy or move, kept together across tabs until a destination is chosen and the operation is resolved or cleared. Staging leaves both the files and the clipboard untouched.

**Destination**:
The current directory when the user chooses Copy Here or Move Here. A highlighted subfolder becomes the destination only after the user enters it.

### Reviewing changes

**File plan**:
A proposal listing the operation, sources, destinations where applicable and any skipped entries. Changing a destination name creates a new proposal for review.

**Name conflict**:
A proposed destination name that would collide with another entry. If Design already contains `panel.png`, the incoming file can be skipped or given a different name such as `panel-v2.png`.

**Per-entry report**:
The outcome for each source in a batch. If the second copy fails, the first may already be complete and the third still unstarted; a skipped entry was deliberately left out.

Also used here:

- [Directory entry and Traversal](plugin-file-search.md#glossary) from File Search.
- [Core terms](core.md#glossary): Action selection, Action binding, Commit, Confirmation, Capability and Unknown outcome.
- [UI terms](ui.md#glossary): Highlight, Preview and Reveal. [Desktop-only command](protocol.md#glossary) covers the whole manager.

## Performance

Use the [shared benchmark protocol](performance.md#benchmark-protocol) on a warm desktop. These are proposals. Count only current rows; exclude loading placeholders. Record unobservable presentation as unmeasured.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Enter a warm local directory with 1,000 entries | `→` keydown in Miller results → first presented page of 100 current entries | < 50 ms |
| Filter 10,000 cached directory entries | Core receives `Session::query` → first 100 matches ready for display, including policy and queueing | < 15 ms |
| Preview a 64 KiB local UTF-8 file | Stable highlight → first readable frame, including the dwell | Meets the [lazy preview target](ui.md#performance) |

Warm the directory snapshot and filesystem cache for the first case. Report cold enumeration, first uncached preview, confirmation time and transfer throughput separately. Repeat during a [slow system search](performance.md#responsiveness-under-load) and a large copy. Record missed frames and cancellation delay.

## Testing

- Stage a move, resolve a conflict and replace the source during confirmation. No replacement moves and no existing file is overwritten. Each entry is reported separately. Reopening never replays a move.

- Open a File Search hit beyond page one, change tabs and pop. Restore the original search and caret. Replace the hit before handoff or grant only `fs:index`: stay in Search. Verify CLI, MCP and targeted `ui.open` cannot reach the manager.
- Under each Vim setting, press `Ctrl+K` / `Ctrl+J` mid-filter and in results on both desktops. Preserve the caret and query. Compose `hjkl` in Rename, then cancel. No navigation or write. In Normal verify `l` leaves a file unopened and `→` opens it once.
- Mark two entries, filter one out, stage both and move to an empty folder in another tab. Switch during preview delivery. Reject the late preview, keep both marks visible in review and refresh both directories exactly once per accepted effect.
- Change a page during a rescan, exhaust Linux watches and remove the current folder. Reject the old cursor and action. Revoke a root while a tab is inactive and a prompt open. No cached names, previews or approval survive.
- Test hard links, non-UTF-8 names, symlink escapes, case-only collisions, an excluded descendant and a destination created after approval. No unauthorized entry changes or overwrite. A cross-device move leaves the source intact.
- Cancel Trash, swap a source during confirmation and remove Trash support. Verify zero destructive dispatches in each case. Fill the disk on the second copy of three: report the first applied, second failed and third unstarted. Lose a move acknowledgement and restart: no retry or duplicate dispatch.
