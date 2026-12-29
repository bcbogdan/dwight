# Dwight — Minimal UI Language & Design System

*Assistant to the Regional Command Manager.*

> **Design Status:** v2.1 (Minimal UI with Beet Enamel Pin Identity)  
> **Design Lineage:** Architectural UI grammar from [`bcbogdan/macnkeys`](https://github.com/bcbogdan/macnkeys) × restrained **Obsidian, Mustard Gold & Beet** metallurgy (*Obsidian* Dark & *Paper* Light).  
> **Target Renderer:** [`anomalyco/rune`](https://github.com/anomalyco/rune) pure-Rust GPU SDF renderer + 120Hz analytic springs (`apps/dwight-ui`).  
> **Interactive Preview:** [dwight-ui-preview.html](dwight-ui-preview.html)  
> **Combined PDF:** [dwight-ui-and-identity-spec.pdf](dwight-ui-and-identity-spec.pdf)

---

## 1. Core Aesthetic Principle: Quiet Obsidian, Scarce Accent

**Dwight** borrows `macnkeys`'s defining rule—*"Surfaces are told apart by tone; lines only separate items inside one"*—and pairs it with disciplined accent restraint so the command palette feels calm, instantaneous, and unmistakably purposeful without ever triggering "validation error" fatigue:

1. **Neutrals carry 95% of the interface:** Matte dark obsidian (`#131212` → `#1A1818` → `#221F1E`) in Dark and warm bond **Paper** (`#F5F1EB` → `#FDFBF7` → `#F9F5EE`) in Light. Zero frosted-glass blur, zero colored mode pills inside the app header, zero boxed focus borders around search inputs.
2. **Muted Mustard Gold (`#C9A462`) is the sole calm active accent:** Used sparingly for the delicate **`2px` leading selection rail**, typing caret, fuzzy-matched substring characters, pressed keycap fill, and active code-line indicator. Selection row backgrounds use a **pure warm-neutral tonal lift** (`#282523` / `#ECE5DA`)—never a colored wash.
3. **Beet (`#B5533E`) stays scarce inside the interface (< 2% of pixels):** Use it for small brand details on identity surfaces such as About and Settings. The full-color app icon uses Beet for its background. **True crimson (`#E87A72` / `#B52B22`) appears exclusively for destructive actions (`Force Quit`, `Move to Trash`, `Shut Down`) and genuine errors**, preserving unambiguous semantic meaning.
4. **One bright tactile anchor per window:** Preserves `macnkeys`'s dual-squircle 3D keycap geometry (`Keycaps.swift`), but renders all secondary hints and `⌘K` in quiet `.obsidian` 3D caps so only the **single primary action (`↵` / `→`)** wears warm `.ivory`.
5. **Typography over badge clutter:** Counts (`42`, `5`), languages (`Rust`), permissions (`rwxr-xr-x`), and categories (`Percentage · Calculator`) render as plain muted tabular text—never competing pill boxes. Icon tiles stay cohesive warm-stone monochrome until their row is selected.

### 1.1 App Identity & Placement

The approved **Beet Enamel Pin** is Dwight’s app icon. Its tilted cap, square brass spectacles, and pointed collar make up the silhouette. Use it at the app level and in identity areas such as About and Settings. In the interactive preview it identifies the design system above the layout examples. The compact, preview, and Miller command headers keep the search field as their focus.

| Surface | Asset | Appearance |
| :--- | :--- | :--- |
| App, Dock, Finder | [1024px master](assets/icons/dwight-icon-1024.png), [macOS icon](assets/icons/Dwight.icns), or [AppIcon manifest](assets/icons/AppIcon.appiconset/Contents.json) with its PNGs | Full-color Beet artwork with the transparent canvas padding preserved |
| Menu bar | [Template SVG](assets/icons/dwight-menubar-template.svg) and [18px @1x](assets/icons/dwight-menubar-template@1x.png), [36px @2x](assets/icons/dwight-menubar-template@2x.png), [54px @3x](assets/icons/dwight-menubar-template@3x.png) PNGs | One 18pt template on a transparent background. Mark the native image as a template so macOS applies its own tint. Keep the smaller raised spectacles and the space above the mouth. |
| Monochrome identity | [Black SVG](assets/icons/dwight-mark-mono.svg) or [high-contrast white SVG](assets/icons/dwight-mark-mono-white.svg) | Use the black mark on light surfaces and the white mark on dark surfaces. The white mark’s clear glasses and facial details show the surface through the artwork. |

The full-color icon stays the same in Obsidian and Paper. The preview tints the menu-bar specimen with the active theme’s foreground to illustrate the native template behavior.

---

## 2. Semantic Color Tokens (All Pairs WCAG AA `≥ 5.12:1`)

### 2.1 Surfaces & Neutrals

| Token | Role | Obsidian (Dark Default) | Paper (Light) | `macnkeys` Origin |
| :--- | :--- | :---: | :---: | :--- |
| `background` | Overlay chassis, header & footer base | `#131212` | `#F5F1EB` | `Theme.background` |
| `surface` | Primary `ListSurface`, active `miller` column | `#1A1818` | `#FDFBF7` | `Theme.surface` |
| `surface_open` | Preview pane, Calculator card, Action Panel | `#221F1E` | `#F9F5EE` | `Theme.surfaceOpen` |
| `well` | Sunken code preview well, Miller filter, segment track | `#151313` | `#EDE7DE` | `Theme.well` |
| `bar` | Recessed `miller` parent column | `#171515` | `#EAE3D9` | `Theme.bar` |
| `segment` | Active segmented control pill | `#2C2826` | `#FDFBF7` | `Theme.segment` |
| `raised` | `20–24px` monochrome glyph icon tiles | `#262321` | `#EAE3D9` | `Theme.raised` |
| `selection` | Neutral tonal lift for selected row (no red wash) | `#282523` | `#ECE5DA` | `Theme.selection` |
| `hover` | Subtle pointer hover wash | `rgba(239,232,223,0.032)` | `rgba(35,31,29,0.030)` | `Theme.hover` |
| `hairline` | Inset `1px` dividers inside `ListSurface` | `rgba(239,232,223,0.065)` | `rgba(35,31,29,0.075)` | `Theme.hairline` |
| `window_rim` | Whisper-thin overlay SDF edge stroke | `rgba(239,232,223,0.085)` | `rgba(35,31,29,0.100)` | `Theme.highlight` |

### 2.2 Ink, Accents & Semantic Status

| Token | Role | Obsidian (Dark) | Paper (Light) | Contrast Floor |
| :--- | :--- | :---: | :---: | :---: |
| `text` | Primary titles, search input, Calculator result (*Paper Ink*) | `#EFE8DF` | `#231F1D` | `≥ 12.5:1` ✅ |
| `text_dim` | Subtitles, section headers, paths, unselected icons (*Stone*) | `#A39990` | `#635A54` | `≥ 5.38:1` ✅ |
| `faint` | Line numbers, chevrons, footer metadata | `#6E6660` | `#ABA198` | Decorative / non-critical |
| `gold` | **`2px` selection rail**, caret, running dot, active code line (*Mustard Gold*) | `#C9A462` | `#9A7024` | Accent mark |
| `gold_text` | Fuzzy match character highlight (`engine`) | `#D9B778` | `#7D5814` | `≥ 5.12:1` ✅ |
| `gold_line` | Active code-line wash in Preview/Miller | `rgba(201,164,98,0.085)` | `rgba(154,112,36,0.09)` | Subtle surface |
| `beet` | **Brand signature only** (small identity details) | `#B5533E` | `#9C3B28` | Scarce brand mark |
| `danger` | **Destructive & Error only** (`Force Quit`, `Move to Trash`) | `#E87A72` | `#B52B22` | `≥ 5.80:1` ✅ |
| `danger_tint` | Hover fill for destructive action rows | `rgba(232,122,114,0.12)` | `rgba(181,43,34,0.09)` | Subtle surface |

### 2.3 Sculpted 3D Keycap Tokens (`Keycaps.swift` Bevel Math)

| Look | Face (top → bottom) | Side Bevel (top → bottom) | Legend | Usage |
| :--- | :--- | :--- | :---: | :--- |
| **`.ivory`** *(Single Primary Anchor)* | `#EFE5D8` → `#DDD0C0` *(Dark)* / `#FAF4EC` → `#EDE1D2` *(Light)* | `#BEB09E` → `#8E7F6F` / `#D6C7B5` → `#B3A18D` | `#1F1B19` / `#231F1D` (`≥ 11.2:1`) | Primary action (`↵` / `→`) — max 1 per footer |
| **`.obsidian`** *(Quiet Hints)* | `#2C2927` → `#221F1E` / `#EAE2D7` → `#E0D6C9` | `#181615` → `#0E0C0C` / `#CBC0B2` → `#B0A393` | `#C2B9B0` / `#554D47` (`≥ 6.4:1`) | Secondary shortcuts (`⌘K`, `⇧↵`, `⌘L`, `⌘.`, `←`) |
| **`.pressed`** *(Mustard Gold Trigger)* | `#D4AE6A` → `#B58E4A` / `#D9B166` → `#C79C50` | `#8F6E35` → `#694F23` / `#9E7835` → `#785923` | `#1A140C` / `#1E160B` (`≥ 6.0:1`) | Physically depressed key (`travel = front - rim`) |

### 2.4 Muted Code Syntax Tokens (Inside Sunken `well`)

| Scope | Obsidian (Dark) | Paper (Light) |
| :--- | :---: | :---: |
| Keywords (`pub`, `enum`, `fn`) — *Warm Copper* | `#CE836D` | `#994432` |
| Types (`LayoutMode`, `Spring`) — *Pale Mustard* | `#D5B57B` | `#7F5B18` |
| Functions (`spring`, `ascend`) — *Slate Blue* | `#90A9BF` | `#355B80` |
| Strings — *Soft Sage* | `#8BB395` | `#2F6E47` |
| Attributes (`#[derive]`) — *Dusty Violet* | `#B29AC4` | `#6C4A8A` |
| Comments — *Ash* | `#7C736C` | `#7C726B` |

---

## 3. Geometry, Multi-Layout Framing & `anomalyco/rune` Notes

* **Borderless Search Header (`46px`):** Search text sits directly on the `background` chassis with no focus box outline; the muted Mustard Gold caret (`1.5×15px`) is the only active focus indicator.
* **Tonal Multi-Pane Separation:**
  * **`compact` (`680 × ≤440px`):** Plain `surface_open` Calculator row (no side bar or pill) above a single `surface` `ListSurface` with `40px` rows and `49px`-inset `1px` hairlines.
  * **`list` (`760 × 520px`):** Structured `48px` 2-line rows with fixed-width tabular time/metric columns and a quiet segmented filter control.
  * **`preview` (`1040 × 620px`, `40 / 60`):** `8px` chassis gutter separating `surface` results from `surface_open` + sunken `well` code preview.
  * **`miller` (`1120 × 640px`, `20 / 35 / 45`):** `6px` chassis gutters stepping across `bar` (parent, ancestor uses quiet `surface_open` lift with no bar) → `surface` (active column) → `surface_open` + `well` (preview).
  * **`grid` (`720 × 480px`):** `surface` tile matrix where selected tile gets `selection` lift + subtle `1px` `gold` ring.
* **Rune SDF & 120Hz Springs (`apps/dwight-ui`):**
  * Continuous squircle SDFs (`16px` overlay, `12px` panes, `8px` wells, `6px` icon tiles, `0.28h`/`0.22h` keycaps).
  * Analytic springs: `quick` (`ω₀=36, ζ=1.0` hovers), `press` (`ω₀=28.6, ζ=0.60` keycap depression), `standard` (`ω₀=24.0, ζ=0.96` top-anchored `compact ↔ preview ↔ miller` window morphs at `y = 0.18 * display_height`).
  * Port `macnkeys`'s `ThemeContrastTests.swift` as a Rust unit test (`cargo test -p dwight-ui wcag_aa_contrast`) asserting `>= 4.5:1` across every pair in both `Obsidian` and `Paper`.
