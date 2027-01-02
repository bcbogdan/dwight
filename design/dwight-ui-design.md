# Dwight — Minimal UI Language & Design System

*Assistant to the Regional Command Manager.*

> **Design Status:** Draft (Minimal UI with Beet Enamel Pin Identity)\
> **Design Lineage:** [`bcbogdan/macnkeys`](https://github.com/bcbogdan/macnkeys), with Obsidian and Paper themes and Mustard Gold and Beet accents.\
> **Target Renderer:** [`anomalyco/rune`](https://github.com/anomalyco/rune) pure-Rust GPU SDF renderer with analytic springs at the display’s refresh rate (`apps/dwight-ui`).\
> **Interactive Preview:** [dwight-ui-preview.html](dwight-ui-preview.html)\
> **Combined PDF:** [dwight-ui-and-identity-spec.pdf](dwight-ui-and-identity-spec.pdf)

This document defines appearance. [UI](../docs/ui.md) defines keyboard behavior, focus and layout resolution. The interactive preview illustrates appearance and is not a product contract. Follow the [search specification](../docs/search.md#routing-a-query) for trigger syntax, matching and failure behavior. All sizes are logical pixels at 100% text scale.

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
| App, Dock, Finder, Linux desktop | [1024px master](assets/icons/dwight-icon-1024.png), [macOS icon](assets/icons/Dwight.icns), [AppIcon manifest](assets/icons/AppIcon.appiconset/Contents.json) with its PNGs, and multi-size PNGs ([16px](assets/icons/dwight-16.png), [24px](assets/icons/dwight-24.png), [32px](assets/icons/dwight-32.png), [48px](assets/icons/dwight-48.png), [64px](assets/icons/dwight-64.png), [128px](assets/icons/dwight-128.png), [256px](assets/icons/dwight-256.png), [512px](assets/icons/dwight-512.png)) | Full-color Beet artwork with the transparent canvas padding preserved |
| Menu bar & tray | [Template SVG](assets/icons/dwight-menubar-template.svg) (`viewBox="0 0 18 18"`, `fill="currentColor"`), [Linux symbolic SVG](assets/icons/dwight-menubar-symbolic.svg), and [18px @1x](assets/icons/dwight-menubar-template@1x.png), [36px @2x](assets/icons/dwight-menubar-template@2x.png), [54px @3x](assets/icons/dwight-menubar-template@3x.png) PNGs | One 18pt template on a transparent background. `dwight-menubar-template.svg` uses `currentColor` so previews and symbolic hosts tint it cleanly; mark the native macOS image as a template so the OS applies its own tint. Keep the smaller raised spectacles and the space above the mouth. |
| Monochrome identity | [Black SVG](assets/icons/dwight-mark-mono.svg) / [PNG](assets/icons/dwight-mark-mono.png) or [high-contrast white SVG](assets/icons/dwight-mark-mono-white.svg) / [PNG](assets/icons/dwight-mark-mono-white.png) | Use the black mark on light surfaces and the white mark on dark surfaces. The white mark’s clear glasses and facial details show the surface through the artwork. |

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
| `raised` | `20–24px` monochrome icon tiles (scaled with `text_scale`) | `#262321` | `#EAE3D9` | `Theme.raised` |
| `selection` | Warm neutral fill for the highlighted item | `#3B3531` | `#DED3C3` | `Theme.selection` |
| `hover` | Pointer hover wash | `rgba(239,232,223,0.032)` | `rgba(35,31,29,0.030)` | `Theme.hover` |
| `hairline` | Inset `1px` dividers inside `ListSurface` | `rgba(239,232,223,0.065)` | `rgba(35,31,29,0.075)` | `Theme.hairline` |
| `button` | Hover wash for quiet chrome buttons (`Actions`, toolbar links) | `rgba(239,232,223,0.070)` | `rgba(35,31,29,0.065)` | `Theme.button` |
| `window_rim` | Overlay SDF edge stroke | `rgba(239,232,223,0.085)` | `rgba(35,31,29,0.100)` | `Theme.highlight` |
| `highlight_hi` | `1px` inset top specular rim on the overlay chassis | `rgba(255,250,245,0.140)` | `rgba(255,255,255,0.850)` | `Theme.highlightHi` |

### 2.2 Ink, Accents & Semantic Status

| Token | Role | Obsidian (Dark) | Paper (Light) | Required contrast |
| :--- | :--- | :---: | :---: | :---: |
| `text` | Titles, search input, Calculator result (*Paper Ink*) | `#EFE8DF` | `#231F1D` | `4.5:1` |
| `text_dim` | Subtitles, headers, paths, counts, file metadata, line numbers, placeholders (*Stone*) | `#A9A097` | `#5C534D` | `4.5:1` |
| `faint` | Decoration only: chevrons beside an already labeled folder | `#6E6660` | `#ABA198` | Exempt |
| `gold` | **`3px` selection rail** (non-destructive), caret, running dot, content-match line (*Mustard Gold*) | `#E7AA32` | `#996200` | `3:1` |
| `gold_text` | Matched characters | `#F3AF32` | `#824900` | `4.5:1` |
| `focus` | Focus ring and search underline | `#E3C489` | `#835200` | `3:1` |
| `gold_line` | Content-match line wash | `rgba(231,170,50,0.085)` | `rgba(153,98,0,0.09)` | See pairs |
| `beet` | **Brand signature only**, never text | `#B5533E` | `#9C3B28` | Decorative |
| `danger` | **Destructive & error only** (text, icons, highlighted destructive action rail) | `#EC857D` | `#A8261E` | `4.5:1` |
| `danger_tint` | Highlight for a destructive action, composited over `surface_open` in place of `selection` | `rgba(236,133,125,0.12)` | `rgba(168,38,30,0.09)` | See pairs |

Never use `faint` for information. If removing the text would lose a fact, use `text_dim`.

### 2.3 Sculpted 3D Keycap Tokens (`Keycaps.swift` Bevel Math)

| Look | Face (top → bottom) | Side Bevel (top → bottom) | Top Rim (`0.75px` inset) | Legend | Usage |
| :--- | :--- | :--- | :---: | :---: | :--- |
| **`.ivory`** *(Primary Anchor)* | `#EFE5D8` → `#DDD0C0` *(Dark)* / `#FFFEF9` → `#FFF2D8` *(Light)* | `#BEB09E` → `#8E7F6F` / `#D6C7B5` → `#9D8566` | `rgba(255,255,255,0.62)` / `rgba(255,255,255,0.85)` | `#1F1B19` / `#231F1D` | `↵` for the current primary action; max 1 per window |
| **`.obsidian`** *(Quiet Hints)* | `#2C2927` → `#221F1E` / `#EAE2D7` → `#E0D6C9` | `#181615` → `#0E0C0C` / `#CBC0B2` → `#B0A393` | `rgba(239,232,223,0.11)` / `rgba(255,255,255,0.65)` | `#C2B9B0` / `#554D47` | All other shortcuts (`⌘.`, `⇧↵`, `⌘L`, `←`, `→`) |
| **`.pressed`** *(Mustard Gold Trigger)* | `#D4AE6A` → `#B58E4A` / `#D9B166` → `#C79C50` | `#8F6E35` → `#694F23` / `#9E7835` → `#785923` | None | `#1A140C` / `#1E160B` | Momentary press (`travel = front - rim`) |

- **Keycap geometry:** Height and minimum width `h = 20px × text_scale`, bottom bevel `front = 2.5px`, top and side bevel inset `rim = 1px`, pressed vertical depression `travel = front - rim = 1.5px` (`0px` under Reduced Motion). Outer squircle radius `0.28h`; inner face squircle radius `0.22h`.
- **Keycap drop shadow (`shadow_key`):** `0 1.5px 2px rgba(0,0,0,0.48)` in Obsidian and `0 1.5px 2px rgba(45,35,28,0.18)` in Paper; omitted while `.pressed`.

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
| `danger` | `background`, `surface`, `surface_open`, `segment`, `selection`, `danger_tint` over `surface_open` | `4.5:1` | `4.72` / `4.80` |
| Syntax colors and `text_dim` | `well`, `gold_line` over `well` | `4.5:1` | `4.90` / `4.75` |
| Keycap legends | Both ends of their own face gradient | `4.5:1` | `6.03` / `5.76` |
| `gold` | `background`, `surface`, `surface_open`, `well`, `selection` | `3:1` | `5.86` / `3.46` |
| `focus` | All §2.1 opaque surfaces | `3:1` | `7.20` / `4.48` |

The selection fill contrasts with the list at `1.42:1` in Obsidian and `1.46:1` in Paper (`1.72:1` in High-Contrast Dark and `1.65:1` in High-Contrast Light). Always draw the rail to identify the highlighted item. Hairlines, hover washes, `faint` and `beet` carry no meaning on their own.

### 2.6 High-Contrast Overrides

Apply these when the OS requests increased contrast. Keep other tokens unchanged. Use the system palette instead when the OS supplies forced colors.

| Token | Dark | Light |
| :--- | :---: | :---: |
| `background`, `surface` | `#000000` | `#FFFFFF` |
| `surface_open` | `#0D0C0C` | `#FFFFFF` |
| `well`, `bar` | `#000000` | `#F6F2EC` |
| `raised` | `#1C1918` | `#EFE8DE` |
| `selection`, `segment` | `#3A3431` | `#D5C8B5` |
| `text` | `#FFFFFF` | `#000000` |
| `text_dim` | `#DDD5CC` | `#38312D` |
| `gold` | `#F0C876` | `#6A4708` |
| `gold_text` | `#F5D594` | `#5A3C05` |
| `focus` | `#FFE0A0` | `#4A3000` |
| `danger` | `#FFB0A9` | `#8A1610` |
| `.obsidian` keycap legend | `#EFE8DF` | `#1A1715` |
| Keywords | `#F0A48E` | `#7D2818` |
| Types | `#ECCB8E` | `#5C3E07` |
| Functions | `#9CD0FA` | `#103E6B` |
| Strings | `#A2CCA9` | `#184D2C` |
| Attributes | `#D7B7ED` | `#512875` |
| Comments | `#9A9189` | `#5E554F` |

- **Syntax hierarchy:** All five High-Contrast code tokens meet WCAG AAA (`≥ 7.0:1`) on both `well` (`10.41–13.50:1` Dark / `8.60–9.86:1` Light) and `gold_line` over `well` (`9.49–12.32:1` Dark / `7.68–8.80:1` Light), while Comments remain strictly lower (`6.79:1` / `6.52:1` on `well`; `6.19:1` / `5.82:1` on `gold_line` over `well`) so comments stay visually recessed yet well above AA (`4.5:1`).
- **Structural strokes & markers:** Draw `hairline`, `window_rim`, pane boundaries, `.ivory` and `.obsidian` keycaps, and the Miller ancestor row with solid `1px` `text_dim` borders. Prefix the Miller ancestor row with a leading non-color `▸` path marker so the ancestor path stays unmistakable when `surface_open` and `bar` sit close in luminance. Increase the rail to `4px` and the focus ring to `3px`.

---

## 3. Typography and Text Scale

Bundle **Inter** (`400`, `500`, `600`, plus `650` match-character emphasis via its variable weight axis or a `600` static fallback) for interface text and **JetBrains Mono** (`400` for code/paths, `600` for monochrome icon initials and active Miller breadcrumbs). Both use the SIL Open Font License 1.1; ship their license files. Pin both versions for image comparisons; the [bundled versions](../apps/dwight-ui/assets/fonts/README.md) are recorded with the files. Do not bundle Apple's SF fonts. Render macOS modifier and return glyphs (`⌘`, `⌃`, `⌥`, `⇧`, `↵`) as custom vector paths (or from a pinned bundled symbol font) rather than relying on OS font fallback from Inter so golden PNG comparisons never drift across OS releases. Use system fallbacks for emoji and scripts missing from Inter, and check CJK, Arabic, Hebrew and combining marks during font qualification. The HTML preview uses local fonts when available and does not embed either family.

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
- **Scaling:** Follow the OS text scale and support 100–200%. Multiply every font size, line height, icon tile (`20–24px`), keycap height (`20px`) and fixed-width tabular column (such as List's `92px` time column). Treat bar and row heights as minimums that grow with their text and padding. Spacing, rails and radii stay fixed.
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

- **Inset focus ring offset:** Offset the `2px` (`3px` in High Contrast) inset `focus` ring inside the `3px` (`4px` in High Contrast) leading selection rail—starting the ring at `left = rail` on rows, Calculator cards and Action Panel items, and ending it at `bottom = rail` on Grid tiles—so the rail never covers the focus ring's adjacent edge.
- **Hero answers are items.** A highlighted Calculator card uses the same fill, rail and offset ring as a row.
- **Grid tiles** use a `3px` (`4px` HC) rail along the bottom edge plus the offset focus ring above it.
- **The Miller ancestor** uses `surface_open` and `text`, with no rail. It marks the path, not the highlight. In High Contrast, add a `1px` `text_dim` border and a leading `▸` marker (§2.6).
- **Preview panes** become a Tab stop when their content scrolls. Show the ring around the pane.

### 4.2 Focus and Vim cases

[Palette shortcuts](../docs/ui.md#keyboard-shortcuts) are authoritative. In search and results, `Ctrl+K` / `Ctrl+J` and `↑` / `↓` move the highlight without moving focus. Active IME composition takes priority.

| Vim setting | Search focused | Results focused | Footer mode label |
| :--- | :--- | :--- | :--- |
| Off | Text edits the query; `←` / `→` move the caret | Text returns to search; arrows navigate | None |
| Results only | Same as Off | `h/j/k/l` navigate; other text returns to search | None |
| Modal | **Insert:** same editing; `Esc` moves focus to results | **Normal:** `h/j/k/l`, `gg` / `G` navigate; `i` or `/` returns to the saved caret | `INSERT` / `NORMAL` |

Render the mode as plain `label` text in `text`, first in the footer. Never color it or place it in a pill. Reserve its width so switching modes does not shift hints.

### 4.3 Footer hints and the ivory rule

- **Derive hints from the current context.** Show `↵ Open` for an app, `⇧↵ Reveal` when supported and the Action Panel when available. For `fs a`, display guidance without a highlight or action hint. Calculator follows the same rule for `120 +`; a complete answer offers Copy and, where supported, Paste.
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

Anchor the `280px` panel above the Actions button on `surface_open`. Name the selected item at the top. Put destructive actions last, below a hairline, with a warning icon, `danger` text and an ellipsis if confirmation follows. When a destructive action is highlighted, use `danger_tint` over `surface_open` as its fill and `danger` for its leading selection rail (instead of `gold`), paired with the offset inset `focus` ring.

A confirmation names the action, target and consequence over a `78%` `background` scrim (`color-mix(in srgb, background 78%, transparent)`). Focus **Cancel** first. Label the other button with the verb, for example **Force Quit**, never “OK”. `Esc` cancels and restores the previous focus. The host decides which operations require confirmation.

---

## 5. Geometry and Responsive Layout

### 5.1 Layout sizes

Column ratios apply to the width left after `8px` outer padding and gutters.

| Layout | Window | Columns | Structure |
| :--- | :--- | :--- | :--- |
| `compact` | `680 × ≤440px` | 1 | `surface_open` Calculator card, a message or a `surface` list; `40px` one-line rows; inset hairlines aligned with row titles (`14px + 24px × text_scale + 11px`, `49px` at 100%) |
| `list` | `760 × 520px` | 1 | `48px` two-line rows, fixed-width tabular time column (`92px × text_scale`) with title-aligned hairlines (`14px + 92px × text_scale + 11px` when wide), and quiet filter controls |
| `preview` | `1040 × 620px` | `40 / 60` | `8px` gutter between `surface` results (`34px` dense rows, hairlines at `12px + 24px × text_scale + 9px`) and `surface_open` + `well` preview |
| `miller` | `1120 × 640px` | `20 / 35 / 45` | `6px` gutters across `bar` parent → `surface` current → `surface_open` + `well` preview |
| `grid` | `720 × 480px` | Fit `64px × text_scale` minimum tiles | `surface` tile matrix above a one-line inspection strip |

- **Header:** `46px` minimum on `background`. The search field has no box. Miller shows the path before its filter.
- **Footer:** `36px` minimum. Put mode and hints on the left, live status and Actions on the right.
- **Icon tiles & keycaps:** Monochrome icon tiles (`20–24px`, default `24px`) and keycaps (`h = 20px`, `front = 2.5px`, `rim = 1px`, `travel = 1.5px`) scale with `text_scale`.
- **Radii:** `16px` overlay, `12px` panes, `8px` wells, `6px` icon tiles and `0.28h` / `0.22h` keycaps.
- **Chrome elevation & scrim:** Overlay chassis uses a `1px` `window_rim` stroke, a `1px` inset top `highlight_hi` specular rim, and elevation shadow `shadow_win` (`0 8px 22px rgba(0,0,0,0.30), 0 2px 5px rgba(0,0,0,0.22)` in Obsidian; `0 8px 22px rgba(45,35,28,0.11), 0 2px 5px rgba(45,35,28,0.07)` in Paper). The Action Panel popover adds `0 14px 28px rgba(0,0,0,0.40)`. Confirmation dialogs dim the window beneath with a `78%` `background` scrim. Quiet chrome buttons (`Actions`) use the `button` hover wash.
- **Fixed max-bounds overlay surface (`compact`):** Allocate `compact`'s transparent overlay surface at its clamped maximum bounds (`width × min(440px, usable.bottom − top − 16)`) and update only the drawn SDF panel height immediately on result changes (passing pointer events through transparent exterior regions). Resize the native `NSWindow` and GPU swapchain only on explicit layout switches or display/scale changes, eliminating per-keystroke GPU swapchain reallocations.

### 5.2 Responsive collapse

Use the **usable area** of the [display chosen on open](../docs/ui.md#focus-recovery-and-accessibility), excluding docks, panels and menu bars.

```text
top    = usable.y + min(0.18 × usable.height, max(16, usable.height − 640 − 16))
height = min(layout.height, usable.bottom − top − 16)
width  = min(layout.width × min(text_scale, 1.25), usable.width − 32)
```

Every layout uses the same top position, including those shorter than Miller, so the search field stays anchored during a layout change. Target width grows up to `1.25×` with `text_scale` when usable space permits, preventing premature collapse at 125% (`compact`: `850 / 1.25 = 680 ≥ 560`; `preview`: `1300 / 1.25 = 1040 ≥ 720`; `miller`: `1400 / 1.25 = 1120 ≥ 960`) and keeping `preview` two-pane at 150% (`1300 / 1.5 = 867 ≥ 720`), while still collapsing `miller` to one column at 200% (`1400 / 2.0 = 700 < 720`). Height remains bounded by `layout.height` and usable space below `top`, scrolling pane contents when scaled text exceeds the body height.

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

### 6.1 Palette states

| State | Appearance and copy | `Enter` |
| :--- | :--- | :--- |
| Searching, no rows | “Searching…”; no fake result rows | [Press again](../docs/ui.md#fast-typing-and-activation) when a result is highlighted |
| Updating, old rows visible | Debounce by ~50–100 ms to avoid 60–120 Hz flicker during typing, then dim old rows to `text_dim`, remove highlight and ivory key, and show footer “Updating…” | Blocked immediately on edit; old rows cannot run |
| No matches | “No matches for ‘query’”; only local catalog searches may offer fallback actions | Runs a highlighted fallback, otherwise nothing |
| Permission denied | Name the blocked action and permission; offer **Copy instead** or **Open Settings** | Activates only the focused button |
| Retrying a failed read | Keep the draft; dim old rows; footer: “Retrying…” | Nothing until current results return |
| Shortcut conflict | Explain that Spotlight uses `⌘Space`; offer **Retry**, **Change shortcut** and **Skip** | Activates the focused button |
| Confirmation | Modal dialog described in §4.5 | Activates the focused button, initially Cancel |
| Modal Normal, no matches | Footer `NORMAL`; ring around empty results | Nothing |

### 6.2 Feature states

| Surface | Required behavior |
| :--- | :--- |
| App catalog building | Show progress for the selected search. Keep the previous permitted snapshot usable during a rebuild. |
| File search | Keep `fs ` results compact with parent paths. Show “Still listing…” by 50 ms if needed. After navigation, announce new matches without moving the selection. **Update results** reuses the listing; **Rescan** starts over. Suggest a narrower root at a cap. |
| Search failure | Distinguish an unavailable tool, timeout and completed miss. Offer setup or **Retry** on failure. Keep the query. `Enter` retries only with **Retry** focused. |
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
| Background presence | Template menu-bar image ([`dwight-menubar-template.svg`](assets/icons/dwight-menubar-template.svg), `@1x`/`@2x`/`@3x` PNGs) | StatusNotifierItem using [`dwight-menubar-symbolic.svg`](assets/icons/dwight-menubar-symbolic.svg) when available; app launcher using `dwight-{16,24,32,48,64,128,256,512}.png` otherwise | Notification-area icon from [`dwight.ico`](assets/icons/dwight.ico) |
| Window | Overlay with native Space handling | Overlay when supported; otherwise a normal focused window | Topmost overlay, subject to foreground rules |

- **Linux tray & desktop icons:** Use [`dwight-menubar-symbolic.svg`](assets/icons/dwight-menubar-symbolic.svg) (`currentColor`), or tint the template silhouette black or white for the panel because the host may not do it. Never use the detailed monochrome identity mark ([black](assets/icons/dwight-mark-mono.svg) / [white](assets/icons/dwight-mark-mono-white.svg)) at tray size. Install the hicolor app icon sizes ([16px](assets/icons/dwight-16.png), [24px](assets/icons/dwight-24.png), [32px](assets/icons/dwight-32.png), [48px](assets/icons/dwight-48.png), [64px](assets/icons/dwight-64.png), [128px](assets/icons/dwight-128.png), [256px](assets/icons/dwight-256.png), [512px](assets/icons/dwight-512.png)) for desktop entries and app launchers.
- **Normal window:** Use native decorations, a `360 × 320px` minimum and user-controlled placement and size. Keep the same header, focus and footer.
- **No transparency or custom shape:** Draw a square, opaque window with a visible rim and no simulated shadow.
- **Theme:** `system` follows the OS. Fall back to Obsidian if no preference is reported.

---

## 8. Rendering, Motion and Verification

- **Continuous squircle SDFs & resize:** Use the radii in §5.1. Render `compact` inside a fixed max-bounds transparent overlay surface (§5.1) so result-driven height changes update only the drawn SDF panel immediately without resizing the native `NSWindow` or reallocating the GPU swapchain; resize the native window/swapchain only on explicit layout switches or display changes. Check the compact panel on a [signed Mac build](../docs/roadmap.md#macos-launch-matrix). Measure missed frames and verify zero per-keystroke swapchain reallocations in `compact` at 120 Hz alongside explicit layout-switch measurements.
- **Analytic springs:** `quick` (`ω₀=36, ζ=1.0`) for hover, `press` (`ω₀=28.6, ζ=0.60`) for keycap depression and `standard` (`ω₀=24.0, ζ=0.96`) for layout changes. Clamp the underdamped `press` spring (~9.5% overshoot) to `0 ≤ travel ≤ front` so the keycap face never clips past the bottom bevel. Render at the display's refresh rate.
- **Immediate feedback:** Selection, focus, typing, result-driven height and error states update in the next frame. Keep the top anchored. Reserve window springs for explicit layout switches. Never animate the highlight between rows.
- **Mandatory list virtualization:** Virtualize all result lists (`compact`, `list`, `preview`, `miller` columns) by default—shaping and rendering only visible rows plus a small overscan—paired with a Root Search catalog display cap (e.g., top 50 rows) so text shaping and draw cost stay `O(viewport)` regardless of list size.
- **Viewport-first code previews:** Highlight and shape only the visible ~80–120 lines around the top or content-match line immediately to stay within the 75 ms P95 preview budget (including the 25 ms dwell), and lazily highlight the remainder of the 64 KiB excerpt on scroll or off-thread.
- **Reduced motion:** Apply final geometry and scroll position immediately. Keep the caret steady and show pressed keys through color without travel.
- **Contrast test:** Port `macnkeys`'s `ThemeContrastTests.swift` as `cargo test -p dwight-ui wcag_aa_contrast`. Check every pair in [§2.5](#25-contrast-pairs) in Obsidian, Paper and both high-contrast themes against its own threshold. Composite translucent colors before measuring.
- **Image comparisons:** Cover every layout in both themes, search and results focus, a selected hero, the Action Panel, each palette state, 200% text and each collapse range. Test native accessibility output and real window placement separately.
