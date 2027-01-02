# UI

[Dwight docs](README.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Planned

Open the palette, type `term` and press `Enter` to launch a matching app, or type `120 + 18%` and press `Enter` to [copy the answer](plugin-calculator.md). This doc covers what `dwight-ui` owns: the keyboard, focus, activation and the [five layouts](#layouts).

[Setup](#opening-the-palette) · [Shortcuts](#keyboard-shortcuts) · [Vim navigation](#vim-navigation) · [Focus and accessibility](#focus-recovery-and-accessibility) · [Layout resolution](#layout-resolution)

## What the UI owns

`dwight-ui` decides how content looks and where the next key goes. It never decides which results match or whether an action may run.

| Owner | What it owns | What crosses to or from the UI |
|---|---|---|
| `dwight-ui` | Per-view draft text, IME, caret, focus, highlight, scrolling, layout, Vim mode and rendering. Also the global shortcut, window placement and focus restoration for its desktop. | Keys, pointer events and IME text from the OS |
| [Core](core.md#sessions-and-snapshots) | Routing, ranking, sessions, policy, bindings and action outcomes | The UI sends text, filters and opaque `SelectionHandle`s. It receives whole snapshots and settlements. |
| [Plugins](plugins.md#how-plugins-communicate-with-the-core) | Feature state, results, declared actions and supported layouts | Nothing directly. The core passes on rows, answers, messages and layout hints. Plugins never receive Rune objects or window handles. |
| [Desktop adapters](core.md#desktop-adapters) | One approved OS operation at a time, such as a clipboard write, paste or app launch | The core requests the operation. The UI process runs [those that need its desktop](architecture.md#os-ownership) and shows confirmations and late failures. |

## Native desktop client

The `dwight-ui` client uses [Rune](https://github.com/anomalyco/rune) for GPU rendering, text, spring animations at the display’s refresh rate, headless rendering and tree inspection. Only `dwight-ui` depends on Rune. See the [UI design document](../design/dwight-ui-design.md) for colors, type, states and an [interactive preview](../design/dwight-ui-preview.html).

- **Frameless overlay window:** Keep the renderer warm. Use the active desktop and full-screen spaces where the OS permits. Document platform fallbacks during [platform qualification](performance.md#platform-qualification). Opening, dismissal and focus rules are defined under [focus and recovery](#focus-recovery-and-accessibility).
- **Headless verification mode:** Drive scripted input against the embedded core with real or test adapters, inspect the Rune element tree, and compare PNGs under fixed rendering conditions. Test OS shortcuts, accessibility and focus separately on real desktops.
- **Rendering and input:** On wake read the latest [whole snapshot](core.md#snapshot-contents) for the current request. Render `Loading`, `Partial`, `Complete` or `Failed` alongside `Rows`, `Answer` or an inert `Message`. Give recovery controls their own focus and handles. Drain action settlements separately, including after dismissal.
- **Virtualized lists:** Shape and render only visible rows plus a small overscan by default. Root Search also [caps its catalog rows](search.md#matching-a-large-catalog).

## Opening the palette

**macOS default: `Cmd+Space`.** After registration, ask the user to press the shortcut and verify that Dwight actually receives it. If Spotlight opens or the input source changes, guide the user to **System Settings → Keyboard → Keyboard Shortcuts** to reassign **Spotlight → Show Spotlight search** or the conflicting **Input Sources** binding. Leave indexing settings unchanged. Retry registration and the delivery check. If either fails, offer Retry, Change shortcut or Skip. Keep `dwight ui open` available throughout setup.

The global shortcut is configurable and can be disabled. Windows and Linux retain `Ctrl+Shift+K` as the suggested binding. On Wayland display the binding granted by the portal. Reject conflicting bindings in overlapping contexts and show the active shortcut in live hints. `Mod` means `Cmd` on macOS and `Ctrl` elsewhere.

`open_session` constructs a Rust `Session` synchronously over ready memory, so the [first frame](architecture.md#opening-the-palette) accepts input. Keep focus, caret and IME composition local.

<a name="inline-and-async-routes"></a>

| Route | How results arrive |
|---|---|
| **Inline:** local catalog matching within the [inline threshold](search.md#matching-a-large-catalog) and pure bounded arithmetic | Synchronously on the edit, by default |
| **Async:** initial discovery, File Search, I/O views, native plugins and oversized catalogs | Later, loaded off the input thread |

[Early Enter](#fast-typing-and-activation) on an async route or an unseen frame requires a fresh press.

## Keyboard shortcuts

Show only supported actions for the active view and grants. `Shift+Enter` uses the declared secondary action, such as Reveal for an app. An empty slot does nothing and must never fall back to `Enter`. The tables and layout examples below cover the full planned feature set.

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

**Settings → Keyboard → Vim navigation** controls [`global.vim_navigation`](configuration.md#vim-navigation). Show the active bindings beside each option. For example, in **Modal**, type `term`, press `Esc` to keep the query, use `j` to select the next match, then press `Enter` to launch it.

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

Discard a pending `g` after 500 ms, on focus or view changes, or before handling a different key. Never send navigation keys as query text.

### Fast typing and activation

**Press `Enter` on a displayed, current selection.** The UI must have adopted the selection and shown it in a frame. [Inline routes](#inline-and-async-routes) have no worker to race, so `term` + `Enter` works once the frame is presented. A queued snapshot alone cannot change what the key activates. On an async route or any unseen frame, an early press does nothing. Press again when the result appears. Review [rapid typing measurements](performance.md#benchmark-protocol) before considering any change.

![Type term and press Enter before results arrive: nothing launches. When Terminal is highlighted, press Enter again to request launch.](images/pending-enter.svg)

1. **Edit.** Clear the selection and disable stale rows immediately. [Route each committed edit once](search.md#routing-a-query). On async routes, delay dimming and “Updating…” by ~50–100 ms to avoid flicker. Filename search shows [listing progress](plugin-file-search.md#macos-picker) on its own deadline. Inline routes publish immediately without entering a dimmed wait state.
2. **Display.** Initially highlight the first current result or answer. Completed catalog order stays fixed. Initial indexing and [file discovery](plugin-file-search.md#macos-picker) may update rows automatically. Call `hold(sequence)` on the first user selection, scroll, page request, Actions or Quick Preview. Keep the displayed order and selection on cosmetic updates and page append. Withdrawal or replacement of a selected binding [clears it](core.md#when-a-row-changes-meaning), even if identical values return. Never substitute a neighbor.
3. **Activate.** On keydown pass only the displayed action's `SelectionHandle` to `activate`. If the selection has changed since that frame, require a fresh press. Never switch to a newer unseen row. The core privately binds [declared effects](core.md#action-validation-and-errors). Ignore repeats and suppress further mutations until settlement. Keep cancellation available.
4. **Settle.** Under the core’s [commit rules](core.md#commit-at-most-once), edits, dismissal, binding replacement and revocation cancel uncommitted actions. If the originating request is still current, dismiss after clipboard acknowledgement for Calculator’s Copy or OS launch submission for App Launcher. Never replay an uncertain action.

## Focus, recovery and accessibility

- **Open:** Open fresh Root Search unless an explicit command was requested. Focus search in `compact`, `list` and `preview`; focus the active column in `miller` and tiles in `grid` so arrows work immediately. Printable input routes to search per the table above. Restore focus and selection on pop where possible.
- **Placement:** Where supported, choose the pointer display, falling back to the primary display. Clamp to its [usable area](#responsive-sizing). Keep the palette there until dismissal or display removal. Otherwise accept compositor placement. Opening needs no previous-window inspection. [Defer inspection](architecture.md#opening-the-palette) for target-dependent actions and withhold them if the target is unresolved.
- **Dismiss:** Close the session and discard transient input. Restore prior focus when possible, except when the user has switched apps or an action has opened another target. Dismiss on external focus loss by default; owned dialogs and OS permission prompts do not count.
- **Paste:** Temporarily hide the overlay during focus handoff without ending the session. Restore and verify the intended target before sending input. If temporary clipboard use is required, request read/write access, preserve supported formats and restore only if the clipboard is unchanged since Dwight wrote it. Dismiss on success. On definite failure, restore the same view and offer authorized Copy only if the session is current and the user has not switched apps or dismissed it. If delivery is uncertain, report `outcome_unknown`. Never paste elsewhere or retry automatically.
- **Updates:** Remove revoked data immediately. In dedicated views, preserve selection, scroll anchor and caret across snapshots. If a highlighted item disappears, close its preview and follow that view’s selection rules.
- **Feedback:** Distinguish loading, partial results, no matches, a failed search and permission denial. Offer Retry for failed reads and settings for missing permissions. Keep the draft editable. Report late failures and uncertain committed outcomes in the menu bar without sensitive details, reopening or stealing focus.
- **Accessibility:** Expose names, roles, selection, focus and control values through platform accessibility APIs. Announce result counts and errors without moving focus. Provide visible focus that is distinct from the [result highlight](../design/dwight-ui-design.md#41-highlight-and-focus), complete keyboard traversal, scalable text, high contrast and non-color status cues. Honor reduced motion by skipping spring transitions and animated scrolling.

## Layouts

Choose [compact](#compact) for quick answers, [list](#list) for structured rows, [preview](#preview) for detail alongside results, [Miller](#miller) for folders or [grid](#grid) for visual pickers.

All layouts share a top input and breadcrumb header and a bottom action and status footer. The [design document](../design/dwight-ui-design.md#51-layout-sizes) gives exact window sizes, column ratios and row heights.

Keep the search bar anchored. Apply result-driven height changes immediately. Render `compact` inside a fixed max-bounds transparent overlay surface and update only the drawn SDF panel height on result changes. This avoids resizing the native window or swapchain on each keystroke. Resize those only on explicit layout switches or display changes. Reserve window animation for explicit layout switches.

### Responsive sizing

Place the window near the top of the usable display area, moving it up when needed to fit the tallest layout. Keep that top position for every layout. Cap width and height to the usable area, leaving a margin. The design document defines the [placement formula](../design/dwight-ui-design.md#52-responsive-collapse).

When space is limited or text is enlarged, Miller drops its parent column first. Miller and Preview then show results only; with results focused, `Space` opens Quick Preview. The [design document](../design/dwight-ui-design.md#52-responsive-collapse) defines the exact breakpoints. Collapsing panes does not change the active or saved layout.

### Compact

Use single-line rows for quick scanning. The examples show secondary actions available.

When `120` becomes `120 +`, replace catalog matches with Calculator's prompt, “Enter a number to add”. Keep focus in the field. The prompt has no highlight, Copy or Paste hint. Show the completed answer in the same space:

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

- **Size:** Fixed width. Height shrinks immediately to fit the results, up to a maximum.
- **Best for:** Root Search, App Launcher, inline Calculator hero answers, quick System Commands.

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

- **Best for:** Calendar agenda, System Controls / Audio Mixer, Calculator history, Plugin Manager.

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
│ ↵ Open   ⇧↵ Reveal in Finder   ⌘L List                                  Actions [⌘.] │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

- **Size:** [Responsive](#responsive-sizing), with a configurable split ratio.
- **Lazy loading:** Request a preview only after the selection has been stable for 25 ms. Moving the highlight [cancels the read](core.md#snapshot-contents) immediately and restarts that dwell. File Search shows [what happens to a late preview](plugin-file-search.md#inspect-a-match).
- **Renderers in `dwight-ui`:** Syntax-highlighted code (Tree-sitter / Syntect), rendered Markdown, GPU-textured images, PDF page previews, structured metadata cards, directory summaries and archive manifests.
- **Viewport-first code:** Highlight and shape the visible ~80–120 lines immediately to stay within the [preview budget](#performance). Highlight the remainder of the 64 KiB excerpt lazily on scroll or off-thread.
- **Best for:** File Search (names and contents), Calendar event detail, Git/Doc plugins.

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

- **Size:** The widest and tallest layout. Parent is the narrowest column and Preview the widest.
- **Navigation:** With results focused, `←` ascends and `→` enters a child or opens a leaf. Typing in search filters the active column. The example footer shows results focused. See [Vim navigation](#vim-navigation) for optional keys.
- **File Manager only:** In [manager results](plugin-file-manager.md#navigate-and-filter), `Mod+Enter` marks a row, `Mod+T` / `Mod+W` open or close a tab and `Ctrl+Tab` / `Ctrl+Shift+Tab` switch tabs. These also work in its list layout. Keep plain `Tab` for focus and `Space` for Quick Preview.
- **Ancestor path:** In standard themes, the parent column marks the active ancestor folder with `surface_open` and `text` without a selection rail; the leading `▸` shown in the diagram above is the plain-text / [High Contrast](../design/dwight-ui-design.md#26-high-contrast-overrides) path indicator.
- **Best for:** [File Manager](plugin-file-manager.md), [File Search directory browsing](plugin-file-search.md#browse-a-directory), nested configuration trees and repository explorers.

### Grid

Responsive multi-column tile grid with 2D keyboard navigation and a footer metadata strip.

- **Size:** Tiles have a minimum width that grows with text, so fewer columns fit when text is enlarged.
- **Navigation:** With results focused, arrows move by tile. Moving up or down preserves the column where possible.
- **GIF Picker:** `Space` toggles the selected preview. `Enter` copies the original GIF; `Shift+Enter` requests verified Paste. Never substitute a link for GIF bytes. [Online search](plugin-gif-picker.md#search-online-deliberately) requires a separate action.
- **Best for:** [Emoji and symbols](plugin-emoji-picker.md), [GIF Picker](plugin-gif-picker.md), icon sets and color swatches.

## Layout resolution

`dwight-ui` owns layout, focus, selection and scrolling. A command may suggest supported layouts. A layout change never grants access to more data.

1. **Enter a view.** Use an explicit request, then the configured or locally saved view preference, then the first supported layout in the command's preferred order. Skip unavailable defaults. Reject unsupported explicit requests or an empty intersection with `unsupported_layout`. When `config.toml` controls the preference, show that source and disable “Save as default”.
2. **Switch locally.** `Mod+L` changes presentation only. Preserve text, caret, focus, row keys and selection. Issue no query and acquire no grants. A visible preview may use its own authorized read. Cycling is temporary unless saved.
3. **Navigate.** File hits in `fs ` stay compact with parent paths and `Space` for Quick Preview. Miller is available only in hierarchical views. Enter a folder explicitly with `→` or Actions, validate `fs:read`, then load the parent and current directory asynchronously. Accept edits immediately. On Back restore the prior view and picker with fresh bindings.

## Glossary

**View**:
A place in the palette with its own query, results and actions. Its **layout** is how the UI presents that content, for example as a list or beside a preview.

**Highlight**:
The item currently indicated in the results. A **highlight pin** keeps the highlight on a chosen item across reordering. It differs from a pinned [clipboard entry](plugin-clipboard-history.md#glossary).

**Preview**:
A read-only look at an item. A lazy preview loads when the user pauses on it. The [`preview` layout](#preview) shows one beside the results.

**Paste target**:
The original window Dwight can identify when the palette opens and verify again before sending input.

**Reveal**:
A request to select an app or file on disk in the system file manager, such as Finder. Open Containing Folder shows the folder without promising to select the entry.

Also used here, from the [core glossary](core.md#glossary): session, snapshot, item key, action, action selection, stale selection, submission, unknown outcome, confirmation and OS consent. [Root Search](search.md#glossary) is the palette's starting view.

## Performance

These targets are proposals and have not been measured. Other docs link here for opening, presentation and rendering. Follow the [benchmark protocol](performance.md#benchmark-protocol).

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Warm overlay open | OS shortcut event to first visible, input-ready frame with the desktop app warm | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| Launch dismissal | `Enter` to first presented frame without the overlay, with immediate OS submission and delayed startup | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| Edit to GPU submission in local Root Search | Committed input to GPU submission of the first frame containing current catalog matches, excluding loading placeholders | < 12 ms |
| Edit to presentation in local Root Search | Same input event to actual presentation of that frame, including compositor and refresh delay | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| Lazy text or code preview | Stable selection to first readable frame for a 64 KiB excerpt, including the 25 ms dwell, loading, decoding, [viewport-first highlighting](#preview) and drawing | < 75 ms |

Plugin docs apply the edit-to-presentation target to their own views and fields, such as filtering Clipboard History or filling a snippet. Each one names the edit and the content that must appear.

Two requirements have no millisecond P95 target:

| Workload | Measurement | Requirement |
|---|---|---|
| Scrolling and layout changes | Missed frames and P95 frame time at 60 Hz and 120 Hz where supported | Native display refresh rate: 16.7 ms and 8.3 ms frame intervals |
| Hidden palette | After dismissal and animation completion, leave the desktop undisturbed for 60 seconds of idle time | Zero frames |

**Report separately:** While hidden, record wakeups, CPU, GPU memory and per-process RSS as baselines. For [changing result height and rapid navigation](performance.md#responsiveness-under-load), report missed frames, input delay and swapchain reallocations. Expect zero swapchain reallocations per keystroke in `compact`.

[Local ranking](search.md#performance) is measured on its own. Moving between adjacent visible tiles has targets for [emoji](plugin-emoji-picker.md#performance) and [GIFs](plugin-gif-picker.md#performance).

## Testing

Run logic and layout cases headlessly under [pinned rendering conditions](performance.md#testing). Check shortcut registration, focus restoration, IME input, screen-reader announcements and reduced motion on real desktops.

### Keyboard and Vim

| Action | Expected result |
|---|---|
| Place the caret inside `term`, then press `Ctrl+J` and `Ctrl+K` with search or results focused under each Vim setting | Move down one result and back up. Preserve focus, text and caret. Issue no new query. |
| Press `←` and `→` in search, then with Miller results focused | In search they move the caret. In results they ascend, and descend or open a leaf. |
| Type `j` with results focused under each setting | Off inserts `j` in search. Results only and Modal move down without issuing a query. |
| In Modal, type `hjkl`, press `Esc`, `j`, `gg`, `G`, then `/` | Keep `hjkl` intact, move through the loaded results and return to the saved caret in Insert. |
| In Normal, press `g`, wait 500 ms, then press `g`; separately press `g`, then `j` | No jump. The pending `g` is discarded and never reaches the query. |
| In Normal, press an unbound printable key | The query stays unchanged. |
| Press `Esc` during IME composition or in the Action Panel | Only the active surface handles the key. Preserve the underlying mode and query. |
| Open a view from Root Search with no query left at root, type in it, then press `Esc` three times with Vim navigation off | Clear the query, pop the view, then dismiss at root, one step per press. |
| Open the Action Panel with `Mod+.` and press `Ctrl+J` | Only the action highlight moves. `Esc` closes the panel and restores the previous focus. |
| Press `l` on a folder, then on a leaf in Normal | Enter the folder once. The leaf stays selected without executing an action. |

### Activation

| Action | Expected result |
|---|---|
| Press `Enter` after publication but before the new highlight appears in a frame | Never activate an unseen selection. If no displayed selection is still current, require a fresh press. Never queue activation. |
| Edit the query while old rows are visible, then press `Enter` | Nothing runs. Stale rows are disabled immediately, before they dim. |
| Press `Shift+Enter` with and without a secondary action | An empty slot shows no hint and does nothing. Reveal selects the installed bundle. Paste requires a verified target. |
| Choose an action that needs confirmation | Cancel has focus first. `Esc` cancels and restores the previous focus. |
| Hold `Enter` on a result | Repeats are ignored and the action runs at most once. |

### Opening, focus and recovery

| Action | Expected result |
|---|---|
| Register `Cmd+Space` while Spotlight still uses it | The delivery check fails. Offer Retry, Change shortcut and Skip. `dwight ui open` still works. |
| Start Wayland without a shortcut portal, or revoke the binding | Manual launch still works. The UI shows the actual binding or setup instructions. |
| Reopen after viewing clipboard history; leave all live sources unchanged | First frame contains no prior private content. An unchanged refresh schedules no extra frame. |
| Open each layout directly | Search has focus in `compact`, `list` and `preview`. The active column has focus in `miller` and the tiles in `grid`. In Modal, fresh Root Search still starts in Insert. |
| Open on the pointer display, move the pointer to another display, then remove the first | The palette stays put until its display is removed. |
| Click another app, then repeat while an owned dialog or OS permission prompt is open | External focus loss dismisses by default. The dialog and prompt do not. |
| Switch apps before the palette closes | Dismissal leaves focus with the chosen app. |
| Lose paste support while a result is highlighted | Withdraw Paste. Authorized Copy still requires explicit selection. |
| Change the clipboard while Paste temporarily uses it | Keep the newer clipboard contents. Send no input to another window. |
| Remove the highlighted item from a dedicated view while its preview is open | The preview closes and the view's own selection rules apply. |
| Fail an action after dismissal | The menu bar reports it without sensitive details. The palette does not reopen or take focus. |

### Layouts

| Action | Expected result |
|---|---|
| Cycle layouts on name hits with `fs:index` only. Separately enter a folder with `fs:read` and type while it loads | Layout changes preserve row keys and issue zero queries. Only explicit navigation loads Miller data. Ignore superseded results. Back restores the picker with fresh bindings. |
| Request a layout the command does not support | Return `unsupported_layout`. An unavailable default is skipped instead. |
| Control a view's layout from `config.toml` | Show that source and disable “Save as default”. |
| Cycle layouts, dismiss, then return to the view | The saved or configured preference applies. Cycling alone saves nothing. |
| Narrow the window or enlarge text at each [collapse range](../design/dwight-ui-design.md#52-responsive-collapse) | Miller drops its parent first. Miller and Preview then show results only, and `Space` opens Quick Preview. The saved layout is unchanged. |
| Change `compact` results between one, eight and zero rows | Search stays anchored and height changes immediately. The native window does not resize. |
| Scroll a result list much taller than the window | Only visible rows and a small overscan are shaped and drawn. |
| Move the highlight before 25 ms have passed, then stop | No preview is requested for the item passed over. One is requested for the final item. |

### Accessibility

| Action | Expected result |
|---|---|
| Move through results and controls with a screen reader | Names, roles, selection, focus and control values are exposed. Result counts and errors are announced without moving focus. |
| Switch between Insert and Normal | The footer shows the mode and a screen reader announces it. |
| Complete each task using only the keyboard | `Tab` and `Shift+Tab` reach search, filters, results, a scrollable preview and Actions. Focus is always visible and distinct from the highlight. |
| Turn on reduced motion, switch layouts and scroll | Spring transitions and animated scrolling are skipped. |
| Turn on high contrast | Highlight, focus and status remain distinguishable without color. In Miller, `▸` marks the ancestor path. |
