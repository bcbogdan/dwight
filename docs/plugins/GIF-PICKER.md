# GIF Picker

[Plugin specs](README.md) · [Plugin terms](gif-picker/domain.md) · Planned · `@builtin/gif-picker` · [Phase 5](../ROADMAP.md#phase-5-utilities-and-platform-expansion) · [Desktop only](../DESKTOP.md#gif-picker)

**Send a reaction from your own collection.** Open **GIF Picker** from Dwight, type `wave` and move through the matching tiles. Press `Space` to inspect one, then `Enter` to copy the GIF. If Dwight can verify the original chat window, `Shift+Enter` pastes there. The receiving app decides whether to animate it.

## What runs where

- **`plugins/gif-picker`** is a linked Rust [v2 `Plugin`](../PLUGINS.md#commands-views-and-host-operations). Register `@builtin/gif-picker:pick` (`kind = "view"`, default `grid`, also `list`) with `dwight-core`. Build declarative views with `dwight_sdk::v2::ui`. Implement read-only `query` and `preview`, plus `execute` for declared actions. No `invoke`, child process or Rune dependency.
- **`dwight-core`** owns committed queries, layout, grants, source snapshots, media jobs, action bindings and cancellation. Call handlers directly with the available operations, effective grants, deadline and cancellation token. Route privileged work through the [policy dispatcher](../PLUGINS.md#typed-host-operations).
- **`dwight-ui`** calls the [embedded session](../PROTOCOL.md#session-state-and-streaming). It owns the draft, IME, focus, selection, scrolling, Rune textures and playback clock. Only its originating desktop adapter holds the saved window identity and touches the clipboard or sends input.

Desktop [Root Search](../SEARCH.md#root-search) matches only the static command title and keywords. Register no live provider, prefix, fallback or widget. Never forward root text, populate the picker from it or index GIFs in the root catalog. Exclude the command and its data from CLI and MCP discovery, search, resources, invocation and targeted `ui.open`, including cold activation. No picker query, selection or favorite trains ranking.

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

1. **Choose a local folder in desktop settings.** Start with no sources and explain setup in the empty view. Scope `fs:index` to the chosen folder for names and `fs:read` for bytes. Reuse the [index workers](../SEARCH.md#rebuilding-an-index) with a private catalog and current exclusions. Accept regular `.gif` files only; check resolved scope and file identity again on open. Do not follow links outside the root. No bundled collection, account, API key, network or clipboard access is needed.
2. **Open the picker.** On `session.push`, start with an empty query and **Local** selected. `query` receives `scope = "command"`, resolved layout, text, limit, filters and optional cursor. Use the negotiated `source` filter for **Local**, **Favorites** and, when authorized, **Online**. Changing filters or committing text sends full `session.query` state with a new revision. Keep IME composition local.
3. **Type `wave`.** Match local filenames with `nucleo` against one published generation. Sort by score, then stable ID; empty text lists names alphabetically. Return up to 24 items per page, respecting `limit`. Bind `next_cursor` to scope, source, query, order and generation. Restart invalidated paging. Return labels and action references first; decoding never blocks matching.
4. **Inspect a result.** Show a still tile and a strip with title, source, dimensions, size and favorite state when known. Expose text alternatives, focus, selection, counts and errors to accessibility APIs. Keep visible focus distinct from highlight. Reduce columns at larger text sizes. Fall back to labeled rows without grid support, and metadata without `preview_media`.
5. **Choose `Mod+.` → Add Favorite or Remove Favorite** (`favorite` / `unfavorite`). Serialize changes to a set of up to 500 source-qualified IDs. Use `ctx.host.call` with `StoreGet` / atomic `StorePut` in [plugin-local storage](../CONFIGURATION.md#settings-and-local-data). For local files retain the approved root and stable file identity, never just a pathname. Repeated additions are idempotent. Report full storage or save failure without changing the displayed set. Refresh on acknowledgement. Removing a favorite never deletes the file.

Search Favorites locally, including offline. Keep missing files removable; never follow a replacement at the old path. For online results, offer Add Favorite only if durable storage of the provider ID, item ID, title and required display credit is allowed. Store no media or signed URL. Show a labeled reference offline; **Load Online** (`load_online`) explicitly resolves that ID under fresh authorization. On source revocation remove affected content and previews immediately; allow clearing saved references in settings.

## Search online deliberately

Online access starts **off**. No provider is selected for this design. Ship the local workflow independently.

1. **Enable a specific provider in desktop settings.** Explain the recipient, submitted terms, media requests, required reporting and retention policy. Require a machine-local `network:gif` grant scoped to that provider and its approved API and media origins. Use the OS credential store. A copied configuration cannot grant access. Changing providers requires new approval.
2. **Select Online and type.** Show the provider name and the exact proposed search. Typing, switching sources, opening an empty view or changing layout sends nothing. Select **Search Online** (`search_online`) in Actions, available even with no rows. Require a nonblank committed term of at most 256 UTF-8 bytes. Bind the term and provider to the current view generation. Send only the submitted term, explicit filter values and required API parameters. Never append local matches, paths, clipboard contents, window details or history.
3. **Receive a page.** Start one cancellable search for up to 24 results. Preserve provider order. The submission covers that page’s permitted still thumbnails; request full media only on explicit preview or output. **Load More** (`more_online`) binds the same search and its opaque cursor. Keep at most five pages per search. A changed term invalidates the page immediately and needs another submission. No background trending feed, speculative next page, automatic retry or fallback provider.
4. **Handle failure.** Distinguish no matches, offline, timeout, denied consent and rate limits. Respect provider quotas and `Retry-After`; offer manual retry when eligible. Keep Local and Favorites usable. Cancel on departure, source change or revocation; discard late replies. Cancellation cannot recall data already sent. Exclude queries, media, identifiers, URLs and credentials from logs, traces and diagnostics.

**Provider admission gate:** Review the official API and distribution terms before enabling an adapter. Enforce required content filters, branding, creator credit, links, event reporting, retention, deletion, rendition and sharing restrictions. Keep attribution visible beside results and in inspection, including list fallback. Disable any action that cannot preserve required attribution or sharing conditions. If required reporting exceeds the disclosed scope or the layout cannot satisfy the terms, leave the integration disabled. Never scrape, proxy around restrictions, embed a confidential key in the binary or assume a thumbnail grants redistribution rights.

## Keyboard and focus

Follow [palette dispatch order](../PALETTE.md#keyboard-shortcuts). IME, dialogs, controls and the Action Panel take priority. Render hints from current support and grants.

| Keys | Behavior |
|---|---|
| `↑` / `↓`, `Ctrl+K` / `Ctrl+J` | Move up / down one row, preserving column where possible. Control works on every platform from search and results in all Vim settings. Keep the caret, focus and query. |
| `←` / `→`, `Tab` / `Shift+Tab` | Move between grid cells with results focused, or move the caret in search. Tab through search, filters, results, preview and Actions. |
| `Space` | With results focused, toggle Quick Preview. In search, insert a space. |
| `Enter`, `Shift+Enter`, `Mod+.` | Copy GIF, Paste GIF, toggle Actions. Never queue activation. An unavailable shortcut does nothing; never promote Copy Link or a favorite toggle into its place. |
| `Mod+L`, `Mod+[`, `Escape` | Cycle `grid` / `list` with a fresh view ID and retained key where present; pop a view; or close the innermost surface, then clear, pop or dismiss one step at a time. |
| [Optional Vim](../PALETTE.md#vim-navigation) | Off by default. Results only and Modal Normal use `h/j/k/l` for left/down/up/right in the grid. Normal `gg` / `G` jump within loaded results; `i` or `/` resumes editing. In Insert, `Esc` first returns to Normal without clearing. |

## Media and session contract

Use the existing [view model](../PLUGINS.md#view-model) and `action.execute`. The following **proposed internal services** are private to the linked built-in and the resident app. No public binary clipboard operation, arbitrary URL fetch, new control RPC or native plugin transport is required.

| Internal request | Policy and result |
|---|---|
| `StartGifSearch { provider, request }` | `network:gif`; `request` is `Search { text, cursor }` or `Resolve { id }` for a saved favorite. Return `request_id`; a session job delivers a bounded page, resolved item or safe error. |
| `ReadGif { target, version, rendition }` | Recheck scoped `fs:read` or `network:gif` and source rights. Resolve `poster` or `original` to a bounded, versioned media handle. Only accept host-issued targets. |
| `CopyGif { media }` | Source authority plus `clipboard:write`; acknowledge the native GIF write. |
| `PasteGif { media }` | Source authority plus `os:paste`, `clipboard:read` and `clipboard:write`; acknowledge supervised temporary paste. |

`action.execute` names session, view, revision, action ID and either `view_generation` for search/paging or `(item_key, item_generation)` for item actions. Set `headless = false` and `allow_pending_enter = false` throughout. Capture the source-qualified ID as `target`, immutable content/rendition identity as `version` and exact share link as `value` when applicable. Retain bytes outside bindings. If a provider cannot pin a rendition, require explicit inspection to validate and bind its bytes before enabling GIF output. Reject changed or missing versions with `stale_view`.

The session owner merges accepted pages and poster updates by stable key via `view.patch`. A page job must match the current session, view, revision, source generation and request ID. Use the current page’s opaque poster tokens for bounded worker reads; deliver stills as in-process media handles. Keep handles out of serialized action values. Cosmetic poster arrival preserves selection and bindings. Cancel obsolete jobs and reject old tokens even when the new query spells the same word.

![The core checks the source and version, limits preview decoding and validates the original before Copy or verified Paste. If target verification fails, the user can choose Copy.](../images/plugin-gif-picker.svg)

### Decode and play safely

- **Fetch:** Allow only approved HTTPS origins, checking every redirect. Reject unrelated schemes, embedded credentials and unapproved destinations. Never forward API credentials to media hosts. Limit to one search and two media reads concurrently, a 5 s deadline per read or the earlier parent deadline, 256 KiB for page metadata, 512 KiB per remote poster and 8 MiB per original. Enforce limits while streaming even without a length header. Initially accept only GIF media; require matching `image/gif` for network reads and check GIF87a/GIF89a structure for every source. Decode local posters from the first frame. Use a label if no eligible remote poster exists.
- **Decode:** Use a maintained memory-safe decoder on at most two [bounded workers](../ARCHITECTURE.md#keeping-work-off-the-input-path). Check dimensions and arithmetic before allocation. Limit canvas to 1,024 × 1,024, 200 frames and 32 million cumulative composited pixels per pass. Check frame bounds, disposal, truncation and cancellation between frames. Fully validate the exact original before export. On malformed or oversized input, stop, drop partial data and show metadata with an error; never pass unchecked bytes to the OS.
- **Cache:** Keep an in-memory LRU per picker session, capped at 16 MiB encoded and 32 MiB decoded including textures. Account for in-flight buffers before allocation; stream frames through reusable buffers. Key by caller, source, target, version, rendition, scale and motion setting. Honor shorter provider lifetimes and no-cache restrictions. Drop on change, expiry, revocation or session end. Never write provider responses to disk. Favorites do not pin cache entries.
- **Play:** Tiles stay still. After 25 ms of stable selection with Quick Preview open, `preview.fetch` invokes `preview` with a revision-bound token. Accept only complete, ordered chunks for that request and item generation. Play only the visible selected preview, at most 15 fps for one loop or five seconds, whichever comes first. Preserve slower delays. Close the preview on selection change so moving the highlight cannot download another original. Stop on scroll out of view, focus loss, close or dismissal. With reduced motion, show only a still and schedule no playback ticks. Preview limits never rewrite the copied GIF.

## Copy or paste

1. **Choose the representation.** `copy` and `paste` transfer the validated, unchanged GIF bytes. Use `com.compuserve.gif` on macOS, `image/gif` on Linux and a registered `GIF` format on Windows only where qualified. **Copy Link** (`copy_link`) separately calls `CopyText { text }` with `clipboard:write` for an explicitly shareable, displayed HTTPS permalink. Never copy a signed download URL, local path, HTML, still image or link as a substitute for the animation.
2. **Authorize the write.** Suppress repeats and allow one mutation per session. Recheck the [binding, grants and deadline](../PROTOCOL.md#action-validation-and-errors) after fetching and immediately before dispatch. Copy needs no clipboard read or target. Keep the clipboard payload available for delayed OS reads after dismissal until ownership ends; release the picker cache separately.
3. **Supervise Paste.** Record the original app/window identity only when [available without blocking on open](../ARCHITECTURE.md#opening-the-palette). Withhold Paste if deferred inspection misses 250 ms. Hide the overlay without ending the session, restore and verify that same window, preserve existing clipboard formats and mark the temporary write so [Clipboard History](CLIPBOARD-HISTORY.md) skips it. Recheck foreground identity, authorization and clipboard ownership immediately before sending input once. Restore after handoff only if Dwight still owns the unchanged write. If preservation or safe handoff is unsupported, withhold Paste.
4. **Report what happened.** Await the [desktop acknowledgement](../PROTOCOL.md#desktop-adapters) within the earlier of the parent deadline and 2 s including adapter queueing. Success means clipboard write or paste dispatch, never confirmed insertion or animation. Apply `CloseOverlay` once through current `session.effects`. Report restoration failures separately. On definite failure restore the view only if still current and the user has not switched apps; offer authorized Copy explicitly. On uncertain delivery return `outcome_unknown` without replay.

Qualify macOS Accessibility consent and revocation, Wayland compositor and clipboard ownership support, X11 selection lifetime and Windows foreground restrictions independently. A working shortcut proves none of these. Follow [operation availability](../ARCHITECTURE.md#operation-availability): omit unsupported formats or Paste, distinguish `permission_denied` from `ui_unavailable`, and keep permitted browsing available even when no export works.

## Performance

Use the [shared benchmark protocol](../PERFORMANCE.md#benchmark-protocol) on a warm desktop with an in-memory catalog, 100 matches for `wave`, fixed scale and a controlled playback clock. These are proposals.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| `wave`, 1,000 local GIF names, first 24 matches | Dedicated query submission → current metadata rows ready for display, including queueing and policy, excluding decode | < 10 ms |
| Same search, cold poster cache | UI commits edit → first presented frame with current matching labels | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| Quick Preview, validated 256 KiB local GIF, 320 × 240, encoded cache hit | Stable selection → first presented still, including dwell, decode and draw | < 75 ms |
| Navigate adjacent visible tiles during two delayed media reads | Arrow key received → new highlight and metadata presented | < 33.3 ms at 60 Hz; < 16.7 ms at 120 Hz |

Measure cold indexing, provider latency, full validation, clipboard acknowledgement and focus handoff separately. Record peak encoded, decoded and GPU allocations, dropped frames and cancellations. Require zero hidden frames over 60 idle seconds after dismissal.

## Acceptance cases

Extend the [shared checks](../PERFORMANCE.md#acceptance-tests) with recording adapters, controlled time and rights-cleared local fixtures. Use no live API for automated tests.

- Search a distinctive phrase at root, open the picker, switch sources, compose with an IME and dismiss. Observe zero provider requests, no carried text and no private data in logs or ranking. Deny CLI/MCP discovery and targeted activation.
- Disconnect the network, find `wave`, favorite twice, reopen and copy the original bytes. Verify one favorite. Replace the file at the same path or revoke the root during preview. No stale action writes; an unrelated file remains usable.
- Submit Online once, then change the text and return a late page. Reject it. Verify exact outbound fields, attribution, restricted sharing, no-cache behavior, quota handling and revocation during download. An unauthorized redirect sends no request.
- Exercise truncated data, a false MIME type, missing lengths, excessive dimensions, frame count and cumulative pixels. Scroll beyond both cache budgets. Verify bounded memory, isolated tile errors, no bad exports and responsive input. Check one preview at most and zero animated frames under reduced motion.
- Exercise every Vim setting, `Ctrl+K` / `Ctrl+J`, IME priority, screen-reader labels, enlarged text, layout changes and early Enter. Preserve the selected identity across poster updates. Never paste from a stale revision.
- Test each qualified clipboard format with a receiving app. Lose focus, revoke consent or close the target before input. No other window receives a paste. Replace the clipboard externally during handoff; preserve that value. Lose the acknowledgement after dispatch and verify one attempt, no automatic copy and no false success.
