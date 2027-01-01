# Command palette

[Dwight docs](README.md) · [Glossary](domain.md) · Planned

Open the palette, type `term` and press `Enter` to launch a matching app. For a calculation, type `120 + 18%` and press `Enter` to [copy the answer](SEARCH.md#calculator). The palette adapts to the task with [five layouts](#layouts).

[Setup](#opening-the-palette) · [Shortcuts](#keyboard-shortcuts) · [Vim navigation](#vim-navigation) · [Focus and accessibility](#focus-recovery-and-accessibility) · [Layout resolution](#layout-resolution)

## Native desktop client

The `dwight-ui` client uses [Rune](https://github.com/anomalyco/rune) for GPU rendering, text, spring animations at the display’s refresh rate, headless rendering and tree inspection. See the [UI design document](../design/dwight-ui-design.md) for colors, type, states and an [interactive preview](../design/dwight-ui-preview.html).

- **Frameless Overlay Window:** Keep the renderer warm. Use the active desktop and full-screen spaces where the OS permits. Document platform fallbacks in Phase 0. Opening, dismissal and focus rules are defined under [focus and recovery](#focus-recovery-and-accessibility).
- **Headless Verification Mode:** Drive scripted input against the embedded core with real or test adapters, inspect the Rune element tree, and compare PNGs under fixed rendering conditions. Test OS shortcuts, accessibility and focus separately on real desktops.
- **Rendering and input:** Map the SDK's [`View` data](PLUGINS.md#view-model) and core updates to Rune elements, manage local focus, selection, scrolling and animations, and dispatch actions by ID. Only `dwight-ui` depends on Rune.

## Opening the palette

**macOS default: `Cmd+Space`.** After registration, ask the user to press the shortcut and verify that Dwight actually receives it. If Spotlight opens or the input source changes, guide the user to **System Settings → Keyboard → Keyboard Shortcuts** to reassign **Spotlight → Show Spotlight search** or the conflicting **Input Sources** binding. Keep Spotlight indexing enabled. Retry registration and the delivery check. If either fails, offer Retry, Change shortcut or Skip. Keep `dwight ui open` available throughout setup.

The global shortcut is configurable and can be disabled. Windows and Linux retain `Ctrl+Shift+K` as the suggested binding. On Wayland display the binding granted by the portal. Reject conflicting bindings in overlapping contexts and show the active shortcut in live hints. `Mod` means `Cmd` on macOS and `Ctrl` elsewhere.

The [first frame](ARCHITECTURE.md#opening-the-palette) accepts input while the core opens the local session. Keep edits in the focused field, including IME composition. In Phase 1a, pressing `Enter` without a current result always requires a fresh press once results appear. From Phase 1b the [100 ms activation window](#fast-typing-and-activation) applies only to a query already in flight.

## Keyboard shortcuts

Phase 1a shows only `Enter` for Open or Copy. `Shift+Enter` has no assigned action and must never fall back to `Enter`. The Action Panel and secondary actions (Reveal for an app, Paste for a calculation) start in 1b. Show only supported actions for the active view and grants. The tables and layout examples below cover the full planned feature set.

**Default navigation:** `Ctrl+K` moves the highlight up and `Ctrl+J` moves it down, just like `↑` and `↓`. Use Control on every platform, including macOS. These shortcuts work in search and results under every Vim navigation setting, including Off. They preserve focus, query text and caret position.

**Dispatch order:** The registered global toggle opens or dismisses the overlay. Inside the overlay, the first applicable context handles the key once:

| Context | Keys and behavior |
|---|---|
| Active IME composition | Let the IME handle text, arrows, `Enter` and `Escape`. Send only committed text. Edit by grapheme cluster. |
| Dialog, Action Panel or inline control | Use the control's own navigation and activation. In the Action Panel, arrows and `Ctrl+K` / `Ctrl+J` move the action highlight only, and `Enter` runs that action. Snippet fields, Quicklink prompts and the chat composer own their text input, including plain Vim keys. `Escape` cancels or closes the innermost transient surface and restores its previous focus. |
| Search field | `←` / `→` move the caret. `↑` / `↓` and `Ctrl+K` / `Ctrl+J` move the result highlight. These bindings take precedence over platform editing commands in search. Preserve other editing shortcuts, including copy and delete to line start. |
| Results | Arrows navigate rows or grid cells. In Miller columns, `←` ascends and `→` descends or opens a leaf. `Space` toggles Quick Preview where supported. Apply the Vim navigation setting below before routing printable input to search. |
| `Escape` in search or results | In Modal, leave Insert first. Otherwise follow the standard sequence below. |
| Remaining palette keys | `Tab` / `Shift+Tab` move focus through search, filters, results, a scrollable preview and Actions. `Mod+.` toggles actions, `Mod+L` cycles supported layouts, `Mod+[` pops a view. `Enter` / `Shift+Enter` invoke the highlighted item's primary / secondary action when available. |

The standard `Escape` sequence clears a nonempty query, otherwise pops a nested view, otherwise dismisses at root. Each press performs one step. Plugins may add shortcuts through the host's binding registry; reserved keys and editing behavior take precedence.

**Action shortcuts:** Open the Action Panel with `Mod+.`. Do not bind `Mod+K` or `Mod+J`: on Linux and Windows they are the navigation keys `Ctrl+K` and `Ctrl+J`. Show an accelerator only when it is registered. Destructive actions have no default accelerator and never reuse a text-editing shortcut. When the host requires confirmation, focus Cancel first.

**Footer hints:** Derive labels from the highlighted item and current focus. A completed calculation shows Copy and Paste; an app shows Open and Reveal. In Miller, show `←` / `→` navigation only while results have focus.

### Vim navigation

**Settings → Keyboard → Vim navigation** controls [`global.vim_navigation`](CONFIGURATION.md#vim-navigation). Show the active bindings beside each option. For example, in **Modal**, type `term`, press `Esc` to keep the query, use `j` to select the next match, then press `Enter` to launch it.

| Option | Behavior |
|---|---|
| Off (`"off"`, default) | Printable text from results goes straight to search. Use the standard `Escape` sequence. |
| Results only (`"results"`) | `Tab` to results to use `h/j/k/l`. Other printable input still starts or resumes search. Keep standard `Escape` behavior. |
| Modal (`"modal"`) | Search focus means **Insert**; results focus means **Normal**. Show the mode in the footer and announce changes to screen readers. |

In **Insert**, type and edit normally, including literal `h`, `j`, `k` and `l`. `Esc` moves focus to results without changing the query, caret or highlight, even with no matches. In **Normal**, `i` or `/` returns to the saved caret without inserting a character. `Esc` follows the standard sequence. Unbound printable keys leave the query untouched. `Tab` and pointer focus changes update the mode too.

| Keys | Navigation with results focused |
|---|---|
| `j` / `k` | Move down / up one row, preserving the column where possible in a grid. |
| `h` / `l` | Move left / right in a grid. In Miller, ascend / enter a folder. `l` also enters Miller from a folder result. Never open a leaf with `l`; use `Enter`. Elsewhere these keys do nothing. |
| `gg` / `G` (Normal only) | Jump to the first / last selectable item already loaded in the active list, column or grid. |

Keep mode local to `dwight-ui`. In Modal, fresh Root Search always focuses search in Insert, overriding layout defaults. Other views start in the mode matching their initial focus. Preserve mode across layout switches and restore it with focus when returning to a view. IME composition, dialogs, inline controls and the Action Panel retain priority. Arrows, modified shortcuts and explicit activation remain available.

Cancel pending `Enter` on mode changes. Discard a pending `g` after 500 ms, on focus or view changes, or before handling a different key. Never send navigation keys as query text.

### Fast typing and activation

![Pressing Enter before Root Search has results: an eligible local match can run once within 100 ms. A timeout requires another press, and further typing cancels the pending action.](images/pending-enter.svg)

1. A committed edit clears the previous selection pin. Stale rows may remain visible while loading and are logically non-executable immediately on edit; debounce visual dimming, highlight-rail removal and “Updating…” indicators by ~50–100 ms so rapid typing does not strobe at 60–120 Hz. [Route the edit once](SEARCH.md#routing-a-query). Highlight the first result when the ordered list arrives. Keep the order and highlight stable until user input. Remove revoked data immediately and clear a stale selection without activating its neighbor.
2. With a current result, capture its key, generation and action on keydown. If its [action binding](PROTOCOL.md#action-validation-and-errors) changes or disappears, cancel activation. Never substitute the next row. Ignore key repeat and suppress further mutations while one is in flight. Keep stream cancellation available.
3. **From Phase 1b:** If there are no current results **and the query is pending**, retain at most one plain `Enter` for that session, view and revision for **100 ms**. Never queue secondary actions.
4. Queue activation only for a catalog or Calculator search. Wait for [`local_complete`](CORE-DATA-MODEL.md#running-a-query). Capture the top visible item once and dispatch only if it has an explicitly eligible primary action ([`allow_pending_enter`](PLUGINS.md#host-requirements)). Never queue destructive, confirmation-required or fallback actions. Cancel on further input, navigation, focus loss, a dialog, revision change, dismissal, an ineligible result, completed empty results or timeout. On timeout, leave results selectable and show “Press Enter to run” when ready.

## Focus, recovery and accessibility

- **Open:** Open fresh Root Search unless an explicit command was requested. Focus search in `compact`, `list` and `preview`; focus the active column in `miller` and tiles in `grid` so arrows work immediately. Printable input routes to search per the table above. Restore focus and selection on pop where possible.
- **Placement:** Where supported, choose the pointer display, falling back to the primary display. Clamp to its [usable area](#responsive-sizing). Keep the palette there until dismissal or display removal. Otherwise accept compositor placement. Phase 1a needs no previous-window inspection. From 1b, [defer inspection](ARCHITECTURE.md#opening-the-palette) for target-dependent actions and withhold them if the target is unresolved.
- **Dismiss:** Close the session and discard transient input. Restore prior focus when possible, except when the user has switched apps or an action has opened another target. Dismiss on external focus loss by default; owned dialogs and OS permission prompts do not count.
- **Paste:** Temporarily hide the overlay during focus handoff without ending the session. Restore and verify the intended target before sending input. If temporary clipboard use is required, request read/write access, preserve supported formats and restore only if the clipboard is unchanged since Dwight wrote it. Dismiss on success. On definite failure, restore the same view and offer authorized Copy only if the session is current and the user has not switched apps or dismissed it. If delivery is uncertain, report `outcome_unknown`. Never paste elsewhere or retry automatically.
- **Updates:** In Root Search, remove revoked data immediately and clear the highlight if its item disappears. In dedicated views, preserve selection, scroll anchor and caret during streaming. If a highlighted item disappears, close its preview and follow that view's selection rules. Never activate a neighbor automatically.
- **Feedback:** Distinguish loading, no matches, a failed search and permission denial. A failed trigger stays on the chosen command. Offer Retry for failed reads and a settings link for missing permissions. While retrying, keep the draft editable and stale rows disabled. Never present an error as an empty result.
- **Accessibility:** Expose names, roles, selection, focus and control values through platform accessibility APIs. Announce result counts and errors without moving focus. Provide visible focus that is distinct from the [result highlight](../design/dwight-ui-design.md#41-highlight-and-focus), complete keyboard traversal, scalable text, high contrast and non-color status cues. Honor reduced motion by skipping spring transitions and animated scrolling.

## Layouts

Choose [compact](#compact) for quick answers, [list](#list) for structured rows, [preview](#preview) for detail alongside results, [Miller](#miller) for folders or [grid](#grid) for visual pickers.

All layouts share a top input and breadcrumb header and a bottom action and status footer. Rune's analytic springs animate window dimensions while keeping the top search bar vertically anchored.

### Responsive sizing

Place the window at 18% of the usable display height, moving it up when needed to fit the tallest layout. Keep that top position for every layout. Cap width and height to the usable area with a 16px margin.

When space is limited or text is enlarged, Miller drops its parent column first. Miller and Preview then show results only; with results focused, `Space` opens Quick Preview. The [design document](../design/dwight-ui-design.md#52-responsive-collapse) defines the exact breakpoints. Collapsing panes does not change the active or saved layout.

### Compact

Use single-line rows for quick scanning. The examples show Phase 1b with secondary actions available.

When `120` becomes `120 +`, replace catalog matches with Calculator's prompt, “Enter a number to add”. Keep focus in the field. The prompt has no highlight, Copy or Paste hint. Cancel any pending `Enter`. Once the answer arrives for a complete expression, show it in the same space:

```text
┌────────────────────────────────────────────────────────────────┐
│ 🔍  120 + 18%                                                  │
├────────────────────────────────────────────────────────────────┤
│  ┌──────────────────────────────────────────────────────────┐  │
│  │▸ 120 + 18%                                         141.6 │  │
│  │  Percentage · Calculator                                 │  │
│  └──────────────────────────────────────────────────────────┘  │
├────────────────────────────────────────────────────────────────┤
│ ↵ Copy   ⇧↵ Paste                                 Actions [⌘.] │
└────────────────────────────────────────────────────────────────┘
```

The answer is the highlighted item, so `Enter` copies it. Searching `te` instead shows apps and commands:

```text
┌────────────────────────────────────────────────────────────────┐
│ 🔍  te                                                         │
├────────────────────────────────────────────────────────────────┤
│  Applications                                                  │
│  ▸ [>_] Terminal                          Application          │
│    [Te] TextEdit                          Application          │
│  System                                                        │
│    [♪] Mute                               Command              │
├────────────────────────────────────────────────────────────────┤
│ ↵ Open   ⇧↵ Reveal   ⌘L List                      Actions [⌘.] │
└────────────────────────────────────────────────────────────────┘
```

- **Dimensions:** ~680px wide × up to 440px tall (shrinks to fit results).
- **Best For:** Root Search, App Launcher, inline Calculator hero answers, quick System Commands.

### List

Expanded vertical list supporting segmented filters and menus, collapsible section groups, 2-line rows, plain-text status and inline controls (such as volume sliders).

```text
┌────────────────────────────────────────────────────────────────────────┐
│ 🔍  Filter events...                              [Today ▾] [All Cal ▾]│
├────────────────────────────────────────────────────────────────────────┤
│  TODAY — TUESDAY, DEC 29                                               │
│  ▸ 10:30 – 11:00   Weekly Architecture Sync               Zoom · In 8m │
│                    Backend Core · 6 attendees                          │
│    14:00 – 14:45   Design Review: Layout Engine          Meet          │
│                    Product & Eng · Room 4B                             │
│  TOMORROW                                                              │
│    09:00 – 09:30   1:1 with Alex                         Zoom          │
├────────────────────────────────────────────────────────────────────────┤
│ ↵ Join Call   ⇧↵ Copy Link   ⌘L Preview                   Actions [⌘.] │
└────────────────────────────────────────────────────────────────────────┘
```

- **Dimensions:** ~760px × 520px.
- **Best For:** Calendar agenda, System Controls / Audio Mixer, Calculator history, Plugin Manager.

### Preview

This two-pane layout takes inspiration from Telescope. Search results appear on the left, with a live preview of the selected item on the right.

```text
┌──────────────────────────────────────────────────────────────────────────────────────┐
│ 🔍  src/layout/                                            [Files ▾] [Content: Off]  │
├────────────────────────────────────┬─────────────────────────────────────────────────┤
│  Results (42)                      │  apps/dwight-ui/src/layout/engine.rs            │
│  ▸ [RS] engine.rs                  │  ─────────────────────────────────────────────  │
│    [RS] preview_pane.rs            │   1 │ #[derive(Debug, Clone, Copy, PartialEq)]  │
│    [RS] miller_columns.rs          │   2 │ pub enum LayoutMode {                     │
│    [MD] README.md                  │   3 │     Compact,                              │
│    [PN] wireframe.png              │   4 │     List,                                 │
│                                    │   5 │     Preview,                              │
│                                    │   6 │     Miller,                               │
│                                    │   7 │     Grid,                                 │
│                                    │   8 │ }                                         │
│                                    │  ─────────────────────────────────────────────  │
│                                    │  4.2 KB · Modified 12m ago · UTF-8              │
├────────────────────────────────────┴─────────────────────────────────────────────────┤
│ ↵ Open   ⇧↵ Reveal in Finder   ⌘L Miller                                Actions [⌘.] │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

- **Dimensions:** ~1040px × 620px ([responsive](#responsive-sizing)), configurable split ratio (default `40% / 60%`).
- **Native Preview Renderers (in `dwight-ui`):** Syntax-highlighted code (Tree-sitter / Syntect), rendered Markdown, GPU-textured images, PDF page previews, structured metadata cards, directory summaries, and archive manifests.
- **Best For:** File Search (filename & grep), Calendar event detail, Git/Doc plugins.

### Miller

This three-column layout takes inspiration from Yazi. It shows the parent, the current directory’s entries and a live preview side by side.

```text
┌────────────────────────────────────────────────────────────────────────────────────────┐
│ ~/projects/dwight/apps/dwight-ui/src/layout/                     🔍 Filter current...  │
├──────────────────┬─────────────────────────────┬───────────────────────────────────────┤
│ dwight-ui/src/   │ ▸ [RS] engine.rs            │  #[derive(Debug, Clone, Copy)]        │
│   components/    │   [RS] preview_pane.rs      │  pub enum LayoutMode {                │
│ ▸ layout/        │   [RS] miller_columns.rs    │      Compact,                         │
│   theme/         │   [RS] compact.rs           │      List,                            │
│   main.rs        │   [RS] mod.rs               │      Preview,                         │
│                  │                             │      Miller,                          │
│                  │                             │      Grid,                            │
│                  │                             │  }                                    │
│                  │                             │  4.2 KB · rwxr-xr-x · 12m ago         │
├──────────────────┴─────────────────────────────┴───────────────────────────────────────┤
│ ↵ Open   ← Parent   → Open   ⌘L List                                      Actions [⌘.] │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **Dimensions:** ~1120px × 640px, default column ratios `20% Parent / 35% Current / 45% Preview`.
- **Navigation:** With results focused, `←` ascends and `→` enters a child or opens a leaf. Typing in search filters the active column. The example footer shows results focused. See [Vim navigation](#vim-navigation) for optional keys.
- **File Manager only:** In [manager results](plugins/FILE-MANAGER.md#navigate-and-filter), `Mod+Enter` marks a row, `Mod+T` / `Mod+W` open or close a tab and `Ctrl+Tab` / `Ctrl+Shift+Tab` switch tabs. These also work in its list layout. Keep plain `Tab` for focus and `Space` for Quick Preview.
- **Ancestor path:** In standard themes, the parent column marks the active ancestor folder with `surface_open` and `text` without a selection rail; the leading `▸` shown in the diagram above is the plain-text / [High Contrast](../design/dwight-ui-design.md#26-high-contrast-overrides) path indicator.
- **Best For:** [File Manager](plugins/FILE-MANAGER.md), [File Search directory browsing](plugins/FILE-SEARCH.md#browse-a-directory), nested configuration trees and repository explorers.

### Grid

Responsive multi-column tile grid with 2D keyboard navigation and a footer metadata strip.

- **Dimensions:** ~720px × 480px, with tiles at least 64px wide. Fewer columns fit when text is enlarged.
- **Navigation:** With results focused, arrows move by tile. Moving up or down preserves the column where possible.
- **GIF Picker:** `Space` toggles the selected preview. `Enter` copies the original GIF; `Shift+Enter` requests verified Paste. Never substitute a link for GIF bytes. [Online search](plugins/GIF-PICKER.md#search-online-deliberately) requires a separate action.
- **Best For:** [Emoji and symbols](plugins/EMOJI-PICKER.md), [GIF Picker](plugins/GIF-PICKER.md), icon sets and color swatches.

## Layout resolution

Plugins specify layouts both **declaratively at registration** and **dynamically on action execution**:

1. **Registration Default (`plugin.toml`):**
   ```toml
   [[commands]]
   name = "search-files"
   title = "Search Files"
   kind = "view"
   capabilities = ["fs:index"]
   default_layout = "preview"
   supported_layouts = ["preview", "miller", "list", "compact"]
   split_ratio = [40, 60]
   ```
2. **Action-Time Dynamic Layout Selection:**
   An `ActionOutcome` can request a view change. `dwight-core` validates the target command and layout before updating the session. Ratios come from command metadata or client defaults.
   ```rust
   // Example: Selecting a folder in Compact or Preview mode transitions into Yazi-style Miller columns
   ViewEffect::PushView {
       plugin_id: "@builtin/file-search".into(),
       command: "browse-dir".into(),
       args: json!({ "path": entry.path }),
       layout: Some(LayoutMode::Miller),
   }
   ```
   ```rust
   // Example: Mutating layout in place on the active view
   ViewEffect::SetLayout { layout: LayoutMode::Preview }
   ```

**Resolution and transitions:**

1. On entry, use an explicit request (`--layout` or `PushView.layout`), then a saved command override, plugin override, manifest default, or first supported layout, in that order. Intersect `supported_layouts` with client support. Skip unavailable defaults; reject invalid explicit requests or an empty intersection with `unsupported_layout`.
2. Resolve **before** calling `query`. Pass the result in [`Query.layout`](PLUGINS.md#commands-views-and-host-operations). The core owns the layout; a returned snapshot cannot switch it.
3. After entry, the latest valid explicit change wins, whether from the user or a `SetLayout` effect for the current activation. Discard effects from older activations. Requery with the new layout and existing text, preserving the selected key when present. For Miller, return the parent column and current rows, using an empty parent only at the hierarchy root.
4. Preserve the layout across edits and restore it on pop. Cycling is temporary. “Save as default” writes a [local per-command preference](CONFIGURATION.md#settings-and-local-data); an explicit command override in `config.toml` takes precedence over that preference.
