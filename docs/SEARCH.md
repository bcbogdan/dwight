# Search, apps, files and calculations

[Dwight docs](README.md) · Planned

Start in [Root Search](#root-search). Type `term` to [find an app](#app-launcher), `f LayoutEngine` to [search files](#file-search) or `= 32% of 540` to [calculate](#calculator). See [keyboard shortcuts](PALETTE.md#keyboard-shortcuts) for selecting results and opening actions.

## Root Search

The daemon combines a local index with results from permitted providers.

`@core/root-search`

- **Default Layout:** `compact` (user-overridable to `list` or `preview`).
- **Static discovery:** Index enabled command titles, aliases and keywords from manifests without launching plugins. Selecting a command opens its view or asks for the declared invocation inputs. A search match alone never executes a mutation.
- **Live providers:** A command may declare `[commands.root]` with `mode`, `prefix`, `min_chars`, `limit`, `deadline_ms` and `ranking`. Default `mode = "off"` indexes only metadata. `prefix` mode receives only the text after its trigger. `live` mode may receive unprefixed edits too. Third-party providers require a separate user opt-in per command and mode explaining what text they receive. Installation or MCP publication grants no live access.
- **Routing:** Resolve the longest explicit prefix first (`= ` calculator, `f ` files, `: ` emoji, `> ` system commands). Reject duplicate trigger assignments. A prefix routes exclusively to that permitted provider; a denied or unavailable provider never falls through to another. Apply `min_chars` to the remaining text in grapheme clusters. For regular searches, apply policy before sending text to any live provider. Empty queries run only explicitly enabled widgets.
- **Scheduling:** Call `query` with `scope = "root"`, the active root layout and the remaining budget. Here the provider supplies rows to Root Search; its own `supported_layouts` apply only when opening its dedicated view. Use defaults of two characters, ten items and 50 ms for declared providers unless overridden. Enforce the limit and deadline in the daemon, cancel superseded reads and discard late replies. Publish available results immediately. Mark `local_complete` once the manifest/app index and eligible local calculator have finished or hit their deadlines. External providers do not delay this marker or participate in [queued activation](PALETTE.md#fast-typing-and-activation).

### Ranking and fallback actions

| `ranking` | Merge rule |
|---|---|
| `host` | Run `nucleo` once over title, aliases and keywords of unfiltered candidates. Apply SQLite frecency only for local clients with history enabled. |
| `provider` | Preserve provider order in its labeled section, without re-filtering or comparing scores across plugins. |
| `answer` | Accept at most one exact answer, including its original expression and value. Place it in the hero slot without fuzzy filtering. `32% of 540` therefore retains `172.8`. |

Show an exact answer first, then host matches, then provider sections in configured order, then fallbacks. Break ties by canonical command and item ID. Give the built-in calculator first priority for competing answers. Only explicitly opted-in live providers can contribute unprefixed results. File Search requires at least two characters; [Contacts](UTILITIES.md#contacts) requires the user's permission before receiving text.

- **Root Widget Slot:** Optional compact cards at the top of Root Search when the input is empty (e.g., [Calendar](UTILITIES.md#calendar)’s next meeting countdown).
- **Fallback Commands:** Configurable bottom fallback actions when no strong match exists (e.g., "Search Files for `<query>`", web search templates).

## App Launcher

Press `Enter` to open the selected app or switch to it.

`plugins/app-launcher` — `@builtin/app-launcher`

- **Default Layout:** `compact` (in Root Search); dedicated command supports `list` and `preview` (showing bundle metadata, memory, PID, version).
- **Index:** The daemon watches the app catalog and issues a read-only `query` with `scope = "catalog"` on startup and changes. The launcher obtains the catalog through `ListApps` and returns stable app IDs and searchable metadata for host ranking. Typing searches this cached snapshot locally. No user text is passed to catalog queries.
- **Capabilities:** `os:apps:read`, `os:apps:launch`, `os:process:manage`, `os:open`, `clipboard:write`.
- **Behavior:** Discover apps through the [platform adapters](ARCHITECTURE.md#desktop-integrations). On Linux, resolve `.desktop` entries by desktop file ID in XDG precedence order, honor visibility rules for the active desktop and launch through a desktop-entry-aware API. Show running indicators only when the OS can establish that state.
- **Actions:** Open/Focus (`Enter`), Reveal in file manager (`Shift+Enter`), Quit, Force Quit, Hide, Restart, Copy Path, Copy Bundle/App ID. Offer only operations available for that app and desktop.
- **CLI / MCP:** `dwight run app-launcher:open "Ghostty"` · `dwight_apps_list` / `dwight_app_launch`.

## File Search

Search by name, browse a directory or opt into content search.

`plugins/file-search` — `@builtin/file-search`

- **Default Layout:** `preview` (Telescope 2-pane)
- **Supported Layouts:** `preview`, [`miller`](PALETTE.md#miller) (Yazi 3-pane), `list`, `compact`
- **Capabilities:** `fs:index`, `fs:read`, `fs:write`, `fs:trash`, `os:open`, `clipboard:write`.
- **Engine:** The portable baseline is an `ignore`-aware walker, `notify` filesystem watchers and `grep-searcher` for optional content search. Reconcile missed events with a rescan. Spotlight `MDQuery` and Windows Search can supplement this index. All sources honor the same allowed roots and exclusions.
- **Modes & Filters:** Filename fuzzy mode (default), Path/Directory traversal mode (triggered by typing `~/`, `/`, or switching to `miller`), Content grep mode; filter chips (`All`, `Folders`, `Code`, `Documents`, `Images`, `Recent`).
- **Root Search Integration:** Contributes top files/folders when query length ≥ 2. With results focused, `→` on a folder opens `miller` rooted at that directory. The same action is available from the Action Panel.
- **Actions:** Open (`Enter`, or descend into folder in `miller`), Reveal in file manager (`Shift+Enter`), Open With…, Open in Terminal/Editor, Copy Path, Copy File, Quick Rename, Move to Trash, Cycle supported layouts (`Mod+L`). If selection in the file manager is unsupported, offer “Open containing folder” by name.
- **CLI / MCP:** `dwight files <query> [--content] [--dir <path>] --json` · `dwight_file_search` / `dwight_file_preview`.

### Switching files during a lazy preview

When the highlight moves from file A to file B, the palette immediately stops accepting chunks for A. Cancellation saves work, but a chunk may already be in transit. The [preview request ID](PROTOCOL.md#session-state-and-streaming) lets the palette discard it even if B is still loading.

![After 25 ms on file B, the palette requests preview 42. A late chunk for file A’s cancelled request 41 is discarded. Only the ordered chunks for B appear in the preview.](images/preview-selection.svg)

## Calculator

Type a natural-language expression. Press `Enter` to copy the answer or `Shift+Enter` to [paste into the previous app](PALETTE.md#focus-recovery-and-accessibility).

`plugins/calculator` — `@builtin/calculator`

- **Default Layout:** Inline Root Hero Card in `compact`; dedicated history/breakdown view in `list` or `preview`.
- **Supported Layouts:** `compact`, `list`, `preview`
- **Capabilities:** `clipboard:read`, `clipboard:write`, `os:paste`, `network:rates` (optional background rate refresh).
- **Parser & Evaluator (Pure Rust):**
  - **Arithmetic & Scientific:** Precedence, parentheses, exponents, roots, trig, logs, constants, bitwise & radix conversions (`0xff to dec`, `42 in bin`).
  - **Percentages:** `32% of 540`, `120 + 18%`, `85 is what % of 200`.
  - **Units:** Length, mass, temperature, volume, area, speed, data sizes (`10ft in m`, `72F to C`, `250MB in GiB`).
  - **Currency:** Fiat + optional crypto (`$150 in EUR`, `4500 JPY to USD`) with cached rates and timestamp badge. Offline conversions require a populated cache; show the rate age or return `rates_unavailable` when missing. Other calculations work offline.
  - **Time Zones & Date Math:** `5pm ldn in sf`, `now in tokyo`, `3 weeks from today`, `days until Dec 31`, Unix epoch conversions.
- **Actions:** Copy Result (`Enter`), Paste into Active App (`Shift+Enter`), Copy Full Expression, Copy Raw Value, Open History (`list`).
- **CLI / MCP:** `dwight calc "32% of 540"` · `dwight_calculate`.
