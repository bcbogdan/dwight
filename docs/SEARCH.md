# Search, apps, files and calculations

[Dwight docs](README.md) · [Glossary](domain.md) · Planned

Start in [Root Search](#root-search). Type `term` to [find an app](#app-launcher), `fs LayoutEngine` to [search files](#file-search) or `12 +` to [start a calculation](#calculator). See [keyboard shortcuts](PALETTE.md#keyboard-shortcuts) for selecting results and opening actions.

## Root Search

**One edit, one search.** The core checks registered prefixes locally. A match routes to one command. Otherwise Dwight searches its own index, even if the user pauses or nothing matches. Ordinary typing starts zero plugin searches.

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

[Phase 1a](CORE-DATA-MODEL.md#sessions-and-snapshots) covers apps and calculations. Static commands arrive in Phase 2, File Search in Phase 3.

### How the core index works

Root Search uses two in-memory structures:

| Structure | Contents | Example |
|---|---|---|
| [Command registry](CORE-DATA-MODEL.md#command-registration) | Command ID, owner, handler, actions, required permissions and optional prefix rules | Search Files registers `fs `. Calculator has `= ` and a number followed by an operator. |
| Local search catalog | Searchable fields, display metadata and stable references to the owning command and optional item | **Search Files** is a command. **Terminal** is an installation published by App Launcher. |

At startup the core indexes enabled declarations. Approved sources can [replace their own items](CORE-DATA-MODEL.md#app-catalog) in the background. A worker prepares the searchable fields, then the core swaps in the validated snapshot. Searches can continue reading the previous permitted snapshot during a rebuild.

For an ordinary edit, `@core/root-search` filters rows by caller permissions, scores titles, aliases and keywords with `nucleo`, applies eligible [ranking history](#learning-from-selections) and keeps the best matches. SQLite persists ranking history off the input path. File Search maintains its [own filename index](plugins/FILE-SEARCH.md#persistent-filename-index) separately.

- **Default Layout:** `compact` (user-overridable to `list` or `preview`).
- **Static discovery:** Index enabled command titles, aliases and keywords from manifests without launching plugins. Selecting a command opens its view or asks for the declared invocation inputs. A search match alone never executes a mutation.
- **Published items:** A linked plugin with an approved [catalog source](CORE-DATA-MODEL.md#app-catalog) can publish stable, actionable rows. Index them by command and item ID, apply caller scope before matching and route actions back to the owner. App Launcher uses this path. Never add arbitrary `query` replies, previews or submitted text to the index.
- **Desktop command matches:** [File Manager](plugins/FILE-MANAGER.md) and [GIF Picker](plugins/GIF-PICKER.md) contribute only static command metadata. Never forward a root edit to either plugin, prefill their filters or search a GIF provider from root.
- **Desktop metadata:** Snippets and Quicklinks use [`PublishMetadata`](PLUGINS.md#typed-host-operations) to replace their snapshot of opted-in IDs, titles and keywords at startup and after saved definitions change. Match locally, keep the snapshots out of CLI and MCP results, and invalidate entries immediately on opt-out or disable. No template, body, field value or palette query crosses this interface.

### Routing a query

The core chooses one route for each committed edit. Ignore unfinished IME composition. Empty input has no search job; optional widgets can run only while it stays empty.

1. **Literal prefix.** Match a [registered token and one ASCII space](PLUGINS.md#root-search-strategies) at the start, including case: `fs ` files, `= ` calculator, `: ` emoji or `> ` system commands. Strip a matching prefix once and preserve the rest verbatim. `fs` and `fsharp` are catalog text. `fs ` and `fs a` select the file route but need more input. Never parse an argument as another trigger.
2. **Variable prefix.** If no literal matched, check for a leading number, optional spaces and one of `+`, `-`, `*`, `/`. Stop at the operator. This prefix selects [Calculator](plugins/CALCULATOR.md#how-expression-recognition-works) immediately, even before a second operand exists. Keep the **entire input** because the prefix is part of the calculation. The core neither parses the remaining text nor calls Calculator to decide whether to route.
3. **Local catalog.** For everything else, match only permitted command metadata and published items. No plugin receives text, even after a miss. Selecting a command starts a separate operation with its own view and permissions. Its filter starts empty unless the user explicitly passes an argument.

### Scheduling a command

Check registration, approval, grants, availability and `min_chars` in grapheme clusters before dispatch. A recognized route stays exclusive on denial, disable, failure, timeout or no matches. Show the corresponding state. Never try another command or the catalog with that argument.

For a trigger, send one read-only `query` with `scope = "root"`, the root layout, the argument determined above and remaining budget. Default to two graphemes, ten rows and 50 ms including queueing, subject to host caps. A selected command opens its own view with `scope = "command"` and its own layout. These interactive reads are separate from headless `invoke`.

Cancel obsolete jobs on edit. Publish one ordered result set for the active revision, after checking the [expected job](CORE-DATA-MODEL.md#running-a-query). Never append or reorder rows because another search finished. Catalog additions and new ranking signals take effect on the next edit or explicit refresh. Immediately remove revoked data and invalidate unsafe actions without substituting a neighbor. Dedicated views may still page, update previews or reflect their own changes.

### Ranking and fallback actions

| Source | Ordering |
|---|---|
| `host` | Match titles, aliases and keywords with `nucleo`. Apply [local ranking history](#learning-from-selections) only to eligible app and command matches. |
| `provider` | Preserve the selected command's order without re-filtering. |
| `answer` | Show the command's guidance while input is incomplete, then one actionable answer once the expression is valid. |

Break catalog ties by canonical command and item ID. When there is no strong local match, an optional **Search Files for “abc”** fallback is a locally constructed command row. Only activating it supplies `abc` to File Search. Never start a search on highlight or automatically after a pause.

### Matching a large catalog

Benchmark stock `nucleo` before adding a custom pre-filter. Use 500 app and command rows in the core and 100,000 indexed paths inside File Search. If a pre-filter is needed, normalize searchable fields and precompute inexpensive character filters at index time, and at query time discard only candidates that cannot match under the exact same normalization rules as `nucleo`. If a filter cannot decide, keep the candidate. Score surviving candidates once and retain the best results in a bounded collection sized to the requested page. Check for cancellation between batches.

Apply the same approach to indexed filenames. Keep file contents, media decoding and remote lookups out of this pass. Verify the optimized order against an exhaustive match on the [benchmark fixtures](PERFORMANCE.md#benchmark-protocol), including accents, mixed case and non-Latin text.

### Learning from selections

For example, someone who regularly chooses Terminal for `ter` may prefer it over another matching app. Track two independent signals: **frecency** combines frequency and recency across queries; **query affinity** reflects which result the user chooses for a particular prefix. Both decay over time. An explicit alias match takes precedence over learned preferences.

Only learn from successful, explicit desktop selections of installed apps and non-sensitive static commands. For affinity, store the matched catalog field ID and normalized prefix length, scoped to the selected item. Forget that association if the field changes. Skip free-form fuzzy input that cannot be represented this way. Do not retain raw queries, paths, arguments or private content. Keep ranking inputs in memory and persist updates to local SQLite off the input path.

The local CLI receives personalized results for permitted catalog entries without training the ranker. MCP neither reads nor updates history. [Disabling history](CONFIGURATION.md#settings-and-local-data) removes both signals from ranking. Clearing history also erases both stores and discards queued writes.

### Explaining a ranking

The planned [`dwight explain ter --json`](CLI.md#explain-a-search-result) command uses the same matcher, ranking inputs and tie-breaks as local catalog search. For each returned row, show its stable ID, matched field, match class, priority, lexical score, frecency and affinity contributions, final score and tie-break key. Include the catalog generation so two runs can be compared. For a fixed snapshot, clock and history, the explanation must reproduce the displayed catalog order.

Calculate these details from the actual catalog scoring pass. Do not call plugins, reveal filtered candidates, expose stored history or record an explanation in logs.

## App Launcher

Press `Enter` to open the selected app or switch to it.

`plugins/app-launcher` — `@builtin/app-launcher` · [App Launcher spec](plugins/APP-LAUNCHER.md)

- **Default Layout:** `compact` (in Root Search); dedicated command supports `list` and `preview` (showing bundle metadata, memory, PID, version).
- **Index:** App Launcher discovers installations through `dwight-os` on startup and on changes. It publishes a [replacement snapshot](#rebuilding-an-index) of stable IDs, searchable metadata and versioned actions. The core matches the permitted index locally. Root Search never forwards keystrokes to App Launcher.
- **Capabilities:** `os:apps:read`, `os:apps:launch`, `os:process:manage`, `os:open`, `clipboard:write`.
- **Behavior:** Discover apps through the [platform adapters](ARCHITECTURE.md#desktop-integrations). On Linux, resolve `.desktop` entries by desktop file ID in XDG precedence order, honor visibility rules for the active desktop and launch through a desktop-entry-aware API. Show running indicators only when the OS can establish that state.
- **Actions:** Open/Focus (`Enter`) in 1a, Reveal in file manager (`Shift+Enter`) from 1b. Later actions include Quit, Force Quit, Hide, Restart, Copy Path and Copy Bundle/App ID. Offer only operations available for that app and desktop.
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

The core owns the searchable generation of App Launcher's published items. File Search owns its filename generations privately. Each owner follows the same replacement rules. A query reads one consistent snapshot per source. A rescan must leave the current permitted generation searchable.

1. A worker builds a replacement from the current roots and exclusions. Track changes that arrive during the scan in a bounded queue. Coalesce repeated rescan requests.
2. Reconcile queued additions, renames and deletions before publishing. If the queue overflows, the scan fails or the scope changes, discard the incomplete replacement and schedule a fresh scan with backoff. Keep serving the last valid data under current permissions.
3. Atomically replace the published generation and apply subsequent events to it. Drop late results from retired generations and invalidate stale paging cursors. Refresh dedicated views as needed. Keep visible Root Search order stable until the next edit or explicit refresh. Reclaim old snapshots when readers finish.

Revocation takes effect immediately, even during a scan. Remove affected rows and cached previews, cancel pending actions and recheck targets on dispatch. If the chosen index is still building, show its progress. Keep the palette available for another search.

### Switching files during a lazy preview

When the highlight moves from file A to file B, the palette immediately stops accepting chunks for A. Cancellation saves work, but a chunk may already be in transit. The [preview request ID](PROTOCOL.md#session-state-and-streaming) lets the palette discard it even if B is still loading.

![After 25 ms on file B, the palette requests preview 42. A late chunk for file A’s cancelled request 41 is discarded. Only the ordered chunks for B appear in the preview.](images/preview-selection.svg)

## Calculator

Type `12 +` for guidance, then `3` and press `Enter` to copy `15`. Deleting the operator back to `12` returns to the catalog. For expressions that start differently, use `= `, as in `= 32% of 540`. The examples below show the expression received by Calculator. Phase 1a supports [arithmetic and percentages](plugins/CALCULATOR.md#phase-1a-arithmetic). From 1b, `Shift+Enter` can [paste into the previous app](PALETTE.md#focus-recovery-and-accessibility) when the target is verified.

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
