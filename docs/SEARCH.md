# Search, apps, files and calculations

[Dwight docs](README.md) · [Glossary](domain.md) · Planned

Start in [Root Search](#root-search). Type `term` to [find an app](#app-launcher), `fs LayoutEngine` to [search files](#file-search) or `12 +` to [start a calculation](#calculator). See [keyboard shortcuts](PALETTE.md#keyboard-shortcuts) for selecting results and opening actions.

## Root Search

**One edit, one route.** The core [selects one command or searches locally](#routing-a-query). Ordinary typing starts zero plugin searches.

| Input or action | What runs | What appears |
|---|---|---|
| `term` | Core catalog lookup | Matching apps and commands, such as Terminal |
| `search file` | Core catalog lookup | **Search Files**, **Search File Contents** |
| `directory` | Core catalog keyword lookup | **Search Folders** |
| Select **Search Folders** and type `abc` | File Search in a dedicated view | Matching folders |
| `fs abc` | File Search receives `abc` | Only matching names from the authorized index |
| `fs 2+2` | File Search receives `2+2` literally | Matching names, even though the argument looks like arithmetic |
| `12` | Core catalog lookup | Matching apps and commands |
| `12 +` or `12+` | Calculator receives the whole input | “Calculator · Enter a number to add” |
| `12 + 3` | Calculator | `15`, ready to copy |
| `= 32% of 540` | Calculator receives `32% of 540` | `172.8` |

The [current objective](ROADMAP.md#current-objective) includes app rows and all three File Search commands. Calculator examples describe routing when that plugin is registered. A disabled registration keeps its reservation.

### How the core index works

`@core/root-search` uses one [command registry](CORE-DATA-MODEL.md#command-registration) and one in-memory catalog. The registry reserves prefixes. The catalog indexes enabled commands and their permitted items by stable ID:

- **Static discovery:** Index titles, aliases and keywords from manifests without starting native plugins. [File Manager](plugins/FILE-MANAGER.md) and [GIF Picker](plugins/GIF-PICKER.md) contribute only command metadata. File Search keeps its [filename index](plugins/FILE-SEARCH.md#persistent-filename-index) private.
- **Published items:** Approved linked sources [replace their own rows atomically](CORE-DATA-MODEL.md#app-catalog) via [`PublishCatalog`](PLUGINS.md#typed-host-operations), independently of typing. App Launcher publishes installations. Never index `query` replies, previews or submitted text.
- **Desktop metadata:** For Snippets and Quicklinks the host restricts the same operation to opted-in IDs, titles and keywords, visible only on desktop. Replace at startup and after saved changes. Withdraw immediately on opt-out or disable. Exclude templates, bodies and field values.

Check caller scope before discovery, matching, dispatch and delivery, including cache hits. Root Search defaults to `compact`; users can choose `list` or `preview` where supported.

### Routing a query

For each nonempty committed Root Search edit, take the first matching route below. Ignore unfinished IME composition. Empty input clears the search; optional widgets can run only while it stays empty.

1. **Literal prefix.** Match a [registered token](PLUGINS.md#root-search-strategies) case-sensitively at the start, followed by one ASCII space: `fs `, `= `, `: ` or `> `, for example. Strip that prefix once. Preserve the rest verbatim, including extra spaces. Never route the argument again. `fs` and `fsharp` are catalog text; `fs ` and `fs a` select File Search but need more input.
2. **Variable prefix.** When registered, the resident’s [Calculator rule](plugins/CALCULATOR.md#how-expression-recognition-works) matches a leading decimal number (optional sign, ASCII digits, optional `.` and fractional digits), zero or more ASCII spaces and one of `+`, `-`, `*`, `/`. Stop at the operator without evaluating anything. Send the **whole input**, even `12 +`. A leading sign belongs to the number: `-42` stays local.
3. **Local catalog.** Match permitted command metadata and published items only. Even after a pause or miss, no plugin receives the text. Selecting a command opens its view or prompts for inputs. Start its filter empty unless the user explicitly passes an argument.

A reserved prefix stays exclusive on disable, denial, incomplete input, failure, timeout or zero results. Show that state without trying another route.

### Scheduling a command

Before dispatch, check the live registration, grants, availability and `min_chars` on the routed argument in grapheme clusters. Third-party routes require separate local approval per command and prefix. Call only the selected read-only `query` with the argument, limit and remaining budget. Host defaults are two graphemes, ten rows and 50 ms including queueing, subject to caps.

Cancel obsolete reads. Give [each attempt](CORE-DATA-MODEL.md#running-a-query) a fresh `RequestStamp`, including replacements for unchanged text within the original deadline. Validate registration, source snapshots and policy independently before publication. Defer catalog additions and reordering until the next edit or explicit refresh. Immediately withdraw revoked data and invalidate changed bindings. A replacement becomes selectable only after a fresh search.

### Ranking and fallback actions

Score catalog titles, aliases and keywords locally with [eligible ranking history](#learning-from-selections). Break ties by canonical command and item ID. Preserve a command’s row order without re-filtering, or show its answer or non-actionable message directly.

When the catalog has no strong match, the core may offer a local **Search Files for “abc”** row. Only explicit activation supplies `abc` to File Search.

### Matching a large catalog

Use the [scheduling benchmarks](PERFORMANCE.md#scheduling-decisions) to choose where to run `nucleo-matcher`.

For larger catalogs and 100,000 indexed paths in File Search, score candidates once, keep the best page and check cancellation between batches. Add a pre-filter only if measured costs justify it. Reject only impossible matches under identical normalization. Verify order against exhaustive matching, including accents, mixed case and non-Latin text.

### Learning from selections

For example, someone who regularly chooses Terminal for `ter` may prefer it over another matching app. Track two independent signals: **frecency** combines frequency and recency across queries; **query affinity** reflects which result the user chooses for a particular prefix. Both decay over time. An explicit alias match takes precedence over learned preferences.

Learn at most once per eligible, explicit desktop selection. For installed apps, wait for confirmed `Opened`. When non-sensitive static commands become eligible, require equivalent confirmation that the command opened. Submission alone never trains the ranker.

Store affinity as the matched field ID and normalized prefix length per item. Forget it on field change. Skip unrepresentable fuzzy input. Never retain raw queries, paths, arguments or private content. Rank in memory and persist to SQLite off the input path.

The local CLI receives personalized results for permitted entries but never trains. MCP neither reads nor trains. [Disabling history](CONFIGURATION.md#settings-and-local-data) removes both signals from ranking. Disabling or clearing history [invalidates pending learning](CORE-DATA-MODEL.md#learn-save-and-clear) via `HistoryEpoch`. Clearing also erases persisted data and prevents queued writes from restoring it.

### Explaining a ranking

The planned [`dwight explain ter --json`](CLI.md#explain-a-search-result) command uses the same matcher, ranking inputs and tie-breaks as local catalog search. For each returned row, show its stable ID, matched field, match class, priority, lexical score, frecency and affinity contributions, final score and tie-break key. Include the catalog generation so two runs can be compared. For a fixed snapshot, clock and history, the explanation must reproduce the displayed catalog order.

Calculate these details from the actual catalog scoring pass. Do not call plugins, reveal filtered candidates, expose stored history or record an explanation in logs.

## App Launcher

Press `Enter` to open the selected app or switch to it.

`plugins/app-launcher` — `@builtin/app-launcher` · [App Launcher spec](plugins/APP-LAUNCHER.md)

- **Default Layout:** `compact` (in Root Search); dedicated command supports `list` and `preview` (showing bundle metadata, memory, PID, version).
- **Index:** App Launcher discovers installations through `dwight-os` at startup and on changes. Each [replacement snapshot](#rebuilding-an-index) binds the internal `LaunchApp(app_id, version)` to an exact installation. Recheck it on disk before launch.
- **Capabilities:** `os:apps:read`, `os:apps:launch`, `os:process:manage`, `os:open`, `clipboard:write`.
- **Behavior:** Discover apps through the [platform adapters](ARCHITECTURE.md#desktop-integrations). On Linux, resolve `.desktop` entries by desktop file ID in XDG precedence order, honor visibility rules for the active desktop and launch through a desktop-entry-aware API. Show running indicators only when the OS can establish that state.
- **Actions:** Open/Focus (`Enter`), Reveal in file manager (`Shift+Enter`). Later actions include Quit, Force Quit, Hide, Restart, Copy Path and Copy Bundle/App ID. Offer only operations available for that app and desktop.
- **CLI / MCP:** `dwight run app-launcher:open "Ghostty"` · `dwight_apps_list` / `dwight_app_launch`.

## File Search

Search by name, browse a directory or opt into content search.

`plugins/file-search` — `@builtin/file-search` · [Plugin spec](plugins/FILE-SEARCH.md)

- **Default Layout:** `preview` (Telescope 2-pane)
- **Supported Layouts:** `preview`, [`miller`](PALETTE.md#miller) (Yazi 3-pane), `list`, `compact`
- **Capabilities:** `fs:index`, `fs:read`, `fs:write`, `fs:trash`, `os:open`, `clipboard:write`.
- **Engine:** File Search owns a [persistent filename index](plugins/FILE-SEARCH.md#persistent-filename-index), watches for changes and ranks matches. It can optionally query [existing OS indexes](plugins/FILE-SEARCH.md#existing-os-indexes). The core receives only bounded pages of permitted results.
- **Modes & Filters:** Filename fuzzy mode (default), Path/Directory traversal mode (triggered by typing `~/`, `/`, or switching to `miller`), Content grep mode; [filter menu](../design/dwight-ui-design.md#44-badges-and-filters) (`All`, `Folders`, `Code`, `Documents`, `Images`, `Recent`).
- **Root Search Integration:** Index [three file commands](plugins/FILE-SEARCH.md#command-registration). `fs ` triggers a filename query only, minimum two graphemes, up to 20 ranked names in 50 ms. With results focused, `→` on a folder opens `miller` rooted at that directory. The same action is available from the Action Panel.
- **Actions:** Open (`Enter`, or descend into folder in `miller`), Reveal in file manager (`Shift+Enter`), Open With…, Open in Terminal/Editor, Copy Path, Copy File, Quick Rename, Move to Trash, Cycle supported layouts (`Mod+L`). If selection in the file manager is unsupported, offer “Open containing folder” by name.
- **CLI / MCP:** `dwight files <query> [--content] [--dir <path>] --json` · `dwight_file_search` / `dwight_file_preview`.

**Open in File Manager** is a separate desktop action for [organizing files across tabs](plugins/FILE-MANAGER.md#start-here-or-from-file-search). It opens Dwight's manager with a single verified selection. `→` still browses inside File Search and `Shift+Enter` still reveals in the system file manager.

### Rebuilding an index

Each query reads one permitted snapshot per source. Keep it searchable while a worker builds a replacement. Show initial indexing progress without blocking input.

- **Small catalogs:** App Launcher marks a scan dirty on changes and rescans before publishing. Add incremental reconciliation only if churn delays publication or makes rescans too costly.
- **Private filename index:** File Search reconciles a bounded queue of changes before publication. On overflow, scan failure or scope change discard the incomplete replacement and retry with backoff.

Recheck registration and scope at atomic handoff. Drop late results and stale cursors. Even mid-scan, revocation immediately removes affected rows and cached previews and cancels uncommitted actions. Recheck targets at dispatch and [commit](CORE-DATA-MODEL.md#commit-exactly-once).

### Switching files during a lazy preview

Moving from A to B retires A’s [preview request](PROTOCOL.md#session-state-and-streaming) immediately. Cancel the read and discard late results even if B is still loading. After 25 ms on B, request one bounded preview. Deliver it whole, checking the current request, selection, file version and grants even on cache hits. Defer chunks until media size or measured cost requires them.

![Selecting B cancels preview 41 for A. After 25 ms, request 42 starts. A’s late preview is discarded and only B appears.](images/preview-selection.svg)

## Calculator

Type `12 +` for guidance, then `3` and press `Enter` to copy `15`. Deleting the operator back to `12` returns to the catalog. For expressions that start differently, use `= `, as in `= 32% of 540`. The examples below show the expression received by Calculator. See [arithmetic and percentages](plugins/CALCULATOR.md#arithmetic). `Shift+Enter` can [paste into the previous app](PALETTE.md#focus-recovery-and-accessibility) when the target is verified.

`plugins/calculator` — `@builtin/calculator` · [Plugin spec](plugins/CALCULATOR.md)

- **Default Layout:** Inline Root Hero Card in `compact`; dedicated history/breakdown view in `list` or `preview`.
- **Supported Layouts:** `compact`, `list`, `preview`
- **Capabilities:** `clipboard:read`, `clipboard:write`, `os:paste`, `network:rates` (optional background rate refresh).
- **Parser & Evaluator (Pure Rust):**
  - **Arithmetic & Scientific:** Precedence, parentheses, exponents, roots, trig, logs, constants, bitwise & radix conversions (`0xff to dec`, `42 in bin`).
  - **Percentages:** `32% of 540`, `120 + 18%`, `85 is what % of 200`.
  - **Units:** Length, mass, temperature, volume, area, speed, data sizes (`10ft in m`, `72F to C`, `250MB in GiB`).
  - **Currency:** Fiat + optional crypto (`$150 in EUR`, `4500 JPY to USD`) with cached rates and a plain-text timestamp. Offline conversions require a populated cache; show the rate age or return `rates_unavailable` when missing. Other calculations work offline.
  - **Time Zones & Date Math:** `5pm ldn in sf`, `now in tokyo`, `3 weeks from today`, `days until Dec 31`, Unix epoch conversions.
- **Actions:** Copy Result (`Enter`), Paste into Active App (`Shift+Enter`), Copy Full Expression, Copy Raw Value, Open History (`list`).
- **CLI / MCP:** `dwight calc "32% of 540"` · `dwight_calculate`.
