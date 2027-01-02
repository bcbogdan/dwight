# Emoji and symbols

[Dwight docs](README.md) · [Plugin SDK](plugins.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Planned · `@builtin/emoji-picker`

Find a character by name or shortcode, then paste it into the original window or copy it in the form you need.

While writing a release announcement, open Dwight and type `: rocket`. Check that the selected result is 🚀, then press `Enter` to paste it into the original window. If the destination accepts shortcodes, choose **Copy Shortcode** to put `:rocket:` on the clipboard instead.

| At a glance | |
|---|---|
| Search | Fuzzy matching across Unicode names, CLDR keywords and shortcodes such as `:rocket:`, including math, arrow and currency symbols |
| Preferences | Skin tone, and pinned favorites for frequently used characters |
| Actions | Paste into Active App (`Enter`), Copy Character (`Shift+Enter`), Copy Shortcode, Copy Codepoint, Pin Favorite |
| Layouts | `grid` by default, with category tabs, dense tiles and a footer inspection strip. `list` and `compact` are also supported. |
| [Capabilities](core.md#permissions) | `clipboard:read`, `clipboard:write`, `os:paste` |
| CLI and MCP | [No dedicated picker operation is specified](#availability-and-recovery) |

## What runs where

The picker answers two separate questions: which character did you select, and where should it go? Browsing needs no clipboard access. Only the desktop that opened the palette can verify the paste destination.

- **`plugins/emoji-picker`** is a planned Rust `Plugin` registered with `dwight-core`. It matches character metadata and returns ordered `Rows` with stable keys and declared actions. A single row may represent several Unicode code points.
- **`dwight-core`** owns the committed query, private bindings, policy and execution. It calls the [SDK handlers](plugins.md#commands-views-and-host-operations) directly, supplying current grants, available operations, deadline and cancellation token.
- **`dwight-ui`** owns the layout, draft, IME composition, focus, highlight, scrolling, rendering and saved destination. It calls the [embedded session](core.md#sessions-and-snapshots) directly.

**Proposed data model:** keep a private catalog of Unicode sequences, names, CLDR keywords, categories, shortcodes and supported variants. Save explicit favorites and the skin tone preference atomically in [`data/@builtin/emoji-picker/`](configuration.md#settings-and-local-data) without a general `fs:write` grant. The catalog version, shortcode source and preference controls remain open.

## Find a character

1. **Start in another app.** Record the previous focus identity when available without blocking. `open_session` constructs a local session synchronously. Type immediately; IME composition stays local.
2. **Use the Root Search trigger.** Register `prefix = ": "` with the [command minimum](search.md#scheduling-a-command). Under [prefix routing](search.md#routing-a-query), `: rocket` sends `rocket` only to the permitted picker.
3. **Or open the picker** by selecting its command. Start in `grid` by default. Type `:rocket:` here to search by shortcode. The surrounding colons are part of the shortcode; the bare shortcode does not match the `: ` root trigger.
4. **Try a name or keyword.** Search `rocket`, `rightwards arrow` or `euro sign`. Fuzzy matching covers Unicode names, CLDR keywords and shortcodes, including math, arrow and currency symbols. Do not query the clipboard, paste or update favorites while matching.
5. **Refine the search.** Each committed edit calls `Session::query` with the full text. Cancel obsolete work. Publish only the current request's snapshot and bindings together.

## Browse and inspect

1. **Choose a category.** The default [grid](ui.md#grid) focuses tiles. `Tab` and `Shift+Tab` move between controls and results. Keep focus movement local. A committed category change calls `Session::query` with a validated [filter](plugins.md#view-model). Where tab presentation is unavailable, fall back to a filter menu or labeled rows.
2. **Move between tiles.** With results focused, arrows move by cell; vertical movement preserves the column where possible. `Ctrl+J` and `Ctrl+K` move down and up without moving the caret. In [Modal Normal mode](ui.md#vim-navigation), use `i` or `/` to resume typing. Moving the highlight needs no new query.
3. **Inspect the selection.** Show the enlarged glyph, Unicode name, code point information and available shortcode in the inspection strip. For 🚀, show `ROCKET`, `U+1F680` and `:rocket:`. Use [system font fallbacks](../design/dwight-ui-design.md) and expose the name and selection to accessibility APIs even when a font cannot draw the glyph.
4. **Change layout.** `Mod+L` cycles `grid`, `list` and `compact` locally using the same rows, text and selection. Enlarging text reduces the grid column count; it must not change which character an action addresses.
5. **Back out.** `Escape` closes the innermost control first. In Modal, leave Insert before the usual clear-query, pop-view, dismiss sequence. Dismissal cancels pending reads and discards the draft. No selection is committed by dismissal.

## Choose a variant or pin a favorite

The product calls for a skin tone preference and **Pin Favorite**. The following interaction details are proposed:

1. **Choose a preferred tone.** Apply it only to entries with a matching catalog variant. Show the actual sequence before activation. For example, 👍🏽 contains `U+1F44D` and `U+1F3FD`; the same preference leaves 🚀 unchanged. Refresh affected rows and invalidate actions whose values changed.
2. **Select a frequently used character and press `Mod+.` → Pin Favorite.** Resolve the selected item in `run`, save the explicit choice locally and request a refresh after success. Show pinned entries together in the picker. Pinning the same entry twice should yield one favorite. Keep the previous state on save failure.
3. **Return to the picker.** Restore saved choices from the plugin directory without learning from searches or reading clipboard history. Automatic frequency tracking and pinning a base character versus a specific variant still need decisions. [Root ranking history](search.md#learning-from-selections) excludes character selections.

## Paste or copy

![The desktop checks the original target and grants, then uses direct input or preserves clipboard formats for a temporary paste. If verification fails, offer Copy separately.](images/plugin-paste.svg)

1. **Choose a current result.** Require a [fresh press](ui.md#fast-typing-and-activation) once results appear. `Enter` invokes Paste into Active App when available. `Shift+Enter` invokes Copy Character. Use `Mod+.` for other actions.
2. **Validate the selection.** `Session::activate` selects the displayed action by identity. The core resolves the privately bound representation, rejects a stale item, changed value or undeclared action and rechecks permissions at the [desktop operation](plugins.md#typed-host-operations).

| Action | Text and required grant |
|---|---|
| Paste into Active App | Send the complete character sequence. Require `os:paste` and, for temporary clipboard use, `clipboard:read` and `clipboard:write`. |
| Copy Character | `Copy(text)` with the same sequence and `clipboard:write`. No paste or clipboard read. |
| Copy Shortcode | `Copy(text)` with `clipboard:write` and the displayed shortcode, e.g. `:rocket:`. Omit when no shortcode is available. |
| Copy Codepoint | `Copy(text)` with `clipboard:write` and the displayed code point information. Proposed format: space-separated `U+` values in sequence order, including modifiers and joiners. |

3. **Complete the desktop operation.** `dwight-core` sends the approved request to the local desktop adapter. For Paste, the UI follows the [shared handoff](ui.md#focus-recovery-and-accessibility): verify the captured target before sending input, and restore temporarily replaced clipboard contents only if nothing else has changed them. [Clipboard History](plugin-clipboard-history.md) skips these temporary writes.
4. **Report the outcome.** Wait for desktop acknowledgement before reporting success. Apply [dismissal or feedback](core.md#action-effects-and-navigation) once to the current palette only. A failed call returns a typed error. Offer explicit Copy when authorized; never convert a pending Paste to Copy automatically.

## Availability and recovery

- **Target lost or unsupported:** if the original window closes or the desktop cannot restore and verify it, withhold Paste. This can occur on Wayland; test X11 separately. Respect Windows foreground restrictions and macOS consent. Use [session availability](core.md#operation-availability) to determine which actions to show.
- **Consent or desktop lost:** invalidate pending actions. Denied consent returns `permission_denied`; a missing desktop returns `ui_unavailable`. Preserve permitted browsing. If a write may have happened, report `outcome_unknown` without replay.
- **CLI and MCP:** no dedicated picker operation is specified. General [CLI search](cli.md#planned-commands) and [`dwight_search`](mcp.md#default-access) only match permitted catalog entries. Discovery grants no paste, clipboard or personal history access. `dwight_clipboard_copy` is separately gated and off by default.

## Glossary

**Character**:
The complete text selected in the picker, such as 🚀 or 👍🏽. The **glyph** is how a font draws that text.

**Code point**:
One Unicode value in a character's sequence. 🚀 is `U+1F680`, while 👍🏽 combines `U+1F44D` and the tone modifier `U+1F3FD`.

**Shortcode**:
A text name wrapped in colons, such as `:rocket:`. The space in the Root Search query `: rocket` makes it a search trigger followed by a word.

**Variant**:
An alternative sequence for a character, such as 👍🏽 for 👍. A preferred skin tone applies only to characters with a matching variant, so 🚀 stays unchanged.

**Favorite**:
A character the user explicitly pins for reuse in the picker. Picking a character does not train Root Search ranking.

Also used here: [Trigger prefix](search.md#glossary) (`: ` in Root Search), [Paste target](ui.md#glossary) for the original window, and [Unknown outcome](core.md#glossary) for a write that may have happened.

## Performance

Use the [shared benchmark protocol](performance.md#benchmark-protocol). Pin the catalog, locale, font fallback, scale and display refresh rate. Root presentation uses the [shared targets](ui.md#performance); picker-specific numbers below are proposals.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Full local catalog, alternating `rocket`, `:rocket:` and `euro sign`, first 20 results | Core receives dedicated query → matching snapshot ready for display, including queueing | < 10 ms |
| Root Search, commit the last letter of `: rocket` | UI commits edit → first presented frame with a current matching character | Meets the [presentation target](ui.md#performance) |
| Loaded grid, arrow between adjacent visible tiles | UI receives arrow key → first frame presenting both new highlight and corresponding inspection strip | < 33.3 ms at 60 Hz; < 16.7 ms at 120 Hz |

Delay a Copy acknowledgement by 500 ms and keep navigating the grid. Verify that movement stays responsive, only the original character is written and no success appears early. Record focus restoration, OS clipboard completion and paste acknowledgement separately from local search and rendering. Mark unavailable presentation timings unmeasured.

## Testing

- Route `: rocket` at root and `:rocket:` in the picker. Both find 🚀. Disable the provider and verify no other provider receives the prefixed text.
- Change layout and double text size with a multi-code-point character selected. Verify the same sequence is inspected and copied. Deny clipboard access and repeat navigation without an OS prompt.
- Change the tone between keydown and dispatch. Reject the old binding. An early `Enter` before results arrive also sends no input.
- Close the original window or revoke paste access before dispatch. No other window receives input and no automatic copy occurs. Explicit Copy still works with its own grant.
- Replace the clipboard from another app during temporary paste. Preserve that new value. Run the [shared desktop checks](core.md#testing) for IME, accessibility, focus and lost acknowledgements.
