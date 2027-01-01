# Search, apps, files and calculations

[Dwight docs](README.md) · [Glossary](domain.md) · Planned

Start in [Root Search](#root-search). Type `term` to [find an app](#app-launcher), `f LayoutEngine` to [search files](#file-search) or `= 32% of 540` to [calculate](#calculator). See [keyboard shortcuts](PALETTE.md#keyboard-shortcuts) for selecting results and opening actions.

## Root Search

The core combines its command and item catalog with results from permitted live providers. A command's [search strategy](PLUGINS.md#root-search-strategies) is `catalog`, `live` or `hybrid`. [Phase 1a](CORE-DATA-MODEL.md#sessions-and-snapshots) matches installed apps and shows Calculator answers. Static command rows and manifest aliases arrive with Phase 2 command views.

`@core/root-search`

- **Default Layout:** `compact` (user-overridable to `list` or `preview`).
- **Static discovery:** Index enabled command titles, aliases and keywords from manifests without launching plugins. Selecting a command opens its view or asks for the declared invocation inputs. A search match alone never executes a mutation.
- **Published items:** A linked plugin with an approved [catalog source](CORE-DATA-MODEL.md#app-catalog) can publish stable, actionable rows. Index them by command and item ID, apply caller scope before matching and route actions back to the owner. App Launcher uses this path. Never add arbitrary `query` replies, previews or submitted text to the index.
- **Desktop command matches:** [File Manager](plugins/FILE-MANAGER.md) and [GIF Picker](plugins/GIF-PICKER.md) contribute only static command metadata. Never forward a root edit to either plugin, prefill their filters or search a GIF provider from root.
- **Desktop metadata:** Snippets and Quicklinks use [`PublishMetadata`](PLUGINS.md#typed-host-operations) to replace their internal metadata snapshot of opted-in IDs, titles and keywords at startup and after committed edits. Match locally, keep the snapshots out of CLI and MCP results, and invalidate entries immediately on opt-out or disable. No template, body, field value or live query crosses this interface.
- **Live providers:** For `live` and `hybrid`, `mode = "off"` (default) sends no text. `prefix` mode receives only the text after its trigger. `live` mode may receive unprefixed edits too. Third-party providers require a separate user opt-in per command and mode explaining what text they receive. Installation or MCP publication grants no live access. Turning off live calls leaves authorized catalog matches available.
- **Routing:** Resolve the longest explicit prefix first (`= ` calculator, `f ` files, `: ` emoji, `> ` system commands). Reject duplicate trigger assignments. A prefix routes exclusively to that permitted provider; a denied or unavailable provider never falls through to another. Apply `min_chars` to the remaining text in grapheme clusters. For regular searches, apply policy before sending text to any live provider. Empty queries run only explicitly enabled widgets.

### Scheduling live providers

For a nonempty query without an explicit prefix, start local matching on every committed edit. Search the in-memory app and command catalog and run the eligible local calculator immediately. Publish available results as they arrive. Mark `local_complete` once the in-memory catalog and local calculator finish or hit their deadlines. Adapter-backed built-ins and external providers never delay `local_complete` or participate in [queued activation](PALETTE.md#fast-typing-and-activation).

For unprefixed third-party searches and adapter-backed or expensive built-in live providers, wait for a short typing debounce (**100 ms without another edit**, or a configured override) before dispatching the query so rapid typing does not hammer native OS frameworks or external plugins on every character. A new edit resets the timer and cancels superseded reads. An explicit prefix skips the delay and routes exclusively to the selected provider. Recheck permission and minimum length at dispatch in both cases.

Call `query` with `scope = "root"`, the active root layout and the remaining budget. The provider's `supported_layouts` apply when opening its dedicated view. The initial limits are:

| Limit | Behavior |
|---|---|
| Per provider | Default to two characters, ten rows and 50 ms unless overridden. Start the deadline when the provider becomes eligible after any typing delay. Queue time counts. |
| Third-party work per revision | Run at most four calls concurrently and merge at most 20 third-party rows. Dispatch in configured order. Enforce the cap in that order even when replies arrive out of order. |
| Late work | Skip expired queued calls. Ignore stale replies and report partial results on timeout. A slow provider cannot hold up an app launch. |

### Ranking and fallback actions

| `ranking` | Merge rule |
|---|---|
| `host` | Match titles, aliases and keywords with `nucleo`. Apply [local ranking history](#learning-from-selections) only to eligible app and command matches. |
| `provider` | Preserve provider order in its labeled section, without re-filtering or comparing scores across plugins. |
| `answer` | Accept at most one exact answer, including its original expression and value. Place it in the hero slot without fuzzy filtering. `32% of 540` therefore retains `172.8`. |

Show an exact answer first, then host matches, then provider sections in configured order, then fallbacks. Break ties by canonical command and item ID. Give the built-in calculator first priority for competing answers. Only explicitly opted-in live providers can contribute unprefixed results. File Search requires at least two characters.

- **Root Widget Slot:** Optional compact cards at the top of Root Search when the input is empty (e.g., [Calendar](UTILITIES.md#calendar)’s next meeting countdown).
- **Fallback Commands:** Configurable bottom fallback actions when no strong match exists (e.g., "Search Files for `<query>`", web search templates).

### Merging hybrid results

For example, a project picker publishes two pinned projects and responds to `dwi` with one pin and three other projects. Show the pin once and add the three new matches, subject to the limit.

1. Match the authorized catalog immediately. Schedule the live part under the [same routing rules](#root-search) as a live-only command. For an explicit prefix, restrict both paths to its command and use the stripped text. Never wait for live work to mark local matching complete.
2. Keep the two sets separate for this revision. Validate each set and filter by scope before merging. Deduplicate by `(plugin_id, command, item_id)` before applying the command's combined row limit. Catalog hits get first claim on that limit. Fill remaining places with unique live hits in provider order for `provider` or core score order for `host`. Then apply [display ranking](#ranking-and-fallback-actions): host-ranked survivors compete with other host matches; provider-ranked survivors stay in their own section. Arrival order never breaks ties.
3. If both copies have identical action bindings, keep the catalog row and its generation. On conflicting bindings, invalidate that item, cancel pending activation and require a fresh consistent result. Never combine one copy's label with another's action. Equal titles with different keys remain distinct.
4. On timeout keep authorized catalog hits and mark the live part incomplete. A new revision drops all live rows. A catalog change invalidates affected bindings and outstanding hybrid work; rerun against the new generation within the original deadline. Live replies never update the catalog.

**Open design question: when should the list change?** The current [streaming behavior](#scheduling-live-providers) gives a repeatable final order, but a late reply can still move visible rows. One proposal is to show local matches together at `local_complete`, then buffer additional results behind **Show more results** in a fixed footer. If there are no local matches, show one combined page when eligible providers finish or expire. An explicit `f term` would show File Search's first page directly. In all cases a new edit discards buffered results, and lost access or a changed target invalidates the affected binding immediately.

### Matching a large catalog

Benchmark stock `nucleo` before adding a custom pre-filter. Use 500 app and command rows in the core and 100,000 indexed paths inside File Search. If a pre-filter is needed, normalize searchable fields and precompute inexpensive character filters at index time, and at query time discard only candidates that cannot match under the exact same normalization rules as `nucleo`. If a filter cannot decide, keep the candidate. Score surviving candidates once and retain the best results in a bounded collection sized to the requested page. Check for cancellation between batches.

Apply the same approach to indexed filenames. Keep file contents, media decoding and remote lookups out of this pass. Verify the optimized order against an exhaustive match on the [benchmark fixtures](PERFORMANCE.md#benchmark-protocol), including accents, mixed case and non-Latin text.

### Learning from selections

For example, someone who regularly chooses Terminal for `ter` may prefer it over another matching app. Track two independent signals: **frecency** combines frequency and recency across queries; **query affinity** reflects which result the user chooses for a particular prefix. Both decay over time. An explicit alias match takes precedence over learned preferences.

Only learn from successful, explicit desktop selections of installed apps and non-sensitive static commands. For affinity, store the matched catalog field ID and normalized prefix length, scoped to the selected item. Forget that association if the field changes. Skip free-form fuzzy input that cannot be represented this way. Do not retain raw queries, paths, arguments or private content. Keep ranking inputs in memory and persist updates to local SQLite off the input path.

The local CLI receives personalized results for permitted catalog entries without training the ranker. MCP neither reads nor updates history. [Disabling history](CONFIGURATION.md#settings-and-local-data) removes both signals from ranking. Clearing history also erases both stores and discards queued writes.

### Explaining a ranking

The planned [`dwight explain ter --json`](CLI.md#explain-a-search-result) command uses the same matcher, ranking inputs and tie-breaks as local catalog search. For each returned row, show its stable ID, matched field, match class, priority, lexical score, frecency and affinity contributions, final score and tie-break key. Include the catalog generation so two runs can be compared. For a fixed snapshot, clock and history, the explanation must reproduce the displayed catalog order.

Calculate these details from the actual scoring pass. Do not launch live providers, reveal filtered candidates, expose the stored history or record an explanation in logs. Scores apply within host-ranked results; exact answers and provider sections follow the [placement rules](#ranking-and-fallback-actions).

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
- **Root Search Integration:** `live`, minimum two graphemes, up to 20 provider-ranked names in 50 ms. `f ` skips the typing delay. Unprefixed matches require opt-in. With results focused, `→` on a folder opens `miller` rooted at that directory. The same action is available from the Action Panel.
- **Actions:** Open (`Enter`, or descend into folder in `miller`), Reveal in file manager (`Shift+Enter`), Open With…, Open in Terminal/Editor, Copy Path, Copy File, Quick Rename, Move to Trash, Cycle supported layouts (`Mod+L`). If selection in the file manager is unsupported, offer “Open containing folder” by name.
- **CLI / MCP:** `dwight files <query> [--content] [--dir <path>] --json` · `dwight_file_search` / `dwight_file_preview`.

**Open in File Manager** is a separate desktop action for [organizing files across tabs](plugins/FILE-MANAGER.md#start-here-or-from-file-search). It opens Dwight's manager with a single verified selection. `→` still browses inside File Search and `Shift+Enter` still reveals in the system file manager.

### Rebuilding an index

The core owns the searchable generation of App Launcher's published items. File Search owns its filename generations privately. Each owner follows the same replacement rules. A query reads one consistent snapshot per source. A rescan must leave the current permitted generation searchable.

1. A worker builds a replacement from the current roots and exclusions. Track changes that arrive during the scan in a bounded queue. Coalesce repeated rescan requests.
2. Reconcile queued additions, renames and deletions before publishing. If the queue overflows, the scan fails or the scope changes, discard the incomplete replacement and schedule a fresh scan with backoff. Keep serving the last valid data under current permissions.
3. Atomically replace the published generation and apply subsequent events to it. Drop late results from retired generations, refresh affected views and invalidate stale paging cursors. Keep the selected key when it still exists. Reclaim old snapshots when readers finish.

Revocation takes effect immediately, even during a scan. Remove affected rows and cached previews, cancel pending actions and recheck targets on dispatch. If no index exists yet, report indexing progress and let other sources answer.

### Switching files during a lazy preview

When the highlight moves from file A to file B, the palette immediately stops accepting chunks for A. Cancellation saves work, but a chunk may already be in transit. The [preview request ID](PROTOCOL.md#session-state-and-streaming) lets the palette discard it even if B is still loading.

![After 25 ms on file B, the palette requests preview 42. A late chunk for file A’s cancelled request 41 is discarded. Only the ordered chunks for B appear in the preview.](images/preview-selection.svg)

## Calculator

Type an expression and press `Enter` to copy the answer. Phase 1a supports [arithmetic and percentages](plugins/CALCULATOR.md#phase-1a-arithmetic). From 1b, `Shift+Enter` can [paste into the previous app](PALETTE.md#focus-recovery-and-accessibility) when the target is verified.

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
