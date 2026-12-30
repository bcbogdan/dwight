# Dwight — Minimal UI Language & Design System

*Assistant to the Regional Command Manager.*

> **Design Status:** v2.3 (Minimal UI with Beet Enamel Pin Identity)\
> **Design Lineage:** [`bcbogdan/macnkeys`](https://github.com/bcbogdan/macnkeys), with Obsidian and Paper themes and Mustard Gold and Beet accents.\
> **Target Renderer:** [`anomalyco/rune`](https://github.com/anomalyco/rune) pure-Rust GPU SDF renderer with analytic springs at the display’s refresh rate (`apps/dwight-ui`).\
> **Interactive Preview:** [dwight-ui-preview.html](dwight-ui-preview.html)\
> **Combined PDF:** [dwight-ui-and-identity-spec.pdf](dwight-ui-and-identity-spec.pdf)

This document defines appearance. [Command palette](../docs/PALETTE.md) defines keyboard behavior, focus and layout resolution, and takes precedence if the two disagree. All sizes are logical pixels at 100% text scale.

[Principles](#1-core-aesthetic-principle-quiet-obsidian-scarce-accent) · [Color](#2-semantic-color-tokens) · [Type](#3-typography-and-text-scale) · [Selection and focus](#4-selection-focus-and-actions) · [Geometry](#5-geometry-and-responsive-layout) · [States](#6-states) · [Platforms](#7-platform-behavior) · [Rendering](#8-rendering-motion-and-verification)

---

## 1. Core Aesthetic Principle: Quiet Obsidian, Scarce Accent

**Dwight** borrows `macnkeys`'s defining rule: *"Surfaces are told apart by tone; lines only separate items inside one."* Accent restraint keeps the command palette calm, with color reserved for position, focus and meaning.

1. **Neutrals carry 95% of the interface:** In **Obsidian**, the list sits on a near-black base and the preview is a shade lighter. In **Paper**, a warm frame surrounds a bright list and a cream preview. No frosted-glass blur, colored mode pills or box around the search input.
2. **Mustard Gold is the sole active accent:** Use bright brass (`#E7AA32`) on Obsidian and deep gold (`#996200`) on Paper for the **`3px` leading selection rail**, caret and running dots. Use the dedicated gold shades below for focus, matched characters, pressed keycaps and code highlights. Keep selected rows warm and neutral (`#3B3531` / `#DED3C3`).
3. **Beet (`#B5533E`) stays scarce inside the interface (< 2% of pixels):** Use it for small brand details on identity surfaces such as About and Settings. The full-color app icon uses its own deeper Beet for its background. **True crimson (`#EC857D` / `#A8261E`) appears only for destructive actions (`Force Quit`, `Move to Trash`, `Shut Down`) and genuine errors.** Always pair it with a word or icon.
4. **One bright tactile anchor per window:** Preserve `macnkeys`'s dual-squircle 3D keycap geometry (`Keycaps.swift`). Only the key that runs the current primary action wears warm `.ivory`; every other hint uses quiet `.obsidian`. See [the ivory rule](#43-footer-hints-and-the-ivory-rule).
5. **Typography over badge clutter:** Counts, languages, permissions, categories, meeting services and rate ages render as plain muted text. See [badges and filters](#44-badges-and-filters). Icon tiles stay warm-stone monochrome until their row is selected.

### 1.1 App Identity & Placement

The approved **Beet Enamel Pin** is Dwight’s app icon. Its tilted cap, square brass spectacles, and pointed collar make up the silhouette. Use it at the app level and in identity areas such as About and Settings. In the interactive preview it identifies the design system above the layout examples. All five layout headers keep the search field as their focus.

| Surface | Asset | Appearance |
| :--- | :--- | :--- |
| App, Dock, Finder | [1024px master](assets/icons/dwight-icon-1024.png), [macOS icon](assets/icons/Dwight.icns), or [AppIcon manifest](assets/icons/AppIcon.appiconset/Contents.json) with its PNGs | Full-color Beet artwork with the transparent canvas padding preserved |
| Menu bar | [Template SVG](assets/icons/dwight-menubar-template.svg) and [18px @1x](assets/icons/dwight-menubar-template@1x.png), [36px @2x](assets/icons/dwight-menubar-template@2x.png), [54px @3x](assets/icons/dwight-menubar-template@3x.png) PNGs | One 18pt template on a transparent background. Mark the native image as a template so macOS applies its own tint. Keep the smaller raised spectacles and the space above the mouth. |
| Monochrome identity | [Black SVG](assets/icons/dwight-mark-mono.svg) or [high-contrast white SVG](assets/icons/dwight-mark-mono-white.svg) | Use the black mark on light surfaces and the white mark on dark surfaces. The white mark’s clear glasses and facial details show the surface through the artwork. |

The full-color icon stays the same in Obsidian and Paper. Its artwork palette is separate from the UI tokens below; never sample interface colors from the icon. The preview tints the menu-bar specimen with the active theme’s foreground to illustrate the native template behavior. See [platform fallbacks](#7-platform-behavior) for Linux and Windows.

---

## 2. Semantic Color Tokens

### 2.1 Surfaces & Neutrals

| Token | Role | Obsidian (Dark) | Paper (Light) | `macnkeys` Origin |
| :--- | :--- | :---: | :---: | :--- |
| `background` | Overlay chassis, header & footer base | `#100F10` | `#F1ECE5` | `Theme.background` |
| `surface` | Primary `ListSurface`, active `miller` column, icon tile on a selected row | `#1D1B1B` | `#FFFEFA` | `Theme.surface` |
| `surface_open` | Preview pane, Calculator card, Action Panel, dialog | `#272323` | `#FAF6EF` | `Theme.surfaceOpen` |
| `well` | Code preview, text fields, segment track | `#151313` | `#EDE7DE` | `Theme.well` |
| `bar` | Recessed `miller` parent column | `#171515` | `#EAE3D9` | `Theme.bar` |
| `segment` | Active segmented control option | `#2C2826` | `#FDFBF7` | `Theme.segment` |
| `raised` | `20–24px` monochrome icon tiles | `#262321` | `#EAE3D9` | `Theme.raised` |
| `selection` | Warm neutral fill for the highlighted item | `#3B3531` | `#DED3C3` | `Theme.selection` |
| `hover` | Pointer hover wash | `rgba(239,232,223,0.032)` | `rgba(35,31,29,0.030)` | `Theme.hover` |
| `hairline` | Inset `1px` dividers inside `ListSurface` | `rgba(239,232,223,0.065)` | `rgba(35,31,29,0.075)` | `Theme.hairline` |
| `window_rim` | Overlay SDF edge stroke | `rgba(239,232,223,0.085)` | `rgba(35,31,29,0.100)` | `Theme.highlight` |

### 2.2 Ink, Accents & Semantic Status

| Token | Role | Obsidian (Dark) | Paper (Light) | Required contrast |
| :--- | :--- | :---: | :---: | :---: |
| `text` | Titles, search input, Calculator result (*Paper Ink*) | `#EFE8DF` | `#231F1D` | `4.5:1` |
| `text_dim` | Subtitles, headers, paths, counts, file metadata, line numbers, placeholders (*Stone*) | `#A9A097` | `#5C534D` | `4.5:1` |
| `faint` | Decoration only: chevrons beside an already labeled folder | `#6E6660` | `#ABA198` | Exempt |
| `gold` | **`3px` selection rail**, caret, running dot, content-match line (*Mustard Gold*) | `#E7AA32` | `#996200` | `3:1` |
| `gold_text` | Matched characters | `#F3AF32` | `#824900` | `4.5:1` |
| `focus` | Focus ring and search underline | `#E3C489` | `#835200` | `3:1` |
| `gold_line` | Content-match line wash | `rgba(231,170,50,0.085)` | `rgba(153,98,0,0.09)` | See pairs |
| `beet` | **Brand signature only**, never text | `#B5533E` | `#9C3B28` | Decorative |
| `danger` | **Destructive & error only** | `#EC857D` | `#A8261E` | `4.5:1` |
| `danger_tint` | Highlight for a destructive action, composited over `surface_open` in place of `selection` | `rgba(236,133,125,0.12)` | `rgba(168,38,30,0.09)` | See pairs |

Never use `faint` for information. If removing the text would lose a fact, use `text_dim`.

### 2.3 Sculpted 3D Keycap Tokens (`Keycaps.swift` Bevel Math)

| Look | Face (top → bottom) | Side Bevel (top → bottom) | Legend | Usage |
| :--- | :--- | :--- | :---: | :--- |
| **`.ivory`** *(Primary Anchor)* | `#EFE5D8` → `#DDD0C0` *(Dark)* / `#FFFEF9` → `#FFF2D8` *(Light)* | `#BEB09E` → `#8E7F6F` / `#D6C7B5` → `#9D8566` | `#1F1B19` / `#231F1D` | `↵` for the current primary action; max 1 per window |
| **`.obsidian`** *(Quiet Hints)* | `#2C2927` → `#221F1E` / `#EAE2D7` → `#E0D6C9` | `#181615` → `#0E0C0C` / `#CBC0B2` → `#B0A393` | `#C2B9B0` / `#554D47` | All other shortcuts (`⌘.`, `⇧↵`, `⌘L`, `←`, `→`) |
| **`.pressed`** *(Mustard Gold Trigger)* | `#D4AE6A` → `#B58E4A` / `#D9B166` → `#C79C50` | `#8F6E35` → `#694F23` / `#9E7835` → `#785923` | `#1A140C` / `#1E160B` | Momentary press (`travel = front - rim`) |

### 2.4 Muted Code Syntax Tokens (Inside Sunken `well`)

| Scope | Obsidian (Dark) | Paper (Light) |
| :--- | :---: | :---: |
| Keywords (`pub`, `enum`, `fn`) — *Warm Copper* | `#CE836D` | `#994432` |
| Types (`LayoutMode`, `Spring`) — *Pale Mustard* | `#D5B57B` | `#7A5615` |
| Functions (`spring`, `ascend`) — *Blue* | `#82BBE8` | `#1C5689` |
| Strings — *Soft Sage* | `#8BB395` | `#2C6843` |
| Attributes (`#[derive]`) — *Violet* | `#C3A1D8` | `#6D4093` |
| Comments — *Ash* | `#968C84` | `#645A53` |

### 2.5 Contrast Pairs

Test these combinations in both themes before antialiasing. Composite translucent layers in sRGB without rounding the channels. Compare the full contrast ratio to the threshold; round only the displayed values below.

| Foreground | Allowed backgrounds | Required | Lowest: Obsidian / Paper |
| :--- | :--- | :---: | :---: |
| `text` | All §2.1 opaque surfaces | `4.5:1` | `9.93` / `11.06` |
| `text_dim` | All §2.1 opaque surfaces | `4.5:1` | `4.69` / `5.08` |
| `gold_text` | `surface`, `surface_open`, `selection` | `4.5:1` | `6.32` / `4.90` |
| `danger` | `background`, `surface`, `surface_open`, `selection`, `danger_tint` over `surface_open` | `4.5:1` | `4.72` / `4.80` |
| Syntax colors and `text_dim` | `well`, `gold_line` over `well` | `4.5:1` | `4.90` / `4.75` |
| Keycap legends | Both ends of their own face gradient | `4.5:1` | `6.03` / `5.76` |
| `gold` | `surface`, `surface_open`, `well`, `selection` | `3:1` | `5.86` / `3.46` |
| `focus` | All §2.1 opaque surfaces | `3:1` | `7.20` / `4.48` |

The selection fill contrasts with the list at `1.42:1` in Obsidian and `1.46:1` in Paper. Always draw the rail to identify the highlighted item. Hairlines, hover washes, `faint` and `beet` carry no meaning on their own.

### 2.6 High-Contrast Overrides

Apply these when the OS requests increased contrast. Keep other tokens unchanged. Use the system palette instead when the OS supplies forced colors.

| Token | Dark | Light |
| :--- | :---: | :---: |
| `background`, `surface` | `#000000` | `#FFFFFF` |
| `surface_open` | `#0D0C0C` | `#FFFFFF` |
| `well`, `bar` | `#000000` | `#F6F2EC` |
| `raised` | `#1C1918` | `#EFE8DE` |
| `selection`, `segment` | `#3A3431` | `#E2D8CA` |
| `text` | `#FFFFFF` | `#000000` |
| `text_dim` | `#DDD5CC` | `#38312D` |
| `gold` | `#F0C876` | `#6A4708` |
| `gold_text` | `#F5D594` | `#5A3C05` |
| `focus` | `#FFE0A0` | `#4A3000` |
| `danger` | `#FFB0A9` | `#8A1610` |
| Comments | `#C9C0B7` | `#453D38` |

Draw `hairline`, `window_rim` and pane boundaries as solid `1px` `text_dim` strokes. Increase the rail to `4px` and the focus ring to `3px`.

---

## 3. Typography and Text Scale

Bundle **Inter** for interface text and **JetBrains Mono** for code and paths. Both use the SIL Open Font License 1.1; ship their license files. Pin both versions for image comparisons. Do not bundle Apple's SF fonts. Use system fallbacks for emoji and scripts missing from Inter, and check CJK, Arabic, Hebrew and combining marks in Phase 0. The HTML preview uses local fonts when available and does not embed either family.

| Style | Size / line | Weight | Use |
| :--- | :---: | :---: | :--- |
| `result` | `22 / 28` | 600 | Calculator answer |
| `input` | `15 / 22` | 400 | Search and text fields |
| `title` | `13 / 18` | 500 | Row and pane titles |
| `body` | `13 / 18` | 400 | Dialogs, previews, chat |
| `caption` | `12 / 16` | 400 | Subtitles, paths, metadata, status |
| `label` | `11 / 16` | 600 | Section headings, footer hints, keycaps, icon initials |
| `code` | `12 / 18` | 400 mono | Source, permissions |

- **Minimum:** Never render information below `11px` at 100% scale. Use tabular figures for times, counts and results.
- **Scaling:** Follow the OS text scale and support 100–200%. Multiply every font size and line height. Treat bar and row heights as minimums that grow with their text and padding. Spacing, rails and radii stay fixed.
- **Reflow:** Divide the window width by the text scale before choosing a [responsive layout](#52-responsive-collapse). At 200%, Miller therefore becomes a single column.
- **Truncation:** Keep row titles on one line with an end ellipsis. Truncate paths in the middle so the filename remains visible. Keep the full value in the accessible name. Wrap dialog text, errors and chat; never truncate a destructive target or resolved URL.

---

## 4. Selection, Focus and Actions

### 4.1 Highlight and focus

The highlight says what `Enter` runs. Focus says where the next key goes. They need different marks.

| Situation | Search field | Highlighted item |
| :--- | :--- | :--- |
| Search focused | Gold caret and `2px` `focus` underline | `selection` fill and `3px` `gold` rail |
| Results focused | No caret or underline; query stays visible | Fill, rail and `2px` inset `focus` ring |
| Results focused, no items | No caret or underline | `2px` `focus` ring around the empty results pane |
| Action Panel focused | No caret or underline | Result keeps fill and rail; highlighted action gets fill, rail and ring |
| Button, filter or field focused | No search caret or underline | Result keeps fill and rail; the control gets a `2px` ring |
| Pointer hover | Unchanged | `hover` wash only; it never looks selected |

- **Hero answers are items.** A highlighted Calculator card uses the same fill, rail and ring as a row.
- **Grid tiles** use a `3px` rail along the bottom edge plus the same focus ring.
- **The Miller ancestor** uses `surface_open` and `text`, with no rail. It marks the path, not the highlight.
- **Preview panes** become a Tab stop when their content scrolls. Show the ring around the pane.

### 4.2 Focus and Vim cases

[Palette shortcuts](../docs/PALETTE.md#keyboard-shortcuts) are authoritative. In search and results, `Ctrl+K` / `Ctrl+J` and `↑` / `↓` move the highlight without moving focus. Active IME composition takes priority.

| Vim setting | Search focused | Results focused | Footer mode label |
| :--- | :--- | :--- | :--- |
| Off | Text edits the query; `←` / `→` move the caret | Text returns to search; arrows navigate | None |
| Results only | Same as Off | `h/j/k/l` navigate; other text returns to search | None |
| Modal | **Insert:** same editing; `Esc` moves focus to results | **Normal:** `h/j/k/l`, `gg` / `G` navigate; `i` or `/` returns to the saved caret | `INSERT` / `NORMAL` |

Render the mode as plain `label` text in `text`, first in the footer. Never color it or place it in a pill. Reserve its width so switching modes does not shift hints.

### 4.3 Footer hints and the ivory rule

- **Derive hints from the current context.** For `32% of 540`, show `↵ Copy` and `⇧↵ Paste`. For an app, show `↵ Open` and `⇧↵ Reveal`. Omit an unavailable secondary action.
- **Match focus.** Show `← Parent` and `→ Enter` or `→ Open` in Miller only while results have focus. In search those keys move the caret. `↵` remains the primary action.
- **Use one ivory key.** It belongs to the footer's `↵`. When the Action Panel opens, the footer changes to obsidian `Esc Close` and the highlighted action gets the ivory `↵`. Dialogs use focused buttons and no ivory key.
- **Never promise a blocked action.** With loading rows, empty results or confirmation pending, remove the ivory key.
- **Show only registered shortcuts.** Use `Mod+.` for actions. Reserve `Ctrl+K` and `Ctrl+J` for navigation on all platforms. Destructive actions have no accelerator.
- **Tab order:** Search → filters → results → scrollable preview → Actions. Hint text is not a Tab stop.

### 4.4 Badges and filters

- **Badge accessories** are semantic text, not shapes. Render them right-aligned in `caption` and `text_dim`, joined by ` · ` in provider order. Example: `Zoom · In 8m`.
- **Status** uses a word plus an optional icon. The running dot must also expose “Running” to accessibility APIs. Never communicate status by color alone.
- **Filters** use a segmented control for up to four short options and a text menu button such as `All calendars ▾` for more. Expose the selected value.
- **Narrow rows** drop the least important accessory first. Keep the title and any warning.

### 4.5 Action Panel and confirmation

Anchor the `280px` panel above the Actions button on `surface_open`. Name the selected item at the top. Put destructive actions last, below a hairline, with a warning icon, `danger` text and an ellipsis if confirmation follows.

A confirmation names the action, target and consequence. Focus **Cancel** first. Label the other button with the verb, for example **Force Quit**, never “OK”. `Esc` cancels and restores the previous focus. The host decides which operations require confirmation.

---

## 5. Geometry and Responsive Layout

### 5.1 Layout sizes

Column ratios apply to the width left after `8px` outer padding and gutters.

| Layout | Window | Columns | Structure |
| :--- | :--- | :--- | :--- |
| `compact` | `680 × ≤440px` | 1 | `surface_open` Calculator card above a `surface` list; `40px` one-line rows; `49px` inset hairlines |
| `list` | `760 × 520px` | 1 | `48px` two-line rows, fixed-width tabular time column and quiet filter controls |
| `preview` | `1040 × 620px` | `40 / 60` | `8px` gutter between `surface` results and `surface_open` + `well` preview |
| `miller` | `1120 × 640px` | `20 / 35 / 45` | `6px` gutters across `bar` parent → `surface` current → `surface_open` + `well` preview |
| `grid` | `720 × 480px` | Fit `64px` minimum tiles | `surface` tile matrix above a one-line inspection strip |

- **Header:** `46px` minimum on `background`. The search field has no box. Miller shows the path before its filter.
- **Footer:** `36px` minimum. Put mode and hints on the left, live status and Actions on the right.
- **Radii:** `16px` overlay, `12px` panes, `8px` wells, `6px` icon tiles and `0.28h` / `0.22h` keycaps.

### 5.2 Responsive collapse

Use the active display's **usable area**, excluding docks, panels and menu bars.

```text
top    = usable.y + min(0.18 × usable.height, max(16, usable.height − 640 − 16))
height = min(layout.height, usable.bottom − top − 16)
width  = min(layout.width, usable.width − 32)
```

Every layout uses the same top position, including those shorter than Miller. The search field therefore stays anchored during a layout change.

Choose columns from `effective width = width / text scale`:

| Effective width | Miller | Preview | Other layouts |
| :--- | :--- | :--- | :--- |
| `≥960px` | Parent, current, preview | Results and preview | Full |
| `720–959px` | Drop parent; current and preview at `40 / 60` | Results and preview | Full |
| `560–719px` | Current only | Results only | Full, with grid columns reduced to fit |
| `<560px` | Current only | Results only | Move List times into subtitles; drop Compact kind labels |

- **Keep every task reachable.** The breadcrumb and `←` still reach a hidden parent. With results focused, `Space` opens Quick Preview over the results; `Space` or `Esc` closes it and restores focus.
- **Header order:** Keep search at least `180px` wide at 100% text, scaled with text. Put Miller's breadcrumb on its own line below `720px` effective width. Below `560px`, filters may also wrap.
- **Footer order:** On narrow windows drop layout, then secondary hints. Always keep the mode label, primary action, warning status and Actions button.
- **Minimum:** Target `360 × 320px`. Below that, scroll the body and keep search visible. Collapsing never changes the saved layout.

---

## 6. States

Keep search editable in every state unless a dialog has focus. Put routine progress in the footer. Put problems the user can fix beside the affected content. Announce changes once and leave focus in place.

### 6.1 Phase 1

| State | Appearance and copy | `Enter` |
| :--- | :--- | :--- |
| Connecting | Draft and caret stay live; footer: “Connecting…” | Keep the draft; ask for another press when results arrive |
| Searching, no rows | “Searching…”; no fake result rows | [Pending rule](../docs/PALETTE.md#fast-typing-and-activation) applies for 100 ms |
| Updating, old rows visible | Dim old rows to `text_dim`; remove highlight and ivory key; footer: “Updating…” | Old rows cannot run |
| Pending `Enter` expired | Highlight the new top result; footer: “Press Enter to run” | Runs the highlighted result |
| No matches | “No matches for ‘query’”; list permitted fallback actions below | Runs a highlighted fallback, otherwise nothing |
| Partial failure | Keep valid rows; add “File Search didn’t respond” and **Retry** | Runs the highlighted valid result |
| Permission denied | Name the blocked action and permission; offer **Copy instead** or **Open Settings** | Activates only the focused button |
| Reconnecting | Keep the draft; dim old rows; footer: “Reconnecting…” | Nothing until current results return |
| Shortcut conflict | Explain that Spotlight uses `⌘Space`; offer **Retry**, **Change shortcut** and **Skip** | Activates the focused button |
| Confirmation | Modal dialog described in §4.5 | Activates the focused button, initially Cancel |
| Modal Normal, no matches | Footer `NORMAL`; ring around empty results | Nothing |

### 6.2 Later phases

| Surface | Required behavior |
| :--- | :--- |
| Index building | Show progress in the footer. Results from other sources remain usable. |
| Snippet fields | Show a label, text field and live preview. Put an error directly below its field. The query is replaced by a breadcrumb. |
| Quicklink prompt | Show the saved host and full resolved URL before Open. Disable Open while a required value is empty. |
| AI Chat | Show provider and model above the composer. `Enter` sends; `Shift+Enter` adds a line. Replace Send with Stop while streaming. |
| Interrupted chat | Keep the partial text, label it “Stopped · partial reply” and offer Copy Response and Retry. Never retry automatically. |
| First remote send | State what the provider receives and require an explicit Continue. |
| Inline slider | Show label, value and range. Focus rings the slider; arrow keys change its value without moving the result highlight. |

---

## 7. Platform Behavior

| Element | macOS | Linux | Windows (future) |
| :--- | :--- | :--- | :--- |
| `Mod` keycap | `⌘` | `Ctrl` | `Ctrl` |
| Other keycaps | `⌃`, `⇧`, `↵` | `Ctrl`, `Shift`, `Enter` | `Ctrl`, `Shift`, `Enter` |
| Secondary file action | Reveal in Finder | Reveal in file manager, or Open containing folder | Reveal in File Explorer |
| Background presence | Template menu-bar image | StatusNotifierItem when available; app launcher otherwise | Notification-area icon from [`dwight.ico`](assets/icons/dwight.ico) |
| Window | Overlay with native Space handling | Overlay when supported; otherwise a normal focused window | Topmost overlay, subject to foreground rules |

- **Linux tray:** Tint the template silhouette black or white for the panel because the host may not do it. Never use the detailed monochrome identity mark at tray size.
- **Normal window:** Use native decorations, a `360 × 320px` minimum and user-controlled placement and size. Keep the same header, focus and footer.
- **No transparency or custom shape:** Draw a square, opaque window with a visible rim and no simulated shadow.
- **Theme:** `system` follows the OS. Fall back to Obsidian if no preference is reported.

---

## 8. Rendering, Motion and Verification

- **Continuous squircle SDFs:** Use the radii in §5.1.
- **Analytic springs:** `quick` (`ω₀=36, ζ=1.0`) for hover, `press` (`ω₀=28.6, ζ=0.60`) for keycap depression and `standard` (`ω₀=24.0, ζ=0.96`) for layout changes. Render at the display's refresh rate.
- **Immediate feedback:** Selection, focus, typing and error states update in the next frame. Never animate the highlight between rows.
- **Reduced motion:** Apply final geometry and scroll position immediately. Keep the caret steady and show pressed keys through color without travel.
- **Contrast test:** Port `macnkeys`'s `ThemeContrastTests.swift` as `cargo test -p dwight-ui wcag_aa_contrast`. Check every pair in [§2.5](#25-contrast-pairs) in Obsidian, Paper and both high-contrast themes against its own threshold. Composite translucent colors before measuring.
- **Image comparisons:** Cover every layout in both themes, search and results focus, a selected hero, the Action Panel, each Phase 1 state, 200% text and each collapse range. Test native accessibility output and real window placement separately.
