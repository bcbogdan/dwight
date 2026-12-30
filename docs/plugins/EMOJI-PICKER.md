# Emoji and symbols

[Plugin specs](README.md) · Planned · `@builtin/emoji-picker` · [Product summary](../UTILITIES.md#emoji-and-symbols)

While writing a release announcement, open Dwight and type `: rocket`. Check that the selected result is 🚀, then press `Enter` to paste it into the original window. If the destination accepts shortcodes, choose **Copy Shortcode** to put `:rocket:` on the clipboard instead.

## What runs where

The picker answers two separate questions: which character did you select, and where should it go? Browsing needs no clipboard access. Only the desktop that opened the palette can verify the paste destination.

- **`plugins/emoji-picker`** is a planned Rust `Plugin` linked into `dwightd` for [Phase 5](../ROADMAP.md#phase-5-utilities-and-platform-expansion). It matches character metadata and returns stable items with display values and ordered action references. A single item may represent several Unicode code points.
- **`dwightd`** owns the committed query, resolved layout, result versions, policy and execution. It calls the [proposed SDK v2](../PLUGINS.md#commands-views-and-host-operations) `query` and `execute` handlers directly, supplying current grants, available operations, deadline and cancellation token. The experimental native plugin v1 transport is separate.
- **`dwight-ui`** owns the draft, IME composition, focus, highlight, scrolling, rendering and saved destination. It exchanges [client RPC v1](../PROTOCOL.md#session-state-and-streaming) messages with the daemon. The plugin receives neither a window handle nor a callback into the renderer.

**Proposed data model:** keep a local catalog of Unicode sequences, names, CLDR keywords, categories, shortcodes and supported variants. Persist explicit pins and the skin tone preference via host-scoped KV/blob storage (`StoreGet`/`StorePut`/`StoreDelete`) backed by [`data/<plugin-id>/`](../CONFIGURATION.md#settings-and-local-data) with atomic writes (no general `fs:write` needed), separate from the catalog. The catalog version, shortcode source and preference controls remain open.

## Find a character

1. **Start in another app.** On opening, the UI captures the previous app and window where possible and starts `session.open`. Type immediately; the UI retains the draft and sends the latest committed text once the session opens. IME composition stays local.
2. **Use the Root Search trigger.** `: rocket` uses a colon followed by a space. `dwightd` strips `: ` and sends `rocket` only to the permitted provider, with `scope = "root"`, the root layout and remaining budget. Apply the [provider minimum](../SEARCH.md#scheduling-live-providers) to the remainder in grapheme clusters. A denied or unavailable prefix never falls through to another provider.
3. **Or open the picker** by selecting its command. On `session.push` the daemon resolves the dedicated layout, normally `grid`, and calls `query` with `scope = "command"`. Type `:rocket:` here to search by shortcode. The surrounding colons are part of the shortcode; the bare shortcode does not match the `: ` root trigger.
4. **Try a name or keyword.** Search `rocket`, `rightwards arrow` or `euro sign`. Fuzzy matching covers Unicode names, CLDR keywords and shortcodes, including math, arrow and currency symbols. Return a read-only `View` of selectable entries. Do not query the clipboard, paste or update favorites while matching.
5. **Refine the search.** Each committed edit sends the full text with `session.query` and a new revision. The daemon cancels obsolete work and merges complete plugin snapshots into `view.patch` updates. The UI accepts only the active session, view and revision. If a sequence is missing, pause actions and request `session.snapshot`.

## Browse and inspect

1. **Choose a category.** The default [grid](../PALETTE.md#grid) focuses tiles. `Tab` and `Shift+Tab` move between controls and results. Model category tabs as a presentation variant of negotiated [`filters`](../PLUGINS.md#view-model): keep focus movement local and send a committed category change as a new `session.query` revision with validated filter values rather than routing read-only tab switches through `execute`. Where tab presentation is unavailable, fall back to a filter menu or labeled rows.
2. **Move between tiles.** With results focused, arrows move by cell; vertical movement preserves the column where possible. `Ctrl+J` and `Ctrl+K` move down and up without moving the caret. In [Modal Normal mode](../PALETTE.md#vim-navigation), use `i` or `/` to resume typing. Moving the highlight needs no new query.
3. **Inspect the selection.** Show the enlarged glyph, Unicode name, code point information and available shortcode in the inspection strip. For 🚀, show `ROCKET`, `U+1F680` and `:rocket:`. Use [system font fallbacks](../../design/dwight-ui-design.md) and expose the name and selection to accessibility APIs even when a font cannot draw the glyph.
4. **Change layout.** `Mod+L` cycles `grid`, `list` and `compact` where supported. `session.set_layout` requeries the current text with a new view ID. Keep the selected key if present. Enlarging text reduces the grid column count; it must not change which character an action addresses.
5. **Back out.** `Escape` closes the innermost control first. In Modal, leave Insert before the usual clear-query, pop-view, dismiss sequence. Dismissal cancels pending reads and discards the draft. No selection is committed by dismissal.

## Choose a variant or pin a favorite

The product calls for a skin tone preference and **Pin Favorite**. The following interaction details are proposed:

1. **Choose a preferred tone.** Apply it only to entries with a matching catalog variant. Show the actual sequence before activation. For example, 👍🏽 contains `U+1F44D` and `U+1F3FD`; the same preference leaves 🚀 unchanged. Refresh affected rows and invalidate actions whose values changed.
2. **Select a frequently used character and press `Mod+.` → Pin Favorite.** Resolve the selected item in `execute`, save the explicit choice locally and request a refresh after success. Show pinned entries together in the picker. Pinning the same entry twice should yield one favorite. Keep the previous state on save failure.
3. **Return to the picker.** Restore saved choices from host-scoped plugin storage without learning from searches or reading clipboard history. Automatic frequency tracking and pinning a base character versus a specific variant still need decisions. [Root ranking history](../SEARCH.md#learning-from-selections) excludes character selections.

## Paste or copy

![The desktop checks the original target and grants, then uses direct input or preserves clipboard formats for a temporary paste. If verification fails, offer Copy separately.](../images/plugin-paste.svg)

1. **Choose a current result.** `Enter` invokes Paste into Active App when available. `Shift+Enter` invokes Copy Character. Use `Mod+.` for other actions. The picker never qualifies for [queued Enter](../PALETTE.md#fast-typing-and-activation).
2. **Validate the selection.** `action.execute` carries session, view, revision, stable key, item generation and action ID. The daemon rejects a stale item, changed value or undeclared action and rechecks permissions. `execute` resolves the selected representation and calls the [typed host operation](../PLUGINS.md#typed-host-operations) through `ctx.host.call`.

| Action | Text and required grant |
|---|---|
| Paste into Active App | `Paste { text }` with the complete character sequence. Require `os:paste` and, for temporary clipboard use, `clipboard:read` and `clipboard:write`. |
| Copy Character | `CopyText { text }` with the same sequence and `clipboard:write`. No paste or clipboard read. |
| Copy Shortcode | `CopyText` with `clipboard:write` and the displayed shortcode, e.g. `:rocket:`. Omit when no shortcode is available. |
| Copy Codepoint | `CopyText` with `clipboard:write` and the displayed code point information. Proposed format: space-separated `U+` values in sequence order, including modifiers and joiners. |

3. **Complete the desktop operation.** `dwightd` sends the approved request over the originating UI's bidirectional connection. For Paste, the UI restores and verifies the captured target before sending input. If it must temporarily replace clipboard contents, preserve supported formats and restore them only if the clipboard is unchanged since Dwight's write. [Clipboard History](../DESKTOP.md#clipboard-history) skips these temporary writes.
4. **Report the outcome.** Wait for the desktop acknowledgement before returning a successful `ActionOutcome`. Apply any close or feedback once via [session effects](../PROTOCOL.md#action-effects-and-navigation). A failed call returns a typed error. Offer explicit Copy when authorized; never convert a pending Paste to Copy automatically.

## Availability and recovery

- **Target lost or unsupported:** if the original window closes or the desktop cannot restore and verify it, withhold Paste. This can occur on Wayland; test X11 separately. Respect Windows foreground restrictions and macOS consent. Use [session availability](../ARCHITECTURE.md#operation-availability) to determine which actions to show.
- **Consent or connection lost:** invalidate pending actions. Denied consent returns `permission_denied`; a missing desktop bridge returns `ui_unavailable`. Preserve permitted browsing. On reconnect start a fresh session and repeat only a safe read. If a write may have completed, report `outcome_unknown` and never replay it.
- **CLI and MCP:** no dedicated picker invocation, tool or headless schema is specified. General [CLI search](../CLI.md#planned-commands) and [`dwight_search`](../MCP.md#default-access) remain subject to caller-visible providers and fields. Discovery grants no paste, clipboard or personal history access. `dwight_clipboard_copy` is separately gated and off by default.

## Performance

Use the [shared benchmark protocol](../PERFORMANCE.md#benchmark-protocol) for at least 100 warm runs per case. Pin the catalog, locale, font fallback, scale and display refresh rate. Root presentation uses the [shared targets](../PERFORMANCE.md#latency-and-resource-targets); picker-specific numbers below are proposals.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Full local catalog, alternating `rocket`, `:rocket:` and `euro sign`, first 20 results | Daemon receives decoded dedicated query → matching snapshot ready to serialize, including queueing | < 10 ms |
| Root Search, commit the last letter of `: rocket` | UI commits edit → first presented frame with a current matching character | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| Loaded grid, arrow between adjacent visible tiles | UI receives arrow key → first frame presenting both new highlight and corresponding inspection strip | < 33.3 ms at 60 Hz; < 16.7 ms at 120 Hz |

Delay a Copy acknowledgement by 500 ms and keep navigating the grid. Verify that movement stays responsive, only the original character is written and no success appears early. Record focus restoration, OS clipboard completion and paste acknowledgement separately from local search and rendering. Mark unavailable presentation timings unmeasured.

## Acceptance cases

- Route `: rocket` at root and `:rocket:` in the picker. Both find 🚀. Disable the provider and verify no other provider receives the prefixed text.
- Change layout and double text size with a multi-code-point character selected. Verify the same sequence is inspected and copied. Deny clipboard access and repeat navigation without an OS prompt.
- Change the tone between keydown and dispatch. Reject the old generation. An early `Enter` before results arrive also sends no input.
- Close the original window or revoke paste access before dispatch. No other window receives input and no automatic copy occurs. Explicit Copy still works with its own grant.
- Replace the clipboard from another app during temporary paste. Preserve that new value. Run the [shared desktop checks](../PERFORMANCE.md#acceptance-tests) for IME, accessibility, focus and lost acknowledgements.
