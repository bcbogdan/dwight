# GIF Picker

[Dwight docs](README.md) · [Plugin SDK](plugins.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Planned · `@builtin/gif-picker`

Find and share GIFs from local files or an approved online source.

**Send a reaction from your own collection.** Open **GIF Picker** from Dwight, type `wave` and move through the matching tiles. Press `Space` to inspect one, then `Enter` to copy the GIF. If Dwight can verify the original chat window, `Shift+Enter` pastes there. The receiving app decides whether to animate it.

| At a glance | |
|---|---|
| Sources | Local collection, searchable offline. Favorites. Online only after an explicit provider choice and consent. |
| Actions | Copy GIF (`Enter`), Paste GIF (`Shift+Enter`) for a verified destination and supported format, Copy Link, Add or Remove Favorite, Search Online, Load More, Load Online. Online results offer only what the provider permits. |
| Previews | Still tiles. Quick Preview (`Space`) plays the selected GIF, or keeps it still under reduced motion. |
| Layouts | `grid` by default. `list` is also supported. |
| [Capabilities](core.md#permissions) | `fs:index` and `fs:read` for local files, `network:gif` for a provider, `clipboard:write` to copy, plus `clipboard:read` and `os:paste` to paste |
| CLI and MCP | None. This is a [desktop-only command](protocol.md#desktop-only-commands). |

## What runs where

- **`plugins/gif-picker`** is a linked Rust [`Plugin`](plugins.md#commands-views-and-host-operations). Register `@builtin/gif-picker:pick` with `dwight-core`. Own the private index, favorites, provider pages and media cache. Implement read-only `query` and `preview`, plus `run` for work such as saving favorites and validating GIF exports.
- **`dwight-core`** owns committed queries, grants, private bindings and cancellation. Inject [typed services](plugins.md#typed-host-operations) scoped to the caller, deadline and current grants.
- **`dwight-ui`** calls the [embedded session](core.md#sessions-and-snapshots). It owns the layout (`grid` by default, also `list`), draft, IME, focus, selection, scrolling, Rune textures and playback clock. Only its originating desktop adapter holds the saved window identity and touches the clipboard or sends input.

Desktop [Root Search](search.md#root-search) matches only the static command title and keywords. Register no trigger, fallback or widget. Never forward root text, populate the picker from it or index GIFs in the root catalog. Exclude the command and its data from CLI and MCP discovery, search, resources, invocation and targeted `ui.open`, including cold activation. No picker query, selection or favorite trains ranking.

```mermaid
flowchart TD
    A[Open GIF Picker] --> B[Search local names or favorites]
    B --> C[Select a tile]
    B -->|Search Online with consent| D[Fetch one attributed page]
    D --> C
    C --> E[Inspect or favorite]
    C --> F[Validate exact GIF and grants]
    F -->|Copy| G[Write GIF to clipboard]
    F -->|Paste| H{Original target verified?}
    H -->|Yes| I[Send paste once]
    H -->|No| J[Offer explicit Copy]
```

## Find and keep a GIF

1. **Choose a local folder in desktop settings.** Start with no sources and explain setup in the empty view. Scope `fs:index` to the chosen folder for names and `fs:read` for bytes. Reuse the [index workers](search.md#rebuilding-an-index) with a private catalog and current exclusions. Accept regular `.gif` files only; check resolved scope and file identity again on open. Do not follow links outside the root. No bundled collection, account, API key, network or clipboard access is needed.
2. **Open the picker.** Start with an empty query and **Local** selected. Offer a source filter for **Local**, **Favorites** and, when authorized, **Online**. On a committed change call `Session::query` with text, limit, validated filters and optional cursor. Keep IME composition local.
3. **Type `wave`.** Match local filenames with `nucleo-matcher` against one private index snapshot. Sort by score, then stable ID; empty text lists names alphabetically. Return up to 24 items per page, respecting `limit`. Bind `next_cursor` to scope, source, query, order and snapshot. Restart invalidated paging. Return labels and action references first; decoding never blocks matching.
4. **Inspect a result.** Show a still tile and a strip with title, source, dimensions, size and favorite state when known. Expose text alternatives, focus, selection, counts and errors to accessibility APIs. Keep visible focus distinct from highlight. Reduce columns at larger text sizes. Fall back to labeled rows without grid support, and metadata without media support.
5. **Choose `Mod+.` → Add Favorite or Remove Favorite** (`favorite` / `unfavorite`). Serialize changes to a set of up to 500 source-qualified IDs. Save atomically in the [plugin's data directory](configuration.md#settings-and-local-data). For local files retain the approved root and stable file identity, never just a pathname. Repeated additions are idempotent. Report full storage or save failure without changing the displayed set. Refresh on acknowledgement. Removing a favorite never deletes the file.

Search Favorites locally, including offline. Keep missing files removable; never follow a replacement at the old path. For online results, offer Add Favorite only if durable storage of the provider ID, item ID, title and required display credit is allowed. Store no media or signed URL. Show a labeled reference offline; **Load Online** (`load_online`) explicitly resolves that ID under fresh authorization. On source revocation remove affected content and previews immediately; allow clearing saved references in settings.

## Search online deliberately

Online access starts **off**. No provider is selected for this design. Ship the local workflow independently.

1. **Enable a specific provider in desktop settings.** Explain the recipient, submitted terms, media requests, required reporting and retention policy. Require a machine-local `network:gif` grant scoped to that provider and its approved API and media origins. Use the OS credential store. A copied configuration cannot grant access. Changing providers requires new approval.
2. **Select Online and type.** Show the provider name and the exact proposed search. Typing, switching sources, opening an empty view or changing layout sends nothing. Select **Search Online** (`search_online`) in Actions, available even with no rows. Require a nonblank committed term of at most 256 UTF-8 bytes. Bind the action to the reviewed term and provider. Send only the submitted term, explicit filter values and required API parameters. Never append local matches, paths, clipboard contents, window details or history.
3. **Receive a page.** Start one cancellable search for up to 24 results. Preserve provider order. The submission covers that page’s permitted still thumbnails; request full media only on explicit preview or output. **Load More** (`more_online`) binds the same search and its opaque cursor. Keep at most five pages per search. A changed term invalidates the page immediately and needs another submission. No background trending feed, speculative next page, automatic retry or fallback provider.
4. **Handle failure.** Distinguish no matches, offline, timeout, denied consent and rate limits. Respect provider quotas and `Retry-After`; offer manual retry when eligible. Keep Local and Favorites usable. Cancel on departure, source change or revocation; discard late replies. Cancellation cannot recall data already sent. Exclude queries, media, identifiers, URLs and credentials from logs, traces and diagnostics.

**Provider admission gate:** Review the official API and distribution terms before enabling an adapter. Enforce required content filters, branding, creator credit, links, event reporting, retention, deletion, rendition and sharing restrictions. Keep attribution visible beside results and in inspection, including list fallback. Disable any action that cannot preserve required attribution or sharing conditions. If required reporting exceeds the disclosed scope or the layout cannot satisfy the terms, leave the integration disabled. Never scrape, proxy around restrictions, embed a confidential key in the binary or assume a thumbnail grants redistribution rights.

## Keyboard and focus

Follow [palette dispatch order](ui.md#keyboard-shortcuts). IME, dialogs, controls and the Action Panel take priority. Render hints from current support and grants.

| Keys | Behavior |
|---|---|
| `↑` / `↓`, `Ctrl+K` / `Ctrl+J` | Move up / down one row, preserving column where possible. Control works on every platform from search and results in all Vim settings. Keep the caret, focus and query. |
| `←` / `→`, `Tab` / `Shift+Tab` | Move between grid cells with results focused, or move the caret in search. Tab through search, filters, results, preview and Actions. |
| `Space` | With results focused, toggle Quick Preview. In search, insert a space. |
| `Enter`, `Shift+Enter`, `Mod+.` | Copy GIF, Paste GIF, toggle Actions. Never queue activation. An unavailable shortcut does nothing; never promote Copy Link or a favorite toggle into its place. |
| `Mod+L`, `Mod+[`, `Escape` | Cycle `grid` / `list` locally with the same text and selection; pop a view; or close the innermost surface, then clear, pop or dismiss one step at a time. |
| [Optional Vim](ui.md#vim-navigation) | Off by default. Results only and Modal Normal use `h/j/k/l` for left/down/up/right in the grid. Normal `gg` / `G` jump within loaded results; `i` or `/` resumes editing. In Insert, `Esc` first returns to Normal without clearing. |

## Media and session contract

Use the shared [view model](plugins.md#view-model). The following **proposed internal services** are private to the linked built-in and the resident app. No public binary clipboard operation, arbitrary URL fetch, new control RPC or native plugin transport is required.

| Internal request | Policy and result |
|---|---|
| `StartGifSearch { provider, request }` | `network:gif`; `request` is `Search { text, cursor }` or `Resolve { id }` for a saved favorite. Return a bounded page, resolved item or safe error asynchronously. |
| `ReadGif { target, version, rendition }` | Recheck scoped `fs:read` or `network:gif` and source rights. Resolve `poster` or `original` to a bounded, versioned media handle. Only accept host-issued targets. |
| `CopyGif { media }` | Source authority plus `clipboard:write`; acknowledge the native GIF write. |
| `PasteGif { media }` | Source authority plus `os:paste`, `clipboard:read` and `clipboard:write`; acknowledge supervised temporary paste. |

`Session::activate` selects the exact search, page or item action by identity. Privately bind the source-qualified ID, immutable content and rendition version and exact share link when applicable. Retain bytes outside bindings. If a provider cannot pin a rendition, require explicit inspection to validate and bind its bytes by reference before enabling GIF output. Reject changed or missing versions with `stale_view`.

Give every page or poster read a fresh `RequestStamp`, even on replacement. Check the current request, live registration, source snapshot and grants before delivery. Publish whole ordered `Rows` snapshots with bindings. Use bounded workers to read stills by opaque reference and deliver in-process media handles. Cosmetic poster or badge updates preserve selection and bindings. Cancel obsolete reads and reject old references even when the new query spells the same word.

![The core checks the source and version, limits preview decoding and validates the original before Copy or verified Paste. If target verification fails, the user can choose Copy.](images/plugin-gif-picker.svg)

### Decode and play safely

- **Fetch:** Allow only approved HTTPS origins, checking every redirect. Reject unrelated schemes, embedded credentials and unapproved destinations. Never forward API credentials to media hosts. Limit to one search and two media reads concurrently, a 5 s deadline per read or the earlier parent deadline, 256 KiB for page metadata, 512 KiB per remote poster and 8 MiB per original. Enforce limits while streaming even without a length header. Initially accept only GIF media; require matching `image/gif` for network reads and check GIF87a/GIF89a structure for every source. Decode local posters from the first frame. Use a label if no eligible remote poster exists.
- **Decode:** Use a maintained memory-safe decoder on at most two [bounded workers](core.md#keeping-work-off-the-input-path). Check dimensions and arithmetic before allocation. Limit canvas to 1,024 × 1,024, 200 frames and 32 million cumulative composited pixels per pass. Check frame bounds, disposal, truncation and cancellation between frames. Fully validate the exact original before export. On malformed or oversized input, stop, drop partial data and show metadata with an error; never pass unchecked bytes to the OS.
- **Cache:** Keep an in-memory LRU per picker session, capped at 16 MiB encoded and 32 MiB decoded including textures. Account for in-flight buffers before allocation; stream frames through reusable buffers. Key by caller, source, target, version, rendition, scale and motion setting. Honor shorter provider lifetimes and no-cache restrictions. Drop on change, expiry, revocation or session end. Never write provider responses to disk. Favorites do not pin cache entries.
- **Play:** Tiles stay still. With Quick Preview open, wait for the selection to stay stable through the [preview dwell](ui.md#preview), then request `preview` for that item. Accept one bounded media handle only for the current request, selection and version. Play only the visible selected preview, at most 15 fps for one loop or five seconds, whichever comes first. Preserve slower delays. Close the preview on selection change so moving the highlight cannot download another original. Stop on scroll out of view, focus loss, close or dismissal. With reduced motion, show only a still and schedule no playback ticks. Preview limits never rewrite the copied GIF.

## Copy or paste

1. **Choose the representation.** `copy` and `paste` transfer the validated, unchanged GIF bytes. Use `com.compuserve.gif` on macOS, `image/gif` on Linux and a registered `GIF` format on Windows only where qualified. **Copy Link** (`copy_link`) separately binds `Copy(text)` with `clipboard:write` for an explicitly shareable, displayed HTTPS permalink. Never copy a signed download URL, local path, HTML, still image or link as a substitute for the animation.
2. **Authorize the write.** Suppress repeats and allow one mutation per session. Recheck the [binding, grants and deadline](core.md#action-validation-and-errors) after fetching and at the adapter's [commit point](core.md#commit-at-most-once). Copy needs no clipboard read or target. Keep the clipboard payload available for delayed OS reads after dismissal until ownership ends; release the picker cache separately.
3. **Supervise Paste.** Record the original app/window identity only when [available without blocking on open](architecture.md#opening-the-palette). Withhold Paste if deferred inspection misses its [deadline](architecture.md#opening-the-palette). Hide the overlay without ending the session, restore and verify that same window, preserve existing clipboard formats and mark the temporary write so [Clipboard History](plugin-clipboard-history.md) skips it. Recheck foreground identity, authorization and clipboard ownership immediately before sending input once. Restore after handoff only if Dwight still owns the unchanged write. If preservation or safe handoff is unsupported, withhold Paste.
4. **Report what happened.** Await the [desktop acknowledgement](core.md#desktop-adapters) within the adapter deadline, or the parent deadline if earlier. Success means clipboard write or paste dispatch, never confirmed insertion or animation. Close only the originating palette if still current. Report restoration failures separately. On definite failure restore the view only if still current and the user has not switched apps; offer authorized Copy explicitly. On uncertain delivery return `outcome_unknown` without replay.

Qualify macOS Accessibility consent and revocation, Wayland compositor and clipboard ownership support, X11 selection lifetime and Windows foreground restrictions independently. A working shortcut proves none of these. Follow [operation availability](core.md#operation-availability): omit unsupported formats or Paste, distinguish `permission_denied` from `ui_unavailable`, and keep permitted browsing available even when no export works.

## Glossary

### Sources

**Local collection**:
The GIF files in a folder the user has chosen. Searching `wave` matches filenames there without contacting a service.

**GIF provider**:
An approved online service that supplies search results and media. Its terms determine the credit shown beside results and which sharing options are available.

**Search Online**:
The explicit request to send a search term to the selected GIF provider. Choosing Online and typing `wave` only prepares the request.

**Favorite**:
A saved reference to a GIF at its source. An online favorite can appear by name offline, but loading the animation still requires access to the provider.

### Forms of a GIF

**Poster**:
The still image shown on a tile. Quick Preview can play the selected animation or keep it still under reduced motion.

**Original**:
The full GIF that Copy GIF or Paste GIF transfers unchanged. The receiving app decides whether to animate it.

**Share link**:
A permanent HTTPS address the provider allows the user to share. Copy Link puts that address on the clipboard, separately from the GIF itself.

Also used here: [Desktop-only command](protocol.md#glossary), [Paste target](ui.md#glossary) for the original chat window, and [Request stamp](core.md#glossary), fresh for every page or poster read.

## Performance

Use the [shared benchmark protocol](performance.md#benchmark-protocol) on a warm desktop with an in-memory catalog, 100 matches for `wave`, fixed scale and a controlled playback clock. These are proposals.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| `wave`, 1,000 local GIF names, first 24 matches | Dedicated query submission → current metadata rows ready for display, including queueing and policy, excluding decode | < 10 ms |
| Same search, cold poster cache | UI commits edit → first presented frame with current matching labels | Meets the [presentation target](ui.md#performance) |
| Quick Preview, validated 256 KiB local GIF, 320 × 240, encoded cache hit | Stable selection → first presented still, including dwell, decode and draw | < 75 ms |
| Navigate adjacent visible tiles during two delayed media reads | Arrow key received → new highlight and metadata presented | < 33.3 ms at 60 Hz; < 16.7 ms at 120 Hz |

Measure cold indexing, provider latency, full validation, clipboard acknowledgement and focus handoff separately. Record peak encoded, decoded and GPU allocations, dropped frames and cancellations. After dismissal, meet the [hidden palette target](ui.md#performance).

## Testing

Extend the [shared checks](core.md#testing) with recording adapters, controlled time and rights-cleared local fixtures. Use no live API for automated tests.

- Search a distinctive phrase at root, open the picker, switch sources, compose with an IME and dismiss. Observe zero provider requests, no carried text and no private data in logs or ranking. Deny CLI/MCP discovery and targeted activation.
- Approve a provider, search at root, then type in GIF Picker. No provider request is sent until explicit submission. Revoke approval during a read: it is cancelled, previews are removed and export is prevented.
- Disconnect the network, find `wave`, favorite twice, reopen and copy the original bytes. Verify one favorite. Replace the file at the same path or revoke the root during preview. No stale action writes; an unrelated file remains usable.
- Submit Online once, then change the text and return a late page. Reject it. Verify exact outbound fields, attribution, restricted sharing, no-cache behavior, quota handling and revocation during download. An unauthorized redirect sends no request.
- Exercise truncated data, a false MIME type, missing lengths, excessive dimensions, frame count and cumulative pixels. Scroll beyond both cache budgets. Verify bounded memory, isolated tile errors, no bad exports and responsive input. Check one preview at most and zero animated frames under reduced motion.
- Exercise every Vim setting, `Ctrl+K` / `Ctrl+J`, IME priority, screen-reader labels, enlarged text, layout changes and early Enter. Preserve the selected identity across poster updates. Never paste from a stale binding.
- Test each qualified clipboard format with a receiving app. Lose focus, revoke consent or close the target before input. No other window receives a paste. Replace the clipboard externally during handoff; preserve that value. Lose the acknowledgement after dispatch and verify one attempt, no automatic copy and no false success.
