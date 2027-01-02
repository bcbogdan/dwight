# Search

[Dwight docs](README.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Planned

How the core turns text typed in Root Search into results: what it indexes, where it sends each edit and how it orders matches. Selecting results and opening actions belong to the [UI](ui.md#keyboard-shortcuts).

## Root Search

**One edit, one route.** The core [selects one command or searches locally](#routing-a-query). Ordinary typing starts zero plugin searches.

| Input or action | What runs | What appears |
|---|---|---|
| `term` | Core catalog lookup | Matching apps and commands, such as Terminal |
| `search file` | Core catalog lookup | **Search Files**, **Search File Contents** |
| `directory` | Core catalog keyword lookup | **Search Folders** |
| Select **Search Folders** and type `abc` | File Search in a dedicated view | Matching folders |
| `fs abc` | File Search matches `abc` using its platform tools | Verified name matches in provider order |
| `fs 2+2` | File Search receives `2+2` literally | Matching names, even though the argument looks like arithmetic |
| `12` | Core catalog lookup | Matching apps and commands |
| `12 +` or `12+` | Calculator receives the whole input | “Calculator · Enter a number to add” |
| `12 + 3` | Calculator | `15`, ready to copy |
| `= 32% of 540` | Calculator receives `32% of 540` | `172.8` |

Root Search opens in `compact`. Users can choose `list` or `preview` where supported.

The [current objective](roadmap.md#current-objective) includes app rows and all three File Search commands. Calculator examples describe routing when that plugin is registered. A disabled registration keeps its reservation.

### How the core index works

`@core/root-search` uses one [command registry](core.md#command-registration) and one in-memory catalog. The registry reserves prefixes. The catalog indexes enabled commands and their permitted items by stable ID.

Each kind of source takes part differently:

| Source | In the catalog | When the plugin receives text |
|---|---|---|
| Command with a usable destination, such as **Search Files**, [File Manager](plugin-file-manager.md) or [GIF Picker](plugin-gif-picker.md) | Title, aliases and keywords only | After the user opens its view or types its prefix |
| Publisher, such as [App Launcher](plugin-app-launcher.md) | One row per published item. The publisher itself adds no command row. | Never while matching |
| Opted-in [Snippets](plugin-snippets.md) and [Quicklinks](plugin-quicklinks.md) | IDs, titles and keywords, visible only on desktop | Never while matching |
| Prefix command, such as [File Search](plugin-file-search.md) (`fs `) or [Calculator](plugin-calculator.md) (`= `, `12 +`) | Command metadata only, never its results | On each edit routed to it |

- **Static discovery** reads command metadata without starting native plugins.
- **Published items:** Approved linked sources [replace their own rows atomically](core.md#app-catalog) via [`PublishCatalog`](plugins.md#typed-host-operations), independently of typing. Never index `query` replies, previews or submitted text.
- **Desktop metadata:** For Snippets and Quicklinks the host restricts the same operation to opted-in entries. Replace them at startup and after saved changes. Withdraw them immediately on opt-out or disable. Exclude templates, bodies and field values.

Check caller scope before discovery, matching, dispatch and delivery, including cache hits.

### Routing a query

For each nonempty committed Root Search edit, take the first matching route below. Ignore unfinished IME composition. Empty input clears the search; optional widgets can run only while it stays empty.

1. **Literal prefix.** Match a [registered token](plugins.md#command-registration) case-sensitively at the start, followed by one ASCII space: `fs `, `= `, `: ` or `> `, for example. Strip that prefix once. Preserve the rest verbatim, including extra spaces. Never route the argument again. `fs` and `fsharp` are catalog text; `fs ` and `fs a` select File Search but need more input.
2. **Variable prefix.** When registered, the resident’s [Calculator rule](plugin-calculator.md#how-expression-recognition-works) matches a leading decimal number (optional sign, ASCII digits, optional `.` and fractional digits), zero or more ASCII spaces and one of `+`, `-`, `*`, `/`. Stop at the operator without evaluating anything. Send the **whole input**, even `12 +`. A leading sign belongs to the number: `-42` stays local.
3. **Local catalog.** Match permitted command metadata and published items only. Even after a pause or miss, no plugin receives the text. Selecting a command opens its view or prompts for inputs. Start its filter empty unless the user explicitly passes an argument.

A reserved prefix stays exclusive on disable, denial, incomplete input, failure, timeout or zero results. Show that state without trying another route.

### Scheduling a command

Before dispatch, check the live registration, grants, availability and `min_chars` on the routed argument in grapheme clusters. Third-party routes require separate local approval per command and prefix. Call only the selected read-only `query` with the argument, limit and remaining budget. Host defaults are two graphemes, ten rows and 50 ms including queueing, subject to caps.

Cancel obsolete reads. Give [each attempt](core.md#running-a-query) a fresh `RequestStamp`, including explicit retries.

File Search has its own timing. A name query must show [initial feedback](plugin-file-search.md#macos-picker) quickly and may publish newer snapshots under the same stamp while discovery continues. Explicit content search has [separate limits](plugin-file-search.md#macos-content-search).

A catalog search finishes on the snapshot it captured. At publication, check live registration, policy and continuous binding validity, and drop withdrawn entries even if they have been restored. Complete initial indexing under the same stamp unless the user has interacted. For later refreshes, defer additions and reordering until the next edit or Update results. Running badges update separately without restarting a match. See [how a session responds to each change](core.md#running-a-query).

### Ranking and fallback actions

The core ranks catalog matches. Explicit alias matches come first. Within each class, the matcher score plus a history bonus decides:

```text
weight(now) = weight × 0.5 ^ (max(0, now − updated_at) / 14 days)
on success:   weight = weight(now) + 1, updated_at = now
bonus       = floor(64 × weight(now) / (weight(now) + 3))
sort by       explicit alias match first;
              then matcher score + bonus, descending;
              then normalized display title (and subtitle for duplicates), ascending;
              then canonical key (CommandId / ItemKey), ascending
```

- **Alias:** An explicit alias match means the whole query equals a declared alias after the matcher's normalization. History never outranks it.
- **Bonus:** An unseen entry gets `0`, one launch just now adds `16`, and the bonus is capped at `63`. Add it in a widened integer type.
- **Calibration:** The 14-day half-life and both bonus constants are *proposed*. Calibrate them empirically against `nucleo-matcher`'s raw score scale (`16+` per matched character plus consecutive and boundary bonuses).
- **Ties:** Sorting by normalized title, and subtitle for duplicates, before the canonical key avoids pseudo-random `mac-<sha256>` ordering. The key keeps the final tie-break deterministic.

Rank with permitted snapshots, history and a fixed clock. Keep the alias class, score and tie-break keys for [`dwight explain`](#explaining-a-ranking). The core owns [how weights are stored](core.md#ranking-history).

For a routed command, preserve its row order without re-filtering, or show its answer or non-actionable message directly.

When the catalog has no strong match, the core may offer a local **Search Files for “abc”** row. Only explicit activation supplies `abc` to File Search.

### Matching a large catalog

Match synchronously inline on `query` by default, up to an inline threshold (e.g., ≤ 2,000 rows). Offload to a bounded worker only above that threshold or if real-Mac [scheduling benchmarks](performance.md#scheduling-decisions) under stress breach budget.

Filter sources, items and searchable fields by caller scope before matching. Then follow these `nucleo-matcher` hot-path rules:

- Pre-encode `Utf32String` haystacks when building immutable catalog snapshots.
- Encode one character per grapheme cluster, after composing it (NFC), so that `é` matches whether it is stored as one character or two. Fold accents and case in the query as the matcher does in the text.
- Split the query on whitespace. Every word must match the same title or keyword, in any order. Add up the words' scores; the best single field gives the row's score. Words match independently, so a repeated word can match the same characters again. Nothing in a query is special syntax. A blank query, or one over 2,048 grapheme clusters without its whitespace, matches nothing.
- Reuse a single `Matcher` instance across queries to avoid per-query DP scratch buffer reallocation.
- Score every permitted candidate with `fuzzy_match`, cap displayed Root Search catalog rows (e.g., top 50), and compute `fuzzy_indices` only for those top-K displayed rows. Report them as UTF-8 byte ranges in the original title, ascending and separate, or as none when a keyword matched better.

Above the inline threshold, score candidates once on a bounded worker, keep the best page and check cancellation between batches. Add a pre-filter only if measured costs justify it. Reject only impossible matches under identical normalization. Verify order against exhaustive matching, including accents, mixed case and non-Latin text.

### Learning from selections

**Frecency** combines frequency and recency across queries. For example, repeatedly opening Terminal can raise it among other matches for `ter`. Older selections count less. Defer [query-specific learning](core.md#ranking-history) until the simpler ranking has been evaluated.

Learn at most once per eligible, explicit desktop selection. For installed apps, wait for confirmed [`Opened`](plugin-app-launcher.md#launch-handoff). When non-sensitive static commands become eligible, require equivalent confirmation that the command opened. Submission alone never trains the ranker.

Never retain raw queries, paths, arguments or private content. Rank in memory and persist to SQLite off the input path.

| Caller | Reads history | Trains |
|---|---|---|
| Desktop palette | Yes | Yes, as above |
| Local CLI | Yes, for permitted entries | Never |
| MCP | Never | Never |

[Disabling history](configuration.md#settings-and-local-data) removes the bonus from ranking. Disabling or clearing history [invalidates pending learning](core.md#learn-save-and-clear) via `HistoryEpoch`. Clearing also erases persisted data and prevents queued writes from restoring it.

### Explaining a ranking

The planned [`dwight explain ter --json`](cli.md#explain-a-search-result) command uses the same scoring pass as local catalog search. Show each row's stable ID, matched field, match class, lexical score, frecency bonus, final score and tie-break keys. Include the catalog generation, a diagnostic label for the permitted snapshot that grants no authority. For a fixed snapshot, clock and history, the explanation must reproduce the displayed catalog order.

Calculate these details from the actual catalog scoring pass. Do not call plugins, reveal filtered candidates, expose stored history or record an explanation in logs.

### Rebuilding an index

For Dwight-managed catalogs, each query reads one permitted snapshot per source. Keep it searchable while a worker builds a replacement. Show initial indexing progress without blocking input. [App Launcher](plugin-app-launcher.md#catalog-publication) marks a scan dirty on changes and rescans before publishing. Add incremental reconciliation only if churn delays publication or makes rescans too costly. File Search has no Dwight-managed index.

Recheck registration and scope at atomic handoff. Drop late results and stale cursors. Even mid-scan, revocation immediately removes affected rows and cached previews and cancels uncommitted actions. Recheck targets at dispatch and [commit](core.md#commit-at-most-once).

## Glossary

### Catalog and routing

**Root Search**:
The palette's starting view. [Routing](#routing-a-query) selects one command by prefix or searches the permitted local catalog.

**Query**:
A read-only request based on committed text and filters. Typing `> volume 40` can find a proposed change without changing the volume.

**Local search catalog**:
Commands and published items the core can match locally. It contains **Search Files**; filenames stay in File Search.

**Static discovery**:
Finding a command by title, aliases or keywords. A search can find GIF Picker without searching any GIFs.

**Keyword**:
A search term associated with a command or item, such as `follow` for a snippet.

**Trigger prefix**:
A rule reserving the start of the input for one command. In `fs readme`, the literal prefix `fs ` selects File Search.

**Variable prefix**:
A pattern whose value varies between queries. For Calculator, `2+` already matches; `2` alone does not.

### Order and history

**Ranking**:
The order of results. The core ranks catalog matches; a triggered search keeps the command's order.

**Ranking history**:
Local preferences learned from successful, explicit desktop choices of apps and eligible commands. The CLI can use that ordering without changing it; MCP neither uses nor changes it.

**Frecency**:
How often and how recently an item was chosen across queries. Older choices gradually count less.

Also used here:

- From the [core glossary](core.md#glossary): command registry, item, item key, snapshot, session, request stamp, commit and Clear Ranking History.
- From the [plugin glossary](plugins.md#glossary): command, catalog command, search provider and trigger approval.
- From the [control API glossary](protocol.md#glossary): caller scope.

## Performance

This target is a proposal and has not been measured. Follow the [benchmark protocol](performance.md#benchmark-protocol).

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Local query such as `term` over 500 app and command entries | Query submitted to ranked results ready for display, including queueing, policy and ranking | < 5 ms |

Drawing those results meets the [submission and presentation targets](ui.md#performance).

**Fixtures:** Use the 500-entry baseline, broad matches, long Unicode fields and stress catalogs above the inline threshold. Fix the catalog, clock and history. [Scheduling decisions](performance.md#scheduling-decisions) compares inline and worker matching and calibrates the threshold.

**Report separately:** Catalog rebuild time, results for each registry size and latency for routed commands. Routed commands have targets in their own docs. Ordinary typing must issue zero plugin queries under [every load case](performance.md#responsiveness-under-load), even with a stalled command.

## Testing

Use a fixed clock, catalog and history with [test adapters](architecture.md#shared-code-and-native-adapters). History storage, epochs and session races are tested with the [core](core.md#testing).

### Routing

| Action | Expected result |
|---|---|
| Type `term`, pause, then repeat with text that matches nothing | One local lookup per committed edit. Zero plugin queries, even after the pause or miss. |
| Type `fs`, `fsharp` and `FS abc` | Catalog lookups only. File Search receives nothing. |
| Type `fs `, then `fs a` | File Search is selected but not called. Show that more input is needed, with no catalog fallback. |
| Type `fs  abc` with two spaces, then `fs = 2+2` | File Search receives ` abc` with one leading space, then `= 2+2` literally. Calculator receives nothing. |
| Type `12`, `-42`, `12+`, then `12 +` with Calculator registered | The first two stay local. Calculator receives the whole input for the last two. |
| Disable File Search, then type `fs abc`; repeat with denied access, a failure, a timeout and zero results | Show that state. No other command or catalog search runs. |
| Compose text with an IME, then commit it | Nothing is routed until the commit. The committed edit is routed once. |
| Clear the input | The search clears and no catalog lookup runs. |
| Search `abc` with no strong match, then activate **Search Files for “abc”** | File Search receives `abc` only after activation. |
| Select **Search Folders** after typing `directory` | Its view opens with an empty filter. `directory` is not passed as an argument. |

### Matching and ranking

| Action | Expected result |
|---|---|
| Compare optimized and exhaustive ranking with a fixed clock, catalog and history | Result order and tie-breaks match, including Unicode queries. `dwight explain` accounts for the order without changing it. |
| Match titles with accents, mixed case and non-Latin scripts; repeat with any pre-filter enabled | The same matches appear in the same order as exhaustive matching. |
| Run one query with the same rows inline and on the worker | Order, scores and tie-breaks are identical. |
| Edit while a worker is matching a catalog above the inline threshold | The old match stops between batches and never publishes. |
| Match more rows than the display cap | Every permitted candidate is scored. Only the displayed rows get match indices. |
| Give two entries the same total score and different titles | They sort by normalized display title, ascending. |
| Give two apps the same score and title; then make their subtitles equal too | They sort by subtitle, then by canonical key. Repeating the query gives the same order. |
| Query an exact alias of an unused command while a heavily used app also matches | The alias match ranks first. |
| Score an entry unseen, then right after one launch, then after many | The bonus is `0`, then `16`, and never exceeds `63`. |
| Advance the clock 14 days after one launch; separately set it before `updated_at` | The weight halves, giving a bonus of `9`. An earlier clock never increases the weight. |
| Return rows from a prefix command in an order unlike the catalog ranking | The command's order is kept without re-filtering. |
| Run the same permitted search from the desktop, CLI and MCP with saved history | Desktop and CLI use the bonus. MCP ignores it. Neither headless search trains. |

### Explain and rebuild

| Action | Expected result |
|---|---|
| Run `dwight explain ter --json` against the displayed catalog, clock and history | Scores, bonuses and tie-break keys reproduce the displayed order. The catalog generation is included. |
| Repeat with entries outside the caller's scope | They are not revealed. No plugin is called, no stored history is exposed and nothing is logged. |
| Search while a replacement catalog is being built | The last permitted snapshot answers. Input never waits for the build. |
| Publish a replacement while a query is matching | Scoring runs once on the captured snapshot. Removed, replaced or revoked entries do not appear. |
| Revoke a source in the middle of its scan, then finish the scan | Its rows and cached previews disappear immediately. The late result is dropped. |
| Opt a snippet out of Root Search | Its title and keywords stop matching immediately. Its body was never searchable. |
