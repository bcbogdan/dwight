# Dwight UI implementation tasks

[Dwight docs](../README.md) · [UI design](../../design/dwight-ui-design.md) · [Palette behavior](../PALETTE.md) · [Roadmap](../ROADMAP.md) · Planned

The [current objective](../ROADMAP.md#current-objective) covers the palette and the views needed for App Launcher and File Search. [Core and plugin tasks](engine-tasks.md) supply the real services. The [deferred UI work](#deferred-ui-work) records other ideas and their original IDs for reference.

**To pick up a task:** check its **Needs** and **Gate**, read its sources, then follow the [shared rules](#rules-for-every-pr). Attach evidence using the [PR template](#pr-body-template).

[Boundary](#what-the-ui-owns) · [Gates](#decisions-and-gates) · [Parallel work](#parallel-work) · [Rules](#rules-for-every-pr) · [Foundation](#foundation) · [Launcher](#compact-launcher) · [Actions](#actions-vim-and-settings) · [Lists](#views-and-lists) · [Files](#files-and-previews) · [Host](#desktop-integration) · [Traceability](#requirement-map) · [Preview differences](#what-not-to-copy-from-the-preview)

## What the UI owns

The [architecture](../ARCHITECTURE.md#opening-the-palette), [local session](../PROTOCOL.md#local-palette-session) and linked feature specs govern these tasks.

| In `dwight-ui` | Supplied through the port |
|---|---|
| Rune rendering, draft text, IME, caret, focus, highlight, scroll, Vim mode, layout geometry, motion | Routed results, ranking, calculations, match ranges, permissions, opaque action handles, previews |
| Turning a key into an intent for the exact item on screen | Deciding whether that intent may run, then running it |
| Local desktop adapters, added only by host and Linux tasks | Catalogs, file access, plugin calls, OS policy |

**The port** is a thin `SessionPort` trait in `dwight-ui` ([UI-002](#ui-002)) over the shared Rune-free `dwight-sdk` display/snapshot types (`ViewRequest`, `Snapshot`, `SelectionHandle`, settlements). `dwight-ui` consumes those immutable `dwight-sdk` types directly rather than maintaining a duplicate parallel UI display struct layer or per-keystroke cloning translation bridge. Two adapters in `dwight-ui` implement `SessionPort`: a fixture host ([UI-002](#ui-002)) and, later, a zero-translation pass-through to `dwight-core::Session` ([UI-151](#ui-151)). Only that pass-through adapter imports `dwight-core`. `dwight-sdk` and the core never import Rune or the app. Only `dwight-ui` links Rune.

```mermaid
flowchart LR
    K[Keys, pointer, IME] --> UI[dwight-ui views]
    UI -->|ViewRequest / SelectionHandle| P{{SessionPort over dwight-sdk}}
    P -->|Arc Snapshot / settlement| UI
    P --- F[Fixture host: now]
    P --- C[dwight-core::Session pass-through: host tasks]
```

Fixtures return canned `dwight-sdk` snapshots for exact input. `term` returns a stored Terminal row; nothing is matched, ranked or evaluated. Keep the fixture build independent of `dwight-core` and plugin crates (depending only on `dwight-sdk`). Views read shared immutable `dwight-sdk` display/snapshot data directly and never need to know about transports, private bindings or patch formats.

## Decisions and gates

G1 applies to the whole backlog. After approval, use the defaults below for fixture work. A blocked task also blocks its dependents. Record the applicable decision or default in each PR.

| Gate | Question | Default | Blocks |
|---|---|---|---|
| G1 | Is implementation approved to start under the [roadmap](../ROADMAP.md#current-objective)? | Planning only | [CORE-001](engine-tasks.md#core-001) |
| G2 | Which [snapshot fields](../CORE-DATA-MODEL.md#sessions-and-snapshots) supply match ranges, type label, action slot, shortcut, destructive and confirmation flags? | Agree on the contract in CORE-002 and CORE-004. Keep `Message` inert. Bind explicit recovery choices separately. | [UI-002](#ui-002) |
| G3 | Where does macOS text scale come from? The pinned Rune documents sources for Windows, iOS and Linux; none was found for macOS. | Use Rune's value, with a fixture override for 100–200% | [UI-153](#ui-153) |
| G4 | Settings, About, source setup, Plugin Manager, approvals and provider setup are [referenced](../PALETTE.md#vim-navigation) but have no screen design. | [UI-200](#ui-200) covers desktop settings and roots; review other designs with their consumers | [UI-206](#ui-206), [UI-207](#ui-207), [UI-307](#ui-307), [UI-419](#ui-419), [UI-507](#ui-507), [UI-508](#ui-508), [UI-609](#ui-609), [UI-611](#ui-611), [UI-614](#ui-614), [UI-615](#ui-615) |
| G5 | Do [rapid typing measurements](../PERFORMANCE.md#benchmark-protocol) justify changing [early Enter](../PALETTE.md#fast-typing-and-activation)? | Require a fresh press. Skip UI-203 unless evidence and explicit approval support changing this. | [UI-203](#ui-203) only |
| G6 | What does a click do? Specs define hover only. The preview selects on click and runs on double-click. | Click highlights and focuses results. It never runs an item. | Pointer activation in [UI-111](#ui-111) |
| G7 | Approve any [preview-only shortcuts](#what-not-to-copy-from-the-preview)? | Ship none | Those shortcuts only |
| G8 | What fills an empty Root Search, and which choices follow a miss? | No rows when empty. After a miss, show only fallbacks supplied by the host. | Extra prompts only |
| G9 | The design asks for `11 / 16` labels and monospace icon initials. The preview draws `12 / 16` headings and line icons. | Follow the design document | None |
| G10 | How should very long answers fit? The preview adds digit grouping, which conflicts with the [number format](../plugins/CALCULATOR.md#arithmetic). | Wrap the exact text. Never group or shorten it. | None |
| G11 | How should height track changing results? | Apply the latest SDF panel height immediately inside a fixed max-bounds transparent overlay surface (no per-keystroke native window/swapchain resize). Measure against animated resizing. | None |
| G12 | Which syntax highlighter, PDF renderer and image limits? | Plain text and metadata | [UI-403](#ui-403), [UI-406](#ui-406) |
| G13 | Sliders, forms, widget, chat, calendar and emoji controls have [open contracts](../PLUGINS.md#view-model). | Build with fixture shapes | The matching host task |
| G14 | Which GIF provider, if any, passes the [admission gate](../plugins/GIF-PICKER.md#search-online-deliberately)? | Local GIFs only | [UI-609](#ui-609) |

## Parallel work

The **Needs** line on each task lists the required PRs. Numbers are identifiers only. **Fixture** tasks use a scripted host. **Host** tasks exercise the desktop, the embedded core or both. A screen reader, IME or signing identity may still require a real machine.

- After [CORE-001](engine-tasks.md#core-001), start [UI-001](#ui-001) independently of the SDK. Build input and rows separately after [UI-007](#ui-007).
- Run the signed upstream launcher in [UI-010](#ui-010) as soon as the Rune revision is pinned. Resolve desktop feasibility before integration. The `dwight-core::Session` pass-through in [UI-151](#ui-151) can proceed independently with fake adapters.
- Connect [app launch](#ui-155) and [filename search](#ui-453) independently. Use the [signed bundle](#ui-154) for file integration. Add [Reveal](#ui-252), [live settings](#ui-251), [file browsing](#ui-456) and [reviewed mutations](#ui-452) as their own prerequisites land.
- Review preview formats independently after [UI-402](#ui-402). Keep plain text and metadata available while optional renderers await qualification.

Run [macOS launch checks](../ROADMAP.md#macos-launch-matrix) for the capabilities a PR adds. Keep [Linux desktop checks](#linux-desktops) separate from portable CI.

## Rules for every PR

**Size and branch.** One task, one PR. For example, use `ui-101-search-field` for UI-101. Target `main` or the immediately preceding unmerged PR. When prerequisites live on different branches, wait for the other branches to land before stacking. Link each prerequisite and show only the task's diff. Retarget and repeat the checks after the base merges. Split work that exceeds one sitting of review and give each part an unused ID.

**Code.** Keep Rune types out of the port. Send intents, never policy decisions. Add a port field with its first user. Pass time through an injected clock. Follow the [Rune pin](../ROADMAP.md#workspace); record the cost of any fork or workaround.

### Fixtures

[UI-003](#ui-003) proposes these commands. Verify the flags against the pinned Rune tooling when building the harness. Use `port/term` first; add `files/names` in [UI-410](#ui-410).

```sh
cargo run -p dwight-ui -- --list-scenes
cargo run -p dwight-ui -- --scene port/term --snap out.png --settle
cargo run -p dwight-ui -- --scene port/term --tree out.json --settle
cargo run -p dwight-ui -- --scene port/term --script scripts/term.json --video out.mp4
```

Scenes are named `group/state`. Use one demo set: Terminal, TextEdit and two copies of “Demo Editor”; the `dwight-ui/src/layout` sample tree; events, devices, snippets, messages and clips with invented names. Fix the clock at Tuesday, 29 December 2026, 10:22, and pin locale, fonts and scale. For real desktop checks use a disposable profile with synthetic data. Keep personal files, paths, notifications, clipboard contents and credentials out of evidence.

### Evidence

- **Every PR:** attach the listed screenshots and recording, labelled with task, commit, OS, scale and fixture or real host. Before the harness exists, use manual captures of the development window. Before theme and scale support, capture the available appearance and name the missing variants.
- **Standard set once supported:** the task's main scene in Obsidian, Paper, High-Contrast Dark and High-Contrast Light at 100%, then Obsidian at 200%. “Screens” lists what to add.
- **Clips** are short headless videos of the script, with keys shown where possible. Use a real screen recording for focus, IME, VoiceOver, Orca or window placement; a headless clip cannot prove those.
- **Say what was not run.** Leave a field as “not measured” rather than estimating it.

### Checks

- **Every code PR (`STD`):** `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`. From UI-002 check imports and the dependency graph in CI; build fixtures with the core pass-through adapter disabled. From UI-003 compare images and trees for affected scenes.
- **Manual accessibility (`A11Y`):** finish the task by keyboard alone. Repeat at 200% text, in High Contrast and with reduced motion. On macOS, listen with VoiceOver; on Linux, Orca.
- **Explain each result:** give the environment, action, expected result, actual result and any difference. “Tests pass” is not an explanation. A reviewer should be able to repeat it and notice a failure.

### Performance

Except `REST`, these are [existing proposed targets](../PERFORMANCE.md#latency-and-resource-targets). Tasks cite the code instead of repeating numbers.

| Code | P95 target | Timed from → to |
|---|---|---|
| `OPEN` | < 35 ms at 60 Hz; < 25 ms at 120 Hz | Shortcut → first visible, input-ready frame |
| `DISMISS` | Same | `Enter` → first frame without the overlay |
| `SUBMIT` | < 12 ms | Committed edit → GPU submission of the first current result |
| `PRESENT` | < 35 ms at 60 Hz; < 25 ms at 120 Hz | Committed edit → that frame presented |
| `FILENAME` | < 50 ms | Committed edit in a warm dedicated picker → first presented verified filename matching that request |
| `FRAME` | Display refresh: 16.7 ms or 8.3 ms intervals | Scroll and resize; report missed frames |
| `PREVIEW` | < 75 ms | Stable selection → first readable frame, including 25 ms dwell |
| `STEP` | < 33.3 ms at 60 Hz; < 16.7 ms at 120 Hz | Arrow key → highlight and inspection strip ([Emoji](../plugins/EMOJI-PICKER.md#performance), [GIF](../plugins/GIF-PICKER.md#performance)) |
| `IDLE` | Zero frames in 60 s | Hidden palette, desktop undisturbed |
| `REST` | Zero new frames once settled | Visible palette with no input, blink or update; a review check, not a product target |

With fixtures, report the **UI share** and compare it with the base branch. It cannot pass an end-to-end target. Only host and platform tasks can claim one, using the [benchmark protocol](../PERFORMANCE.md#benchmark-protocol): release build, named machine, at least 1,000 iterations after warm-up, with sample count, median, P95 and failures.

### PR body template

````markdown
## Summary
**Task:** <task ID> · **Base:** `branch` (PR #___) · **Next in stack:** <task ID>
Why this matters to the user, in one or two sentences.

```mermaid
%% Replace with the state, flow or tree this PR changes
flowchart LR
    Press[Enter on current app] --> Intent[Send selection ID]
    Intent --> Reply[Launch submitted]
    Reply --> Close[Dismiss matching view]
```

## Evidence
| Scene | Before | After |
|---|---|---|
| `group/state` | image or “new” | image |

**Recording:** link. What to watch for, and when.

## Tests
| Environment | What I did | Expected | Actual |
|---|---|---|---|
| OS, display, scale, build | Exact command or steps | | |

**Accessibility:** keyboard, screen reader, 200% text, High Contrast, reduced motion. State which were run.
**Performance:** machine, build, workload, sample count, median, P95, missed frames, base comparison. Otherwise “not measured” and why.

## Limits
Fixture-only behavior, open gates, untested platforms and follow-up task IDs.

## Risk and rollback
What could regress, how to detect it and how to revert this step safely.
````

## Foundation

<a name="ui-001"></a>

### UI-001: Create the UI crate and extend CI
Fixture · Needs: [CORE-001](engine-tasks.md#core-001) · Gate G1 · Sources: [workspace](../ARCHITECTURE.md#cargo-workspace), [pins](../ROADMAP.md#workspace)

- **Scope:** Add `apps/dwight-ui` to the shared workspace. Pin Rune, open one plain window and extend macOS and Linux CI to check the UI build.
- **Not here:** Shared workspace setup, other crates, signing, tokens or palette layout.
- **Outcome:** A developer can clone, build and see a window.
- **Done when:** A clean checkout builds with `--locked` on both CI systems and the lockfile records the pinned Rune revision.
- **Review:** Build from a fresh clone. Run `cargo run --locked -p dwight-ui`, close the window and relaunch.
- **Screens:** Blank window on macOS and on Linux, with the session type named.
- **Clip:** Fresh build through window open and quit.
- **Perf:** Record cold build time and binary size as baselines only.
- **Test:** *Functional:* open and quit; expect exit status zero. *Automated:* CI on both systems; expect a deliberate Clippy warning to fail on a scratch branch. *Manual:* quit from the keyboard; expect no leftover process.

<a name="ui-002"></a>

### UI-002: Define the port and fixture host
Fixture · Needs: [UI-001](#ui-001), [CORE-004](engine-tasks.md#core-004) · Gate G2 · Sources: [data boundary](../CORE-DATA-MODEL.md#data-boundaries), [snapshots](../CORE-DATA-MODEL.md#sessions-and-snapshots), [view model](../PLUGINS.md#view-model)

- **Scope:** Define a thin `SessionPort` trait in `dwight-ui` consuming the shared Rune-free `dwight-sdk` display/snapshot types directly—eliminating any duplicate parallel UI display struct layer or translation bridge—and mirroring the [session calls](../CORE-DATA-MODEL.md#sessions-and-snapshots): `query(ViewRequest)`, `hold(sequence)`, `load_more(cursor)`, `preview(selection)`, `recover(control)`, `pop(destination)` and `activate(SelectionHandle)`. On wake read the latest shared `Snapshot` (`stamp`, `sequence`, `phase`, `content`, `recovery`). Drain settlements separately. Implement `SessionPort` with a fixture host giving `port/term` a controlled clock, delays, reordering, failures and an intent log.
- **Not here:** Duplicate UI display structs, matching, arithmetic, permission checks, or unused types.
- **Outcome:** UI work proceeds directly against the shared `dwight-sdk` contract with no `dwight-core` dependency, and failures can be replayed exactly.
- **Done when:** CI rejects any Rune import in `SessionPort` or `dwight-sdk` and any `dwight-core` or plugin import in views. Check for transitive Rune dependencies in `dwight-sdk`, core and plugin crates as they land. A stalled source cannot delay opening. An unknown query returns the fixture's declared miss.
- **Review:** Run `port/term` with replies in order, reversed and dropped. Read the intent log.
- **Screens:** Debug window showing the current fixture and intent log for `term`.
- **Clip:** Type `term` while the source stalls for 250 ms; show one intent per committed edit and no draft replay.
- **Perf:** Count allocations (expect zero display-struct cloning across `SessionPort`) and wakes per update as a baseline.
- **Test:** *Functional:* vary reply delays; expect identical input intents. *Automated:* unit tests for ordering and duplicate settlement, plus the import check; expect no display access. *Manual:* read the types against the specs and list each G2 field.

<a name="ui-003"></a>

### UI-003: Build the headless review harness
Fixture · Needs: [UI-002](#ui-002) · Sources: [headless verification](../PALETTE.md#native-desktop-client), [acceptance tests](../PERFORMANCE.md#acceptance-tests)

- **Scope:** Register named scenes. Wire Rune's snapshot, tree, script, trace and video options. Compare PNGs and trees in `cargo test`. Save differences as CI artifacts and document how to update references.
- **Not here:** Image comparison across operating systems, or desktop behavior.
- **Outcome:** A reviewer can reproduce every screenshot and clip with one command.
- **Done when:** Two runs give identical images and trees. A one-pixel change fails with expected, actual and difference images.
- **Review:** Run the four commands in [Fixtures](#fixtures). Change a color locally and inspect the failure.
- **Screens:** Passing scene; expected, actual and difference for the deliberate failure.
- **Clip:** One script replayed twice side by side.
- **Perf:** Record suite duration and image size so later PRs can see growth.
- **Test:** *Functional:* each command writes its file. *Automated:* determinism test in CI; expect equal hashes on one platform. *Manual:* follow the update guide from scratch; expect no hidden step.

<a name="ui-004"></a>

### UI-004: Add color tokens and contrast tests
Fixture · Needs: [UI-001](#ui-001) · Sources: [tokens](../../design/dwight-ui-design.md#2-semantic-color-tokens), [pairs](../../design/dwight-ui-design.md#25-contrast-pairs), [High Contrast](../../design/dwight-ui-design.md#26-high-contrast-overrides)

- **Scope:** Add every semantic color for Obsidian, Paper and both High-Contrast themes, including keycap gradients, syntax colors and stroke widths. Port the contrast test named in the design. Include a swatch sheet in the development window.
- **Not here:** Theme switching or components. Never sample colors from the app icon.
- **Outcome:** Every later component uses named, tested colors.
- **Done when:** `cargo test -p dwight-ui wcag_aa_contrast` checks each listed pair against its unrounded threshold, compositing translucent layers first.
- **Review:** Compare a development window of swatches with the design tables. Register it as `tokens/swatches` when the harness and tokens meet in UI-005.
- **Screens:** Swatch sheet in all four themes.
- **Clip:** Cycle the four swatch sheets; names and order stay fixed.
- **Perf:** No runtime cost expected; `REST`.
- **Test:** *Functional:* each token resolves in each theme. *Automated:* the contrast test; expect it to fail if one value is darkened. *Manual:* view in grayscale; expect no state to rely on hue alone.

<a name="ui-005"></a>

### UI-005: Bundle fonts and scale text
Fixture · Needs: [UI-003](#ui-003), [UI-004](#ui-004) · Gate G3, G9 · Sources: [typography](../../design/dwight-ui-design.md#3-typography-and-text-scale)

- **Scope:** Bundle pinned Inter and JetBrains Mono with their licenses. Add the seven text styles, tabular figures, end and middle truncation, and a 100–200% scale that multiplies text and icon tiles.
- **Not here:** Responsive columns or bundled Apple fonts.
- **Outcome:** Text stays readable and consistent, including in scripts Inter does not cover.
- **Done when:** No informational text falls below 11 px at 100%. CJK, Arabic, Hebrew, combining marks and emoji render. Paths keep the filename visible and expose the full value.
- **Review:** Open `type/styles` and `type/scripts` at 100, 125, 150 and 200%.
- **Screens:** Both scenes at each scale; a truncated path beside its accessible name.
- **Clip:** Step from 100 to 200% and back; layout returns to its first state.
- **Perf:** Record font size on disk, startup cost and first shaping time for the script sample.
- **Test:** *Functional:* compare each style with the design table. *Automated:* metric and truncation tests; expect grapheme clusters to stay whole. *Manual:* `A11Y`; expect full paths to be read.

<a name="ui-006"></a>

### UI-006: Draw keycaps and platform symbols
Fixture · Needs: [UI-005](#ui-005) · Sources: [keycaps](../../design/dwight-ui-design.md#23-sculpted-3d-keycap-tokens-keycapsswift-bevel-math), [platform labels](../../design/dwight-ui-design.md#7-platform-behavior)

- **Scope:** Add ivory, obsidian and pressed keycaps with the specified bevels and clamped press spring. Draw macOS symbols as paths. Use words on Linux.
- **Not here:** Choosing which hint appears.
- **Outcome:** Shortcut hints look the same on every OS release and match the user's keyboard.
- **Done when:** Travel stays between zero and the bevel height. Reduced motion changes color without movement. Each key has a spoken name.
- **Review:** Open `keycaps/all`, press and release, then switch platform labels.
- **Screens:** Three looks on macOS and Linux at 100 and 200%.
- **Clip:** Normal press and reduced-motion press, slowed enough to see overshoot clamped.
- **Perf:** Trace one press; expect frames to stop after it settles.
- **Test:** *Functional:* compare geometry at 2× with the design. *Automated:* spring bounds and label mapping; expect `Mod` as `⌘` or `Ctrl`. *Manual:* `A11Y`; expect “Return”, not a symbol name.

<a name="ui-007"></a>

### UI-007: Build the window frame
Fixture · Needs: [UI-005](#ui-005) · Sources: [geometry](../../design/dwight-ui-design.md#51-layout-sizes), [layouts](../PALETTE.md#layouts)

- **Scope:** Draw the header, body and footer with the specified minimum heights, continuous corners, rim, top highlight and shadow. Include the square opaque form.
- **Not here:** Search editing, window placement or OS decorations.
- **Outcome:** Every layout shares one calm frame with search at the top.
- **Done when:** Header and footer grow with text. Panes clip correctly. High Contrast adds visible borders. No blur or box surrounds search.
- **Review:** Open `frame/overlay` and `frame/square` at 100 and 200%.
- **Screens:** Both frame types over light and dark backgrounds.
- **Clip:** Replace short content with tall content; header position does not change.
- **Perf:** Record GPU cost of the shadow; `REST`.
- **Test:** *Functional:* compare sizes with the design table. *Automated:* layout rectangles; expect header at least 46 px and footer at least 36 px. *Manual:* inspect corners at 1× and 2×; expect no halo.

<a name="ui-008"></a>

### UI-008: Resolve theme, contrast and motion preferences
Fixture · Needs: [UI-006](#ui-006), [UI-007](#ui-007) · Gate G3 · Sources: [theme](../../design/dwight-ui-design.md#7-platform-behavior), [High Contrast](../../design/dwight-ui-design.md#26-high-contrast-overrides), [settings](../CONFIGURATION.md#example-configuration)

- **Scope:** Combine supplied settings with OS color scheme, increased contrast, forced colors, text scale and reduced motion. Update an open palette when they change.
- **Not here:** Reading `config.toml` or editing settings.
- **Outcome:** Dwight follows the user's display preferences without reopening.
- **Done when:** `system` falls back to Obsidian when the OS reports nothing. Explicit settings win. Forced colors replace Dwight's palette.
- **Review:** Use `prefs/matrix` to change one value at a time.
- **Screens:** Light, dark, both High-Contrast themes and a forced-colors sample.
- **Clip:** Change OS appearance, contrast and motion while text stays in the field.
- **Perf:** One preference change should cause one settled redraw, not continuous frames.
- **Test:** *Functional:* walk the matrix. *Automated:* table test of every setting and OS combination; expect one resolved result each. *Manual:* change each real macOS and Linux preference; expect draft, caret and focus to survive.

<a name="ui-009"></a>

### UI-009: Add latency and idle measurements
Fixture · Needs: [UI-003](#ui-003) · Sources: [protocol](../PERFORMANCE.md#benchmark-protocol), [targets](../PERFORMANCE.md#latency-and-resource-targets)

- **Scope:** Mark input commit, intent, update, GPU submission and presentation with one monotonic clock. Count missed frames and hidden frames. Write machine-readable samples with machine and build details.
- **Not here:** Product telemetry, dashboards or pass claims. Never record query or result text.
- **Outcome:** Performance statements can be repeated and challenged.
- **Done when:** Missing presentation data is reported as “unmeasured”. Failures appear in the report. Disabling tracing removes its cost from normal builds.
- **Review:** Run `perf/typing` and `perf/idle`, then inspect the sample file.
- **Screens:** One report with sample count, median, P95, failures and “unmeasured”.
- **Clip:** Type, settle and wait; the frame counter stops.
- **Perf:** Measure tracing overhead on and off. Supports every target above.
- **Test:** *Functional:* inject a known delay; expect it in the correct span. *Automated:* nearest-rank P95 on a known sample; expect the exact value. *Manual:* search the report for fixture text; expect none.

<a name="ui-010"></a>

### UI-010: Verify the signed Rune launcher on macOS
Host · Needs: [UI-001](#ui-001) · External: signing identity, Mac and pinned launcher example · Sources: [launch matrix](../ROADMAP.md#macos-launch-matrix), [measurement protocol](../PERFORMANCE.md#benchmark-protocol)

- **Scope:** Sign and run the pinned upstream example with minimal key and focus logging. Test shortcut delivery, text input, dismissal and focus before building the full window integration.
- **Not here:** Production views, real plugin calls, catalog scheduling or file reads.
- **Outcome:** Reviewers can see whether Rune delivers the shortcut, accepts immediate input and restores focus.
- **Done when:** Record each shortcut and focus result in the launch matrix. Document failures, untested displays and any workaround.
- **Review:** Open over an editor, type `term` immediately, dismiss, resume typing and reopen. Check whether `Cmd+.` reaches Actions or triggers `cancelOperation:` during text input.
- **Screens:** First focused frame, typed text, shortcut conflict and restored editor.
- **Clip:** Both openings, showing shortcut delivery and focus return.
- **Perf:** Capture preliminary opening and idle traces. Repeat with [UI-009](#ui-009) instrumentation in [UI-153](#ui-153).
- **Test:** *Functional:* verify delivery after resolving conflicts. *Automated:* check the event log for duplicate or missing input. *Manual:* repeat with IME, VoiceOver and Spaces.

## Compact launcher

<a name="ui-101"></a>

### UI-101: Edit search text and support IME
Fixture · Needs: [UI-007](#ui-007) · Sources: [shortcuts](../PALETTE.md#keyboard-shortcuts), [focus table](../../design/dwight-ui-design.md#41-highlight-and-focus)

- **Scope:** Add the unboxed search field, placeholder, gold caret and focus underline. Support grapheme editing, selection, clipboard shortcuts and inline IME composition. Send only committed text.
- **Not here:** Result navigation or query timing.
- **Outcome:** Typing works normally from the first frame, in any language.
- **Done when:** `←` / `→` move the caret. Delete-to-line-start and copy still work. During composition, arrows, `Enter` and `Escape` stay with the IME.
- **Review:** In `search/edit`, type and edit `hjkl`, a family emoji and Japanese text. Read the intent log.
- **Screens:** Empty, caret mid-word, selected text and active composition.
- **Clip:** Compose, move within the candidate list, cancel, then commit. Record on a real desktop.
- **Perf:** UI share of `SUBMIT` for one committed edit.
- **Test:** *Functional:* edit mid-word; expect one full-text query per commit. *Automated:* scripted grapheme and composition events; expect no query from unfinished text. *Manual:* `A11Y` with a real IME; expect field name, value and caret to be announced.

<a name="ui-102"></a>

### UI-102: Show compact result rows
Fixture · Needs: [UI-007](#ui-007) · Gate G2, G9 · Sources: [compact](../PALETTE.md#compact), [sizes](../../design/dwight-ui-design.md#51-layout-sizes), [badges](../../design/dwight-ui-design.md#44-badges-and-filters)

- **Scope:** Draw section headings and virtualized 40 px rows (shaping and rendering only visible rows plus a small overscan by default, paired with the host's Root Search catalog display cap, e.g., top 50 rows) with icon tile, title, type label, running dot and aligned dividers. Show a location subtitle value when two apps share a name.
- **Not here:** Selection, icons fetched from disk or ranking.
- **Outcome:** Matching apps are quick to scan, and duplicates can be told apart.
- **Done when:** Host order is preserved. Mandatory list virtualization shapes and draws only visible rows plus a small overscan regardless of total row count. Long titles end with an ellipsis and keep their full accessible name. “Running” is available without color.
- **Review:** Open `root/te`, `root/duplicates` and `root/long-names`.
- **Screens:** Each scene; rows with and without headings.
- **Clip:** A running dot changes while row order and text stay fixed.
- **Perf:** Render time and shaped-row count for 10, 50 and 500 supplied rows; confirm constant `O(viewport)` shaping/draw cost via mandatory virtualization.
- **Test:** *Functional:* compare labels with fixture data. *Automated:* tree test; expect unique row IDs and unchanged order. *Manual:* `A11Y`; expect duplicate locations to be read.

<a name="ui-103"></a>

### UI-103: Navigate results without losing the caret
Fixture · Needs: [UI-101](#ui-101), [UI-102](#ui-102) · Sources: [dispatch order](../PALETTE.md#keyboard-shortcuts), [highlight and focus](../../design/dwight-ui-design.md#41-highlight-and-focus)

- **Scope:** Add separate highlight and focus state. Support `↑` / `↓`, `Ctrl+K` / `Ctrl+J` and `Tab` / `Shift+Tab`. Draw the rail, fill, inset ring and empty-results ring. Printable text from results returns to search.
- **Not here:** `Enter`, Vim keys, `Home` / `End` result jumps or wrapping.
- **Outcome:** A user can choose a result while the caret stays inside their query.
- **Done when:** Control keys work from search and results on every platform and keep query, caret and focus. Navigation sends no query. The highlight stops at each end and moves without animation.
- **Review:** In `root/term`, put the caret after `te`. Press `Ctrl+J`, `Ctrl+K`, `Tab`, arrows, then type a letter.
- **Screens:** Search focused, results focused and empty results focused.
- **Clip:** The review steps with keys visible and the query unchanged until the last one.
- **Perf:** Key to highlight frame, UI share, compared with the display interval.
- **Test:** *Functional:* repeat with macOS and Linux keys. *Automated:* full dispatch table; expect zero query intents from navigation. *Manual:* `A11Y`; expect selection and focus to be announced separately.

<a name="ui-104"></a>

### UI-104: Derive footer hints from context
Fixture · Needs: [UI-006](#ui-006), [UI-103](#ui-103) · Sources: [ivory rule](../../design/dwight-ui-design.md#43-footer-hints-and-the-ivory-rule), [keyboard shortcuts](../PALETTE.md#keyboard-shortcuts)

- **Scope:** Add the left hint area and right status area. Show one ivory `↵` with the current primary action, such as Open.
- **Not here:** Actions, Reveal, Paste or layout hints.
- **Outcome:** The footer never promises something `Enter` cannot do.
- **Done when:** Loading, empty, guidance and error states have no ivory key. An unavailable primary action is not replaced by another. Hints are not Tab stops.
- **Review:** Move through `root/term`, `root/guidance` and `root/miss`.
- **Screens:** Open and no-action footers.
- **Clip:** App result to guidance and back; the hint disappears and returns.
- **Perf:** `REST`; no extra frame beyond the state change.
- **Test:** *Functional:* compare each hint with the supplied action. *Automated:* context table; expect at most one ivory key. *Manual:* `A11Y`; expect status changes once and no focus stop on hints.

<a name="ui-105"></a>

### UI-105: Mark matched characters
Fixture · Needs: [UI-102](#ui-102) · Gate G2 · Sources: [gold text](../../design/dwight-ui-design.md#22-ink-accents--semantic-status), [rendering boundary](../PALETTE.md#native-desktop-client)

- **Scope:** Style host-supplied match ranges with `gold_text` and extra weight inside the virtualized row viewport (visible rows plus small overscan only).
- **Not here:** Finding matches in the UI. Show plain text when no range is supplied.
- **Outcome:** Users can see why a result appeared.
- **Done when:** Ranges respect grapheme boundaries, truncated text and right-to-left titles. Invalid ranges are ignored and logged without content.
- **Review:** Open `root/matches` with prefix, separated, emoji and Hebrew ranges, then `root/no-ranges`.
- **Screens:** Each range type, selected and unselected.
- **Clip:** Replies for `t`, `te`, `ter` update ranges without moving text.
- **Perf:** Shaping cost for visible marked rows in 50-row and 500-row virtualized lists against [UI-102](#ui-102); confirm offscreen rows are not shaped.
- **Test:** *Functional:* compare styled characters with fixture ranges. *Automated:* boundary cases; expect no split grapheme or panic. *Manual:* `A11Y`; expect titles read as whole words.

<a name="ui-107"></a>

### UI-107: Handle changing and stale results
Fixture · Needs: [UI-104](#ui-104) · Sources: [fast typing](../PALETTE.md#fast-typing-and-activation), [states](../../design/dwight-ui-design.md#61-palette-states)

- **Scope:** Check stamp and increasing sequence. Disable stale rows immediately; delay dimming and “Updating…” by 50–100 ms. Show file listing progress by 50 ms. Highlight the first current row. Clear a removed selection.
- **Not here:** Activating results or deciding query routes.
- **Outcome:** Fast typing does not flicker, and an old result can never run.
- **Done when:** A reply inside the delay causes no dimming. Obsolete replies never appear. A removed row leaves no neighbor selected. Completed catalog order stays fixed. File results and initial indexing may update until `hold` freezes the displayed sequence.
- **Review:** In `lifecycle/query`, type at 40 ms intervals with 30 ms, 200 ms and reversed replies.
- **Screens:** Current, briefly old, visibly updating and removed selection.
- **Clip:** All three delay profiles with the request stamp shown in debug.
- **Perf:** Frames per edit and UI share of `SUBMIT`; no strobing at 120 Hz.
- **Test:** *Functional:* press navigation keys while stale; expect no selectable row. *Automated:* deliver five replies in every order; expect only the newest. *Manual:* `A11Y`; expect one result count after typing settles.

<a name="ui-108"></a>

### UI-108: Activate exactly the displayed item
Fixture · Needs: [UI-107](#ui-107) · Sources: [activation](../PALETTE.md#fast-typing-and-activation), [dispatch](../CORE-DATA-MODEL.md#dispatch)

- **Scope:** On fresh `Enter` keydown, send only the primary `SelectionHandle` from the last displayed frame if still selected. Ignore key repeat. Block a second action until settlement. Show typed failures and apply a matching close once.
- **Not here:** Launching, copying, permission checks, retries or pending Enter.
- **Outcome:** One press runs one visible choice. A failure leaves the user where they were.
- **Done when:** Early `Enter` does nothing and needs a fresh press. `Shift+Enter` does nothing without a secondary action. A changed item returns an error, never its neighbor. Unknown outcomes ask the user to verify.
- **Review:** Use `activate/*` for success, refusal, stale item, busy and unknown outcome.
- **Screens:** Each failure, including an app row still visible after launch is denied.
- **Clip:** Double-press `Enter` during a slow action, type a new query, then deliver the old settlement.
- **Perf:** UI share of `DISMISS`, separate from adapter time.
- **Test:** *Functional:* compare the handle to the visible action. *Automated:* publish B before its frame while A is displayed. Never activate unseen B. Repeat with a withdrawn A, key repeat and late close. *Manual:* `A11Y`; expect failure announced and focus retained.

<a name="ui-109"></a>

### UI-109: Explain empty, failed and blocked searches
Fixture · Needs: [UI-108](#ui-108) · Gate G2, G8 · Sources: [states](../../design/dwight-ui-design.md#61-palette-states), [feedback](../PALETTE.md#focus-recovery-and-accessibility)

- **Scope:** Add searching, initial catalog indexing, no matches, timeout, permission denied and retrying states. Render only recovery buttons and fallback rows supplied by the host.
- **Not here:** Automatic retries, alternate searches or opening system settings directly.
- **Outcome:** Users can tell “nothing found” from “the search failed” and recover in place.
- **Done when:** The draft stays editable. Retry runs only while Retry has focus. A failed prefix stays with its command. An error is never shown as an empty list.
- **Review:** Open every `state/*` scene. Tab to each button and activate it once.
- **Screens:** Every state, including a focused Retry and a host-supplied fallback.
- **Clip:** Timeout, focus Retry, retry, then a result. Query text never changes.
- **Perf:** `REST`, including during a long retry.
- **Test:** *Functional:* check copy against the design. *Automated:* state table; expect one Retry intent and no hidden fallback. *Manual:* `A11Y`; expect each change announced once.

<a name="ui-110"></a>

### UI-110: Open fresh and dismiss safely
Fixture · Needs: [UI-107](#ui-107) · Sources: [opening](../ARCHITECTURE.md#opening-the-palette), [Escape and focus](../PALETTE.md#focus-recovery-and-accessibility)

- **Scope:** Open a fresh local session over ready memory. Focus the field and send each committed edit once. Add the clear, pop and dismiss Escape order, external focus loss and `dismiss_on_focus_loss`.
- **Not here:** Global shortcuts, monitor choice or restoring another app.
- **Outcome:** The first keystroke is never lost, and old private content never flashes.
- **Done when:** A 250 ms source stall preserves all four letters of `term`. Reopening shows no prior text, rows or preview, even if a late reply arrives. IME and inner surfaces receive Escape first. Dwight's own dialogs and OS permission prompts do not dismiss it.
- **Review:** Run `lifecycle/open` with an immediate reply, a 250 ms source stall and dismissal before reply.
- **Screens:** First frame, editable field during a stall, first result and reopened frame.
- **Clip:** Type immediately, dismiss before the reply and reopen.
- **Perf:** UI share of `OPEN`; hidden fixture run for `IDLE`.
- **Test:** *Functional:* press Escape with text, then without; expect clear, then dismiss. *Automated:* inspect the first tree after reopening; expect no old value. *Manual:* `A11Y`; expect search announced on open.

<a name="ui-111"></a>

### UI-111: Scroll and point without accidental actions
Fixture · Needs: [UI-103](#ui-103) · Gate G6 · Sources: [pointer hover](../../design/dwight-ui-design.md#41-highlight-and-focus), [frames](../PERFORMANCE.md#latency-and-resource-targets)

- **Scope:** Add wheel and trackpad scrolling, hover wash and keyboard reveal over the virtualized row viewport (visible rows plus small overscan). Click highlights and focuses results.
- **Not here:** Running on click or double-click until G6 is settled.
- **Outcome:** Long lists scroll smoothly, and hover never looks selected.
- **Done when:** Scrolling does not change the highlight. Keyboard movement reveals the whole row. A click moves focus out of search. A new query starts at its first result.
- **Review:** Use `root/500` with wheel, click, then `Ctrl+J`.
- **Screens:** Hover beside selection; top, middle and bottom.
- **Clip:** Scroll away from the selection, then press an arrow; the selection returns to view.
- **Perf:** `FRAME` with 500 rows, including missed frames and base comparison.
- **Test:** *Functional:* double-click; expect no action before G6. *Automated:* scripted wheel and reveal; expect stable keys. *Manual:* `A11Y`; expect total and current position where the OS exposes them.

<a name="ui-112"></a>

### UI-112: Fit compact to the display
Fixture · Needs: [UI-104](#ui-104), [UI-111](#ui-111) · Sources: [sizing formula](../../design/dwight-ui-design.md#52-responsive-collapse), [responsive sizing](../PALETTE.md#responsive-sizing)

- **Scope:** Implement the shared position and size calculation using a supplied usable area. Fit content up to 440 px, collapse at 560 effective pixels and support the `360 × 320` minimum.
- **Not here:** Reading monitors, animation or multi-pane layouts.
- **Outcome:** Search stays in one place and remains usable on small or enlarged displays.
- **Done when:** A 900 px-high area gives a 162 px top offset; 700 px gives 44 px; 500 px gives 16 px. Kind labels disappear first. Title, warnings, primary action and search stay visible.
- **Review:** Run `compact/sizes` at 1440×900, 800×700 and 360×320, at 100 and 200%.
- **Screens:** Each size; a footer before and after dropping hints.
- **Clip:** Change between one, ten and zero rows; search does not move vertically.
- **Perf:** Layout time at 100 and 200%; no allocation growth over repeated changes.
- **Test:** *Functional:* compare geometry with a worked calculation. *Automated:* boundary values either side of 560; expect exact rectangles. *Manual:* `A11Y` at 200%; expect every result reachable.

<a name="ui-113"></a>

### UI-113: Resize compact results without animation
Fixture · Needs: [UI-008](#ui-008), [UI-112](#ui-112) · Gate G11 · Sources: [motion](../../design/dwight-ui-design.md#8-rendering-motion-and-verification)

- **Scope:** Render `compact` inside a fixed max-bounds transparent overlay surface and apply the latest drawn SDF panel height in the next frame without resizing the native window or GPU swapchain (resizing the native window/swapchain only on explicit layout switches or display changes). Keep the search bar anchored. Use a spring variant only for measurement.
- **Not here:** Highlight, typing or error animation, or layout switching.
- **Outcome:** The panel keeps up with typing with zero per-keystroke swapchain reallocations.
- **Done when:** The search field stays fixed. Repeated result-height updates trigger zero native window or GPU swapchain reallocations, never queue old sizes and schedule no extra animation frames.
- **Review:** In `motion/height`, switch among one, eight and zero rows every 80 ms, then wait.
- **Screens:** One, eight and zero rows.
- **Clip:** Immediate and animated resizing side by side.
- **Perf:** `FRAME` and swapchain reallocation count (expect zero per-keystroke reallocations in `compact`) at 60 and 120 Hz where available.
- **Test:** *Functional:* type during a resize; expect every character once. *Automated:* trace anchored search, zero swapchain reallocations across result-height updates and idle frames. *Manual:* compare missed frames at 120 Hz.

<a name="ui-114"></a>

### UI-114: Complete compact accessibility
Fixture · Needs: [UI-105](#ui-105), [UI-109](#ui-109), [UI-110](#ui-110), [UI-112](#ui-112) · Sources: [accessibility](../PALETTE.md#focus-recovery-and-accessibility)

- **Scope:** Audit names, roles, selection, focus, values and live messages across compact. Add one throttled result-count announcement and fix gaps.
- **Not here:** New visual features or Linux qualification.
- **Outcome:** A screen-reader user can find an app, hear guidance and recover from an error.
- **Done when:** Query, highlighted item, action, guidance and error are exposed. Repeated refreshes stay silent. Focus never moves for an announcement.
- **Review:** Inspect compact scene trees. Complete Open, dismissal and Retry using VoiceOver.
- **Screens:** Accessibility Inspector beside an app, guidance and an error.
- **Clip:** VoiceOver with audio: type `term`, move, clear, encounter a failed read and retry.
- **Perf:** Compare typing with accessibility off and active; report added UI time.
- **Test:** *Functional:* complete three flows without looking. *Automated:* tree snapshots and announcement log; expect one message per settled change. *Manual:* write down what VoiceOver said beside what was expected.

<a name="ui-115"></a>

### UI-115: Guide shortcut setup
Fixture · Needs: [UI-109](#ui-109) · Sources: [opening](../PALETTE.md#opening-the-palette), [conflict state](../../design/dwight-ui-design.md#61-palette-states)

- **Scope:** Ask the user to press the shortcut. Show waiting, received, Spotlight conflict, input-source conflict and registration failure. Offer Retry, Change shortcut and Skip, plus a key-capture field.
- **Not here:** Registering keys or changing System Settings.
- **Outcome:** A new user knows whether `⌘Space` actually reaches Dwight.
- **Done when:** Registration alone never means success. Skip explains manual opening from the menu bar. Shortcut setup leaves indexing settings unchanged. Conflicting Dwight bindings are rejected.
- **Review:** Walk `setup/*`, including a changed shortcut and Skip.
- **Screens:** Waiting, both conflicts, capture, success and skipped.
- **Clip:** Conflict, Retry, delivered shortcut, success.
- **Perf:** `REST` while waiting for a key.
- **Test:** *Functional:* fixture reports each result; expect matching advice. *Automated:* key-capture tests; expect modifiers normalized per platform. *Manual:* `A11Y`; expect instructions and captured keys to be read.

<a name="ui-116"></a>

### UI-116: Add the menu-bar item view
Fixture · Needs: [UI-003](#ui-003) · Sources: [menu contents](../ROADMAP.md#integration-checks), [icon rules](../../design/dwight-ui-design.md#11-app-identity--placement)

- **Scope:** Map Open, Launch at Login, Clear Ranking History and Quit to intents. Show login state and privacy-safe notices for late failures or unknown committed outcomes, including file actions. Use the supplied template icon.
- **Not here:** Login registration, deleting history or app packaging.
- **Outcome:** Dwight remains reachable when the palette is hidden.
- **Done when:** macOS tints the template image. Clear Ranking History works when learning is disabled. A late failure appears without reopening the palette.
- **Review:** Use the fixture menu in `menu/default`, `menu/login-on` and `menu/launch-failed`.
- **Screens:** Each menu on light and dark menu bars at 1× and 2×.
- **Clip:** Hide, receive a late failure, read it, then choose Open.
- **Perf:** `IDLE` with the menu item installed.
- **Test:** *Functional:* choose each item; expect one intent. *Automated:* menu-state mapping; expect correct checked state. *Manual:* navigate with VoiceOver; expect names and checked state.

## Actions, Vim and settings

<a name="ui-200"></a>

### UI-200: Specify desktop settings and folder access
Fixture · Needs: [UI-114](#ui-114) · Resolves gate G4 · Sources: [settings references](../CONFIGURATION.md#settings-and-local-data), [Vim option](../PALETTE.md#vim-navigation), [identity](../../design/dwight-ui-design.md#11-app-identity--placement)

- **Scope:** Propose settings, About, plugin enablement and searchable roots in the design document. Add fixture scenes using existing components.
- **Not here:** Storage, permission changes or production navigation.
- **Outcome:** Reviewers can approve one consistent design before feature teams build separate screens.
- **Done when:** Each screen names its entry, focus order, empty and error states and narrow form. Root access and exclusions are explicit. The owner records approval or changes.
- **Review:** Walk `settings-concept/*` by keyboard at wide and narrow widths.
- **Screens:** Every proposed screen in the standard set.
- **Clip:** Open settings, change section, review a folder and go back.
- **Perf:** `REST`; no feature claim.
- **Test:** *Functional:* match scenes to every settings reference in the requirement map. *Automated:* tree snapshots; expect labels and valid focus order. *Manual:* `A11Y`, plus a design review recorded in the PR.

<a name="ui-201"></a>

### UI-201: Open the Action Panel
Fixture · Needs: [UI-108](#ui-108), [UI-111](#ui-111) · Gate G2 · Sources: [panel](../../design/dwight-ui-design.md#45-action-panel-and-confirmation), [dispatch](../PALETTE.md#keyboard-shortcuts)

- **Scope:** Add the Actions button, `Mod+.` and the anchored 280 px panel. Show the target name and ordered supplied actions. Trap navigation there and return focus on close.
- **Not here:** Filtering actions, confirmation or new shortcuts.
- **Outcome:** Users can find every available action for the exact selected item.
- **Done when:** Arrows and `Ctrl+J` / `Ctrl+K` move only the action highlight. `Enter` runs it. Escape restores focus. The footer shows `Esc Close`. Changed targets close the panel.
- **Review:** Open `actions/app` from search and results. Navigate, close, then remove the item while open.
- **Screens:** Normal, focused, clipped near an edge and destructive group last.
- **Clip:** Open by key, move twice, close; caret returns to its exact place.
- **Perf:** Key-to-panel frame, UI share; `REST` when closed.
- **Test:** *Functional:* run each supplied action once. *Automated:* focus trap and target replacement; expect no result movement. *Manual:* `A11Y`; expect menu name, item and position.

<a name="ui-202"></a>

### UI-202: Add secondary actions and live availability
Fixture · Needs: [UI-201](#ui-201) · Sources: [secondary actions](../PALETTE.md#keyboard-shortcuts), [shortcut safety](../PLUGINS.md#view-model)

- **Scope:** Route `Shift+Enter` to the supplied secondary slot. Show registered shortcuts, such as Reveal. Update hints when support or permission changes.
- **Not here:** Inventing a replacement action or performing Reveal and Paste.
- **Outcome:** Familiar shortcuts work only when their exact action is available.
- **Done when:** An empty slot does nothing. Removing Reveal never makes Open the secondary action. Platform names are correct.
- **Review:** Toggle capabilities in `actions/availability` while an item is selected.
- **Screens:** App and file with Reveal, then each with the slot removed.
- **Clip:** Availability disappears before `Shift+Enter`; no intent is sent.
- **Perf:** One redraw per visible change; none for an unchanged refresh.
- **Test:** *Functional:* compare panel and footer for the same item. *Automated:* slot table; expect no promotion. *Manual:* `A11Y`; expect removed actions to disappear from navigation.

<a name="ui-204"></a>

### UI-204: Add Results-only Vim navigation
Fixture · Needs: [UI-104](#ui-104) · Sources: [Vim](../PALETTE.md#vim-navigation), [focus cases](../../design/dwight-ui-design.md#42-focus-and-vim-cases)

- **Scope:** With results focused, map `j` / `k` to down and up. Leave `h` / `l` inert in lists. Other printable text returns to search.
- **Not here:** Modes, `gg` / `G`, grid or Miller movement.
- **Outcome:** Vim movement is available without changing normal typing.
- **Done when:** Off remains the default. Plain keys always type in search. `Ctrl+J` / `Ctrl+K` behave the same in both settings.
- **Review:** Type `j` in search, Tab to results, press `j`, `k`, `h`, then `x`.
- **Screens:** Off and Results only with results focused.
- **Clip:** The review sequence under both settings.
- **Perf:** Same key-to-highlight measure as [UI-103](#ui-103); no regression.
- **Test:** *Functional:* compare query and highlight after every key. *Automated:* setting-by-focus table; expect no query from `j`. *Manual:* `A11Y`; expect selection, not letters, announced in results.

<a name="ui-205"></a>

### UI-205: Add Modal Vim navigation
Fixture · Needs: [UI-110](#ui-110), [UI-204](#ui-204) · Sources: [Insert and Normal](../PALETTE.md#vim-navigation), [mode label](../../design/dwight-ui-design.md#42-focus-and-vim-cases)

- **Scope:** Derive Insert from search focus and Normal from results focus. Add saved caret, `i`, `/`, `gg`, `G`, the 500 ms `g` limit and a fixed-width footer mode label.
- **Not here:** Grid and Miller movement.
- **Outcome:** Users can type, leave Insert and navigate without losing their query.
- **Done when:** Escape leaves Insert before clearing. Unbound Normal keys do nothing. Pointer and Tab changes update mode. IME and inner controls take priority.
- **Review:** Type `hjkl`, Escape, `j`, `gg`, `G`, `/`. Repeat with no matches.
- **Screens:** Insert, Normal and Normal with an empty ring.
- **Clip:** The full sequence, followed by a timed-out first `g`.
- **Perf:** `REST` while a pending `g` waits; one scheduled deadline only.
- **Test:** *Functional:* verify exact caret restoration. *Automated:* virtual-time mode table; expect one Escape step per press. *Manual:* `A11Y`; expect mode changes announced.

<a name="ui-206"></a>

### UI-206: Build settings and About
Fixture · Needs: [UI-200](#ui-200), [UI-205](#ui-205), [UI-008](#ui-008) · Gate G4 · Sources: [configuration](../CONFIGURATION.md#example-configuration), [Vim](../PALETTE.md#vim-navigation), [About artwork](../../design/dwight-ui-design.md#11-app-identity--placement)

- **Scope:** Build the approved window shell, appearance settings, keyboard settings with Vim examples, and About identity. Send validated edit requests through the port.
- **Not here:** Plugin approval, MCP policy, credentials or direct file writes.
- **Outcome:** Users can understand and change core UI preferences without editing a file.
- **Done when:** Vim options show their active bindings. Cancel makes no change. Save failure keeps the edit. Beet appears only as identity art.
- **Review:** Use `settings/keyboard`, `settings/appearance`, `settings/save-failed` and `about/default`.
- **Screens:** Each page and a field error.
- **Clip:** Select Modal, save, return to the palette and use Normal.
- **Perf:** `REST`; settings must not stay warm at a measurable idle cost.
- **Test:** *Functional:* compare saved intent with visible choices. *Automated:* form state and failure tests; expect no partial save. *Manual:* `A11Y`; expect group names and current values.

<a name="ui-207"></a>

### UI-207: Apply changed settings live
Fixture · Needs: [UI-206](#ui-206) · Gate G4 · Sources: [reload](../CONFIGURATION.md#settings-and-local-data), [Vim reload](../CONFIGURATION.md#vim-navigation)

- **Scope:** Apply new settings while open. Preserve query, focus and selection. Show a field error when the host rejects a reload.
- **Not here:** Watching files, parsing TOML or applying policy.
- **Outcome:** A valid change works at once; an invalid file leaves Dwight usable.
- **Done when:** Theme, motion, shortcuts and Vim update together. Enabling Modal uses current focus. The last valid values stay active after an error.
- **Review:** Send valid, invalid and valid snapshots from `settings/reload`.
- **Screens:** Reload error and the same palette before and after Vim changes.
- **Clip:** Change theme and Vim while text and selection stay fixed.
- **Perf:** One redraw batch per accepted snapshot.
- **Test:** *Functional:* press old and new shortcuts after reload; expect only new ones. *Automated:* atomic update test; expect no mixed state. *Manual:* `A11Y`; expect one error or success message.

<a name="ui-210"></a>

### UI-210: Confirm destructive actions
Fixture · Needs: [UI-201](#ui-201) · Gate G2 · Sources: [dialog](../../design/dwight-ui-design.md#45-action-panel-and-confirmation), [safety delay](../MCP.md#authorization-and-confirmation), [approval rules](../PROTOCOL.md#action-validation-and-errors)

- **Scope:** Add danger rows and a modal naming action, target and consequence. Focus Cancel. Label approval with the verb. Ignore keyboard approval for the first 400 ms. Handle expiry and withdrawal.
- **Not here:** Deciding what needs approval, approving in the UI or enabling a real destructive action.
- **Outcome:** Users see exactly what will happen and can cancel immediately.
- **Done when:** Background input is blocked. Escape works during the delay. Changed targets close the prompt. Approval answers only that request. No destructive shortcut is shown.
- **Review:** Use `confirm/quit`, press `Enter` immediately, wait, cancel; repeat with expiry and a changed target.
- **Screens:** Danger row, dialog with Cancel focused, verb focused and expired state.
- **Clip:** Rapid approval ignored, then deliberate approval once after the delay.
- **Perf:** One timer wake; `REST` while waiting.
- **Test:** *Functional:* compare every displayed field with the request. *Automated:* virtual-time and focus tests; expect zero or one reply. *Manual:* `A11Y`; expect title, consequence and Cancel announced first.

## Views and lists

<a name="ui-301"></a>

### UI-301: Move between nested views
Fixture · Needs: [UI-108](#ui-108), [UI-110](#ui-110) · Sources: [navigation](../PROTOCOL.md#action-effects-and-navigation), [restore](../PALETTE.md#focus-recovery-and-accessibility)

- **Scope:** Add a view stack and breadcrumb. Open directly into a view when the host requests one. Support `Mod+[`, Escape and supplied push and pop results. Restore query, caret, focus, selection, scroll and Vim mode.
- **Not here:** Specific layouts, routing or stored navigation.
- **Outcome:** Opening a tool and going back does not lose the original search.
- **Done when:** A validated destination opens immediately. Apply edits there while data loads. Failed loads retain the destination draft and offer Back. Ignore old updates. Returning uses fresh action identities.
- **Review:** In `nav/stack`, type while destination data loads, succeed, pop, then repeat with failure.
- **Screens:** Root, nested breadcrumb, failure and restored root.
- **Clip:** The review sequence with caret position visible.
- **Perf:** UI share from navigation reply to first current frame; separate host delay.
- **Test:** *Functional:* compare restored state field by field. *Automated:* duplicate and late effects; expect one transition. *Manual:* `A11Y`; expect destination title and initial focus announced.

<a name="ui-302"></a>

### UI-302: Add the List layout
Fixture · Needs: [UI-112](#ui-112), [UI-301](#ui-301) · Sources: [List](../PALETTE.md#list), [dimensions](../../design/dwight-ui-design.md#51-layout-sizes)

- **Scope:** Add virtualized two-line rows (shaping and rendering only visible rows plus a small overscan by default), ordered accessories and section headings at `760 × 520`.
- **Not here:** Filters, collapse, sliders or calendar reading.
- **Outcome:** Structured results show useful detail without crowding.
- **Done when:** Accessories keep supplied order and drop before titles or warnings. Dividers align at every scale. Mandatory virtualization shapes and draws only visible rows plus overscan.
- **Review:** Use `list/files` and `list/mixed` at 760, 680, 560 and 420 px.
- **Screens:** Both scenes at wide and narrow widths.
- **Clip:** Move between files with identical names in different folders.
- **Perf:** `FRAME` and shaped-row count with 500 two-line rows; verify virtualized `O(viewport)` shaping/render cost.
- **Test:** *Functional:* compare row content with fixtures. *Automated:* rectangle and breakpoint tests; expect aligned titles. *Manual:* `A11Y`; expect title, subtitle and accessories in order.

<a name="ui-304"></a>

### UI-304: Cycle supported layouts
Fixture · Needs: [UI-113](#ui-113), [UI-201](#ui-201), [UI-302](#ui-302) · Sources: [layout resolution](../PALETTE.md#layout-resolution), [transitions](../PALETTE.md#layouts)

- **Scope:** Resolve the initial layout locally using the documented precedence. Add `Mod+L`, a next-layout hint, animated transitions and “Save as default” in Actions.
- **Not here:** Querying again, loading a hierarchy or changing grants. Authorized preview reads have their own slot.
- **Outcome:** Users can change how results look without losing their place.
- **Done when:** Query and surviving selection stay fixed. No Miller on search hits. Disable saving and name the override when configuration controls the default. Responsive collapse leaves the saved choice intact.
- **Review:** Cycle `layout/two` while typing and while a slow reply arrives.
- **Screens:** Compact, List and a single-layout view with no hint.
- **Clip:** Compact to List during typing, then back; reduced motion follows.
- **Perf:** `FRAME`, missed frames and swapchain reallocations.
- **Test:** *Functional:* compare query and selected key after each switch. *Automated:* test default precedence, unsupported requests and zero new queries on a local switch. *Manual:* `A11Y`; expect layout name announced once.

<a name="ui-306"></a>

### UI-306: Explain commands and exclusive prefixes
Fixture · Needs: [UI-109](#ui-109), [UI-301](#ui-301) · Sources: [routes](../SEARCH.md#routing-a-query), [scheduling](../SEARCH.md#scheduling-a-command)

- **Scope:** Keep `fs ` compact with parent paths. Show guidance, denial, progress, limited coverage, failure and completed misses. Offer Update results, Rescan, narrower roots or Retry as supplied.
- **Not here:** Parsing prefixes, trying another provider or showing example-prefix chips.
- **Outcome:** Users know which command received their text and why it has no results.
- **Done when:** `fs` can show catalog rows. `fs ` shows File Search guidance. `fs 2+2` stays with files. A blocked prefix never displays catalog results.
- **Review:** Replay `fs`, `fs `, `fs a`, `fs abc`, `fs 2+2` and each failure.
- **Screens:** Route label, minimum-length help, timeout and disabled command.
- **Clip:** Change `fs abc` to `term`; a late file reply stays hidden.
- **Perf:** UI share of `PRESENT`; count one query intent per committed edit.
- **Test:** *Functional:* check scope text for each reply. *Automated:* exact fixture log; expect no second provider. *Manual:* `A11Y`; expect command name before state or count.

## Files and previews

<a name="ui-401"></a>

### UI-401: Add the Preview layout
Fixture · Needs: [UI-304](#ui-304) · Sources: [Preview](../PALETTE.md#preview), [collapse](../../design/dwight-ui-design.md#52-responsive-collapse)

- **Scope:** Add dense results beside a supplied inline detail pane. Support validated split ratios and the documented collapse to results only.
- **Not here:** Lazy loading, file formats or Quick Preview.
- **Outcome:** Users can inspect a selection without leaving the result list.
- **Done when:** Ratios use space after gutters. The pane closes when its item disappears. Below 720 effective pixels only results remain, without changing the chosen layout.
- **Review:** Open `preview/inline` at 1040, 720 and 719 effective pixels, then at 200%.
- **Screens:** Each breakpoint, no selection and a custom ratio.
- **Clip:** Move through three rows, resize narrow and return wide.
- **Perf:** `FRAME` during resize and row movement.
- **Test:** *Functional:* compare detail with selected key. *Automated:* exact pane widths either side of 720; expect no one-pixel overlap. *Manual:* `A11Y`; expect results before preview.

<a name="ui-402"></a>

### UI-402: Load previews without mixing items
Fixture · Needs: [UI-401](#ui-401) · Sources: [lazy preview](../plugins/FILE-SEARCH.md#inspect-a-match), [rapid navigation](../PERFORMANCE.md#responsiveness-under-load)

- **Scope:** Request lazy content after 25 ms on one item. Show loading and failure. Accept one bounded reply for the current read, item and version. Cancel on change. In plain text show truncation and scroll to the supplied match, even without syntax highlighting.
- **Not here:** Decoding formats or caching private content after close.
- **Outcome:** The preview always belongs to the highlighted item.
- **Done when:** Moving every 15 ms requests only the final item. Ignore incomplete or obsolete replies. Removed or revoked items clear at once.
- **Review:** Replay A then B, with A's reply late and B timing out.
- **Screens:** Inline, loading, ready, failed and vanished file.
- **Clip:** Rapid movement, stop, then ready preview; include request IDs in debug.
- **Perf:** UI share of `PREVIEW`; count requests and cancellations.
- **Test:** *Functional:* compare item and preview identity. *Automated:* reorder, duplicate and omit replies; expect no mixed content. *Manual:* `A11Y`; expect loading and ready announced without moving focus.

<a name="ui-403"></a>

### UI-403: Render code previews
Fixture · Needs: [UI-402](#ui-402) · Gate G12 · Sources: [syntax tokens](../../design/dwight-ui-design.md#24-muted-code-syntax-tokens-inside-sunken-well), [renderers](../PALETTE.md#preview)

- **Scope:** Render bounded text (up to 64 KiB excerpts) with line numbers, viewport-first syntax highlighting and text shaping (highlighting and shaping the visible ~80–120 lines around the top or match line immediately, and lazily highlighting the remainder of the 64 KiB excerpt on scroll or off-thread), content-match lines and supplied match ranges. Keep a plain-text fallback.
- **Not here:** Reading or searching files, editing or executing code.
- **Outcome:** Users can recognize a source file and see the exact matching line.
- **Done when:** UTF-8 errors and unknown languages remain readable. First visible frame highlights and shapes only the visible ~80–120 lines to stay within the 75 ms P95 `PREVIEW` budget (including 25 ms dwell); remaining excerpt lines highlight lazily on scroll or off-thread off the input path. Match marking survives without color.
- **Review:** Open Rust, Markdown-as-source, unknown, invalid UTF-8 and 64 KiB fixtures.
- **Screens:** Match in first and later lines, plain fallback and long line.
- **Clip:** Select a content result; its matching line scrolls into view.
- **Perf:** `PREVIEW` UI share for 64 KiB (separating initial ~80–120-line viewport highlight/shape time from deferred full-excerpt highlight time) and added binary size.
- **Test:** *Functional:* compare line numbers and match positions. *Automated:* token and boundary snapshots; expect original text unchanged. *Manual:* `A11Y`; expect selectable text and line context.

<a name="ui-404"></a>

### UI-404: Render Markdown, folders and metadata
Fixture · Needs: [UI-402](#ui-402) · Sources: [native previews](../PALETTE.md#preview), [safe file previews](../plugins/FILE-MANAGER.md#publish-a-directory-and-inspect-a-file)

- **Scope:** Render bounded Markdown, metadata, directory summaries and archive listings from supplied data.
- **Not here:** Remote images, active links, archive extraction or filesystem reads.
- **Outcome:** Common non-code items remain useful in the same pane.
- **Done when:** Opening a preview starts no network request or external action. Unsupported or oversized content falls back to metadata.
- **Review:** Open one scene per format, plus remote-image Markdown and unknown type.
- **Screens:** Markdown, folder, archive, metadata and fallback.
- **Clip:** Navigate through all types without changing focus.
- **Perf:** `PREVIEW` UI share for the largest text fixture.
- **Test:** *Functional:* compare counts and metadata. *Automated:* malicious-link fixture; expect no outgoing intent. *Manual:* `A11Y`; expect headings, lists and truncated values to be exposed.

<a name="ui-405"></a>

### UI-405: Render image previews
Fixture · Needs: [UI-402](#ui-402) · Sources: [media limits](../plugins/FILE-SEARCH.md#inspect-a-match), [view model](../PLUGINS.md#view-model)

- **Scope:** Show supplied validated image data, fitted without upscaling. Add alternate text, metadata, loading and decode errors. Release textures on selection change.
- **Not here:** Animation, file reads, zoom or export.
- **Outcome:** Users can identify an image before opening it.
- **Done when:** Large or unsupported images show metadata. Decoding stays off the input thread. Old textures are released after navigation and close.
- **Review:** Open small, transparent, wide, corrupt and oversized fixtures.
- **Screens:** Each fixture in Obsidian and Paper.
- **Clip:** Move quickly between two images and stop; only the final image appears.
- **Perf:** `PREVIEW` UI share, decode time and peak CPU and GPU memory.
- **Test:** *Functional:* compare aspect ratio and dimensions. *Automated:* repeat navigation; expect bounded cache size. *Manual:* `A11Y`; expect file name or supplied alternate text.

<a name="ui-406"></a>

### UI-406: Render PDF previews
Fixture · Needs: [UI-405](#ui-405) · Gate G12 · Sources: [native renderers](../PALETTE.md#preview), [media limits](../PLUGINS.md#view-model)

- **Scope:** Render a bounded first-page preview and page count through the approved decoder. Show encrypted, corrupt and unsupported states as metadata.
- **Not here:** Full document navigation, annotation or password storage.
- **Outcome:** Users can identify a PDF without opening another app.
- **Done when:** Decoder limits, license, cancellation and binary cost are documented. Failure never blocks navigation.
- **Review:** Open one-page, multi-page, encrypted, corrupt and oversized demo PDFs.
- **Screens:** Page, encrypted state and metadata fallback.
- **Clip:** Cancel a slow page by moving to text, then return.
- **Perf:** First readable page and peak memory; report separately from the text target.
- **Test:** *Functional:* compare page and count. *Automated:* limits and cancellation; expect no content after cancel. *Manual:* `A11Y`; expect file, page and encrypted status.

<a name="ui-407"></a>

### UI-407: Open Quick Preview when panes collapse
Fixture · Needs: [UI-402](#ui-402) · Sources: [collapse](../../design/dwight-ui-design.md#52-responsive-collapse), [focus](../PALETTE.md#keyboard-shortcuts)

- **Scope:** With results focused, `Space` opens the current preview over results. `Space` or Escape closes it. Make scrollable preview content a Tab stop.
- **Not here:** Opening from search, changing items inside, or preview-only shortcuts.
- **Outcome:** Hidden preview panes remain reachable by keyboard.
- **Done when:** Query, selection and results focus return exactly. Selection removal closes it. `Space` in search types a space. Unsupported items do not open.
- **Review:** At 680 px, open a long code file, Tab to scroll, close, then type a space in search.
- **Screens:** Open, scroll focused and restored results.
- **Clip:** Full sequence with preserved caret and selection.
- **Perf:** UI share from key to first frame; exclude an unfetched preview.
- **Test:** *Functional:* press an arrow after close; expect it to navigate results. *Automated:* focus and Escape order; expect one transition. *Manual:* `A11Y`; expect preview name and focus return.

<a name="ui-408"></a>

### UI-408: Add reusable filters
Fixture · Needs: [UI-302](#ui-302) · Gate G2 · Sources: [filters](../../design/dwight-ui-design.md#44-badges-and-filters), [negotiated values](../PLUGINS.md#view-model)

- **Scope:** Draw up to four short options as a segment and larger sets as a menu. Support category-tab presentation, selected value, Tab order, disabled choices and narrow wrapping.
- **Not here:** Filtering data or inventing options.
- **Outcome:** Users can narrow a list and always see the active filter.
- **Done when:** Moving inside an open menu changes nothing until committed. Each commit sends one supplied value. Changing a filter preserves query text.
- **Review:** Use `filters/two`, `filters/six` and `filters/tabs` by keyboard and pointer.
- **Screens:** Every type focused, selected, disabled and wrapped.
- **Clip:** Open the six-item menu, cancel, then choose Documents.
- **Perf:** `REST` when closed.
- **Test:** *Functional:* compare label and committed value. *Automated:* keyboard table; expect one intent per commit. *Manual:* `A11Y`; expect group, option and selected state.

<a name="ui-409"></a>

### UI-409: Page long lists and keep position
Fixture · Needs: [UI-302](#ui-302) · Sources: [streaming focus](../PALETTE.md#focus-recovery-and-accessibility), [paging](../PLUGINS.md#view-model)

- **Scope:** Call `load_more(cursor)` near the end. Preserve the parent stamp, earlier action handles, highlight, scroll anchor and caret on append.
- **Not here:** Creating cursors, loading every row or paging Root Search.
- **Outcome:** Long file lists stay responsive without jumping.
- **Done when:** One page request is active at a time. Loading and failure do not hide current rows. Invalidated pages restart from the first page.
- **Review:** Use `list/paged` with 10,000 logical rows, delayed page three and invalidation.
- **Screens:** Loading page, page failure, end and reset.
- **Clip:** Scroll across three pages, prepend a change and keep the same visible item.
- **Perf:** `FRAME`, live row count and memory after paging down and back.
- **Test:** *Functional:* return to an earlier page. *Automated:* duplicate and late pages; expect unique ordered keys. *Manual:* `A11Y`; expect selection retained and count described honestly.

<a name="ui-410"></a>

### UI-410: Build File Search views
Fixture · Needs: [UI-306](#ui-306), [UI-407](#ui-407), [UI-408](#ui-408), [UI-409](#ui-409) · Sources: [modes](../plugins/FILE-SEARCH.md#find-a-name-or-search-inside-files), [actions](../plugins/FILE-SEARCH.md#act-on-the-selected-file), [coverage](../../design/dwight-ui-design.md#62-feature-states)

- **Scope:** Combine filename, content and folder views. Show supported filters, a separate content toggle, partial results, tool availability and access-denied states.
- **Not here:** Searching, file operations or directory traversal.
- **Outcome:** Users can search names or contents and inspect the right match.
- **Done when:** Filename misses never start content search. Losing read access keeps permitted names. Folder results contain only supplied folders. Distinguish listing, frozen results and caps even with zero rows. Reserve “no matches” for completed searches.
- **Review:** Open `files/names`, `files/content`, `files/folders`, `files/limited`, `files/unavailable` and `files/denied`.
- **Screens:** Each scene at wide and narrow widths.
- **Clip:** Search a name, inspect plain text, turn on content, receive a partial result and recover.
- **Perf:** UI share of `FILENAME` and `PREVIEW`.
- **Test:** *Functional:* follow one file through all modes. *Automated:* intent log; expect no automatic content request. *Manual:* `A11Y`; expect filter, count and partial status.

<a name="ui-411"></a>

### UI-411: Add Miller columns
Fixture · Needs: [UI-402](#ui-402) · Sources: [Miller](../PALETTE.md#miller), [collapse](../../design/dwight-ui-design.md#52-responsive-collapse)

- **Scope:** Draw parent, current and preview panes at the specified ratios. Style the ancestor without a selection rail. Add breadcrumb, responsive collapse and empty root parent.
- **Not here:** Moving between folders, tabs or file operations.
- **Outcome:** Users can see where a file sits in its folder.
- **Done when:** Parent drops below 960 effective pixels and preview below 720. High Contrast adds `▸` and a border to the ancestor. Current selection stays distinct.
- **Review:** Open `miller/browse` at 960, 959, 720 and 719 effective pixels, and at the root.
- **Screens:** Every width, both High-Contrast themes and root.
- **Clip:** Resize through all breakpoints; selected file and path stay fixed.
- **Perf:** `FRAME` and missed frames while resizing at 120 Hz where available.
- **Test:** *Functional:* compare panes with one path. *Automated:* exact breakpoint rectangles; expect only documented panes. *Manual:* `A11Y`; expect path, parent context and current list.

<a name="ui-412"></a>

### UI-412: Navigate folders in Miller
Fixture · Needs: [UI-205](#ui-205), [UI-409](#ui-409), [UI-411](#ui-411) · Sources: [Miller navigation](../PALETTE.md#miller), [Vim rules](../PALETTE.md#vim-navigation)

- **Scope:** With results focused, send ascend, enter-folder and open-leaf intents for arrows. Add Vim `h` / `l`, current-folder filtering and preserved ancestor selection.
- **Not here:** Reading directories or opening a file.
- **Outcome:** Folder browsing feels immediate without confusing search editing with navigation.
- **Done when:** In search, left and right move the caret. `l` enters folders but leaves files alone. Right opens a leaf once. Going up highlights the folder just left.
- **Review:** Browse down two levels, filter, go up, then select a leaf and press `l` and `→`.
- **Screens:** Folder, leaf, filtered child and unavailable parent.
- **Clip:** Full sequence with keys and path shown.
- **Perf:** UI share of the [1,000-entry folder target](../plugins/FILE-MANAGER.md#performance).
- **Test:** *Functional:* compare path after each key. *Automated:* setting, focus and item-type table; expect exact intents. *Manual:* `A11Y`; expect folder change and focused item announced.

<a name="ui-413"></a>

### UI-413: Rename or trash one file
Fixture · Needs: [UI-210](#ui-210), [UI-410](#ui-410) · Gate G13 · Sources: [file actions](../plugins/FILE-SEARCH.md#act-on-the-selected-file), [review rules](../plugins/FILE-MANAGER.md#review-and-apply-changes)

- **Scope:** Add a labeled one-name field with supplied validation. Show both names for approval. Show the exact file for Move to Trash.
- **Not here:** Writing files, batch changes or permanent deletion.
- **Outcome:** Users can review the exact file change before it happens.
- **Done when:** Invalid names keep the draft. Changing the name voids review. Cancel sends no mutation. Trash never offers permanent deletion as fallback.
- **Review:** Rename to a conflict, fix it, cancel; then trash a source replaced during review.
- **Screens:** Field, inline error, rename review, trash review and unknown result.
- **Clip:** Conflict, correction, review and deliberate confirmation.
- **Perf:** `REST`; validation draws on the next update.
- **Test:** *Functional:* compare approved source and name. *Automated:* stale plan and cancel; expect zero apply intents. *Manual:* `A11Y`; expect error beside the field and full target in the dialog.

<a name="ui-419"></a>

### UI-419: Choose searchable folders
Fixture · Needs: [UI-206](#ui-206) · Gate G4 · Sources: [system providers](../plugins/FILE-SEARCH.md#system-search-providers), [data access](../plugins/FILE-SEARCH.md#what-runs-where), [settings](../CONFIGURATION.md#settings-and-local-data)

- **Scope:** Build approved views for searchable roots and exclusions. Name the tools used for discovery and content search before approval. Show denied folders and incomplete coverage.
- **Not here:** Requesting OS access directly, running tools or granting MCP access.
- **Outcome:** Users choose searchable roots and know that `fd` lists names, Nucleo matches them and only explicit content queries send terms to `rg`.
- **Done when:** Nothing outside a chosen root is implied. Cancelling approval sends no terms. Name and content access read as separate permissions.
- **Review:** Add a demo root, exclude a folder, review the tools, cancel, then remove the root.
- **Screens:** No roots, one root, tool disclosure, denied folder and partial coverage.
- **Clip:** The review steps, ending with no searchable folders.
- **Perf:** `REST` after each change.
- **Test:** *Functional:* compare each intent with the visible choice. *Automated:* cancel and failure cases; expect the previous setting kept. *Manual:* `A11Y`; expect folder, access and removal control read together.

## Desktop integration

<a name="ui-150"></a>

### UI-150: Show the real macOS overlay
Host · Needs: [UI-008](#ui-008), [UI-010](#ui-010), [UI-110](#ui-110), [UI-112](#ui-112) · Sources: [launch matrix](../ROADMAP.md#macos-launch-matrix), [placement](../PALETTE.md#focus-recovery-and-accessibility), [OS ownership](../ARCHITECTURE.md#os-ownership)

- **Scope:** Use a warm non-activating transparent panel sized to `compact`'s clamped max bounds so result-driven height changes update only the drawn SDF panel (resizing the native `NSWindow` and swapchain only on explicit layout switches or display changes, with click-through on transparent exterior regions). Register the shortcut and report actual delivery. Supply pointer display, primary fallback and usable area. Handle Spaces, display removal and dismissal.
- **Not here:** Inspecting the previous window, Paste or core search.
- **Outcome:** `⌘Space` opens a focused palette over the current app, then returns typing to it.
- **Done when:** Position stays fixed until dismissal or display removal, and result-height updates trigger zero native `NSWindow`/swapchain resizes. First characters are captured. Escape returns keyboard input without reading the old app's window.
- **Review:** Open over an editor in a normal window and full-screen Space, on each display. Use fixture results.
- **Screens:** Palette on two displays and over full screen.
- **Clip:** Editor, shortcut, type, Escape, continue typing in the editor.
- **Perf:** `OPEN` and `IDLE` on the named Mac; report 60 and 120 Hz separately.
- **Test:** *Functional:* move the pointer to each display before opening. *Automated:* adapter tests with fake displays; expect primary fallback. *Manual:* repeat with a real IME and VoiceOver; expect focus to enter and return correctly.

<a name="ui-151"></a>

### UI-151: Connect the embedded core
Host · Needs: [UI-105](#ui-105), [UI-109](#ui-109), [UI-110](#ui-110), [CORE-009](engine-tasks.md#core-009), [CORE-010](engine-tasks.md#core-010) · Gate G2 · Sources: [session API](../CORE-DATA-MODEL.md#sessions-and-snapshots), [boundary](../CORE-DATA-MODEL.md#data-boundaries)

- **Scope:** Implement `SessionPort` as a zero-translation pass-through over in-process `dwight-core::Session`, forwarding shared `dwight-sdk` `Arc<Snapshot>` values, `ViewRequest`s, `SelectionHandle`s, settlements and close effects directly without per-keystroke display-struct cloning. Keep the fixture host for tests.
- **Not here:** Parallel display structs, per-keystroke translation bridges, changing views, adding search logic or using the control socket.
- **Outcome:** The real core can drive the same UI directly over shared `dwight-sdk` types using a deterministic catalog and recording adapters.
- **Done when:** Both hosts pass the compact scripts with zero display-struct translation overhead across `SessionPort`. `term` and `search file` cause zero plugin queries. `dwight-sdk` and `dwight-core` stay Rune-free.
- **Review:** Compare `root/term` and `root/miss` trees from the fixture and core hosts.
- **Screens:** Fixture and core results side by side.
- **Clip:** Type `term`, replace it with a miss, then clear the field.
- **Perf:** `SUBMIT` and `PRESENT` with 500 apps and warm core.
- **Test:** *Functional:* repeat the port scripts. *Automated:* shared conformance suite; expect equal ordering and stale rejection. *Manual:* run `A11Y` with demo app names; expect no private paths in announcements.

<a name="ui-154"></a>

### UI-154: Package the signed macOS app
Host · Needs: [UI-115](#ui-115), [UI-116](#ui-116), [UI-150](#ui-150) · External: signing identity · Sources: [startup](../ARCHITECTURE.md#startup-and-recovery), [assets](../../design/dwight-ui-design.md#11-app-identity--placement)

- **Scope:** Build `Dwight.app` with its icon, font licenses, menu-bar item, login item and single-instance reopen. Use native bundle activation. Bundle pinned [File Search helpers](../plugins/FILE-SEARCH.md#macos-picker) `fd` and `rg` with their licenses. Sign both before signing the app.
- **Not here:** Updates, notarized distribution or the control socket.
- **Outcome:** The user can install, reopen, start at login and quit one app.
- **Done when:** Finder, menu and login launches reach one process. Quit unregisters the shortcut. Login can be enabled and disabled.
- **Review:** Install from a clean account, then walk Startup in the launch matrix.
- **Screens:** Finder and Dock icons, menu and login setting.
- **Clip:** Launch twice, open from the menu, quit and relaunch.
- **Perf:** Record cold launch and idle memory; no target is set for either.
- **Test:** *Functional:* inspect processes after each launch; expect one owner. *Automated:* verify app and helper signatures, pinned versions, bundle paths and font and helper licenses. *Manual:* log out and in with login on, then off.

<a name="ui-155"></a>

### UI-155: Launch the selected app through the resident
Host · Needs: [UI-150](#ui-150), [UI-151](#ui-151), [UI-116](#ui-116), [APP-004](engine-tasks.md#app-004), [APP-005](engine-tasks.md#app-005) · Sources: [handoff](../plugins/APP-LAUNCHER.md#launch-handoff)

- **Scope:** Register the linked publisher and macOS adapters. Route preflight errors, submission and asynchronous completion to the originating UI or menu.
- **Not here:** Discovery logic, ranking, Reveal or File Search.
- **Outcome:** The user opens or focuses the selected installation once.
- **Done when:** Preflight rejection keeps the view open. Submission dismisses the matching session. OS refusal arrives via completion and never steals focus.
- **Review:** Install two Demo Editors. Launch the second, then replace it during refresh.
- **Screens:** Duplicate locations, refusal and late failure notice.
- **Clip:** Type `term`, launch, reopen and receive the previous completion.
- **Perf:** `DISMISS` with a five-second completion delay; count zero plugin calls while typing.
- **Test:** *Functional:* compare selected and opened URLs. *Automated:* race replacement and commit. *Manual:* verify focus across Spaces and VoiceOver.

<a name="ui-153"></a>

### UI-153: Qualify the macOS launcher
Host · Needs: [UI-009](#ui-009), [UI-113](#ui-113), [UI-114](#ui-114), [UI-155](#ui-155), [CORE-012](engine-tasks.md#core-012), [UI-154](#ui-154) · Gate G3 · Sources: [launch matrix](../ROADMAP.md#macos-launch-matrix), [load cases](../PERFORMANCE.md#responsiveness-under-load)

- **Scope:** Run the signed app through startup, shortcut, focus, catalog and launch checks. Commit a dated report and file each failure against its task.
- **Not here:** Feature fixes, File Search load tests or Linux claims.
- **Outcome:** The team knows which launcher capabilities work on the tested Mac.
- **Done when:** Each applicable row has evidence or a named gap. Include stalled discovery, slow launches, history clearing and refresh.
- **Review:** Repeat one successful flow and one failure case, injecting a refusal if all normal runs passed.
- **Screens:** Environment details, VoiceOver result and any failure.
- **Clip:** Launch Terminal, reopen over an editor, dismiss with Escape and resume typing.
- **Perf:** Verify the synchronous-inline local catalog default (≤ 2,000 rows, plus pure bounded arithmetic when linked) against a worker fallback for oversized catalogs in [catalog ranking](../PERFORMANCE.md#scheduling-decisions) at 60 and 120 Hz. Report `OPEN`, `DISMISS`, `SUBMIT`, `PRESENT`, `FRAME` and `IDLE`.
- **Test:** *Functional:* verify the exact installation. *Automated:* confirm inline local matching eliminates local worker races on `term + Enter`, and replay 0/5/10/25 ms Enter offsets on async routes and unseen frames with pending Enter off (including ~50–100 ms dim-debouncing on async routes); count repeats and wrong launches. *Manual:* test IME, VoiceOver, displays and full-screen Spaces.

<a name="ui-251"></a>

### UI-251: Connect settings and live reload
Host · Needs: [UI-151](#ui-151), [UI-207](#ui-207), [CORE-013](engine-tasks.md#core-013) · Sources: [settings](../CONFIGURATION.md#settings-and-local-data), [Vim reload](../CONFIGURATION.md#vim-navigation)

- **Scope:** Translate edits, accepted settings and validation errors through the bridge. Use an isolated development profile.
- **Not here:** Parsing or watching files in Rune, assigning permissions or changing release settings.
- **Outcome:** Saved changes survive restart. Invalid external edits leave the current palette usable.
- **Done when:** Preferences apply atomically. A rejected edit leaves the last valid theme, keys, query and selection intact.
- **Review:** Save a theme, reopen, change Vim mode externally, introduce an invalid value, then fix it.
- **Screens:** Saved theme after restart, invalid field and recovered state.
- **Clip:** Record the reload sequence with a query and selection visible.
- **Perf:** Compare accepted and rejected updates with `REST`. Check that one file change causes no redraw loop.
- **Test:** *Functional:* restart under the same profile. *Automated:* inject reordered updates; expect only the latest valid settings. *Manual:* repeat with VoiceOver and verify one error announcement.

<a name="ui-252"></a>

### UI-252: Reveal the selected application on macOS
Host · Needs: [UI-151](#ui-151), [UI-202](#ui-202), [APP-003](engine-tasks.md#app-003), [APP-006](engine-tasks.md#app-006) · Sources: [App Launcher](../plugins/APP-LAUNCHER.md), [action slots](../PALETTE.md#keyboard-shortcuts)

- **Scope:** Connect the existing secondary action and Action Panel choice to the host's bound Reveal operation.
- **Not here:** Resolving paths from labels, launching the application or implementing Finder integration in a view.
- **Outcome:** Users can distinguish two installations and reveal the exact one they selected.
- **Done when:** Both entry points submit the same installation to Finder. Never claim selection without confirmation. Withdrawal makes the old action inert. No fallback launches the app.
- **Review:** Install two disposable Demo Editors. Select the second, press `Shift+Enter`, then repeat via Actions after replacing its bundle.
- **Screens:** Disambiguated rows, Finder selection and stale selection error.
- **Clip:** Reveal the second installation, then show that a stale request cannot reveal its replacement.
- **Perf:** Record intent-to-submission separately from observed Finder presentation and report missed frames.
- **Test:** *Functional:* compare the selected bundle location to the fixture. *Automated:* withdraw the binding before dispatch and expect zero reveals. *Manual:* check the denial with keyboard and VoiceOver.

<a name="ui-453"></a>

### UI-453: Connect explicit filename search
Host · Needs: [UI-151](#ui-151), [UI-154](#ui-154), [UI-306](#ui-306), [FS-006](engine-tasks.md#fs-006) · Sources: [routing](../SEARCH.md#routing-a-query), [picker](../plugins/FILE-SEARCH.md#macos-picker)

- **Scope:** Connect compact `fs ` results to the warm bounded `fd` + Nucleo picker over a disposable, approved root (zero per-entry `realpath`/`lstat` syscalls during `fd` ingestion, verifying top-K candidates only before display, and retaining the warm picker across dismissals for its ~5 min idle TTL while dropping immediately on revocation, root/exclusion change, Rescan or quit). Support Update results and Rescan.
- **Not here:** Persistent settings, content reads, previews or file actions.
- **Outcome:** A user can invoke filename search directly and return to app or command matches.
- **Done when:** `fs a` gives guidance. `fs abc` sends only `abc`. A hit delayed 500 ms appears automatically. Navigation freezes order. Reopening within the ~5 min idle TTL reuses the warm picker without restarting `fd`; revocation, root/exclusion change, Rescan, TTL expiry or quit drops it immediately and withdraws revoked rows. A late page cannot replace `term`.
- **Review:** Type `abc`, pause, type `fs re` through `fs readme`, navigate, update, rescan, then switch to `term` before completion.
- **Screens:** Catalog miss, minimum input, result and timeout.
- **Clip:** Show the sequence with backend call counts.
- **Perf:** Trace initial feedback within 50 ms including queueing. Measure fresh and warm (across-dismissal TTL) first-hit latency separately, and verify `realpath`/`lstat` verification counts scale with top-K candidates rather than total ingested entries.
- **Test:** *Functional:* inspect provider order. *Automated:* zero starts on title highlight, catalog miss or pause, one `fd` across edits, Update results and reopen within the ~5 min idle TTL, one more on Rescan, zero `rg`, and immediate drop on TTL expiry, revocation, root/exclusion change or quit. *Manual:* verify keyboard and VoiceOver guidance.

<a name="ui-454"></a>

### UI-454: Connect searchable roots and tool status
Host · Needs: [UI-453](#ui-453), [UI-419](#ui-419), [UI-251](#ui-251) · Sources: [refresh](../plugins/FILE-SEARCH.md#keep-results-current)

- **Scope:** Connect root selection, tool approval, exclusions and revocation to File Search.
- **Not here:** Changing OS settings or reading file contents.
- **Outcome:** The user controls which folders are searchable across restarts.
- **Done when:** A root, grant or exclusion change invalidates the affected picker and immediately withdraws affected results and bindings. Limited coverage, empty and failed states remain distinct.
- **Review:** Add two roots, restart, exclude a folder and remove one root during a query.
- **Screens:** Missing tool, limited coverage and a denied root.
- **Clip:** Remove a root with a matching row highlighted.
- **Perf:** Measure time to first verified page after restart and cancellation delay.
- **Test:** *Functional:* compare visible roots after restart. *Automated:* inject a late page. *Manual:* revoke access and verify no stale names remain.

<a name="ui-455"></a>

### UI-455: Connect dedicated file queries
Host · Needs: [UI-453](#ui-453), [UI-410](#ui-410), [FS-007](engine-tasks.md#fs-007), [FS-008](engine-tasks.md#fs-008) · Sources: [modes](../plugins/FILE-SEARCH.md#find-a-name-or-search-inside-files)

- **Scope:** Connect mode changes, filters, partial results, Update results, Rescan and optional paging. Use bundled `rg` only in explicit content mode. Pass line and match ranges through the bridge.
- **Not here:** Directory traversal, preview reads or saved root settings.
- **Outcome:** Users can narrow names or explicitly look inside files.
- **Done when:** Each command opens the right mode. Edits and Update results reuse the picker. A miss starts no content query. Only Rescan replaces the same-scope listing. Page only with a valid cursor.
- **Review:** Search folders, narrow a capped listing, switch to content, edit mid-search and revoke read access.
- **Screens:** Folder matches, partial results and denied content search.
- **Clip:** Switch modes while the previous page is in flight.
- **Perf:** Measure `FILENAME`, subsequent pages where supported and `rg` separately.
- **Test:** *Functional:* compare supported filters to a disposable tree. *Automated:* reject stale pages and cursors; check child cleanup on mode change, cancellation and revocation. *Manual:* verify keyboard recovery from a denied content query.

<a name="ui-456"></a>

### UI-456: Connect directory navigation, previews and handoff
Host · Needs: [UI-453](#ui-453), [UI-412](#ui-412), [UI-407](#ui-407), [UI-202](#ui-202), [FS-009](engine-tasks.md#fs-009), [FS-010](engine-tasks.md#fs-010), [FS-011](engine-tasks.md#fs-011) · Sources: [navigation](../plugins/FILE-SEARCH.md#browse-a-directory)

- **Scope:** Connect `Space` for Quick Preview, explicit `→` folder navigation, lazy text previews, Open and Reveal through the bridge. `Mod+L` never requests directory data.
- **Not here:** Media decoders, mutations or permission decisions in the UI.
- **Outcome:** A user can inspect and open the exact selected entry.
- **Done when:** Changing selection retires the previous preview. Replacing an entry invalidates its actions. Back restores the picker with fresh handles and zero new `fd` starts.
- **Review:** Descend into a directory, preview a leaf, reveal it, then return to the original query.
- **Screens:** Miller columns, narrow Quick Preview and stale selection error.
- **Clip:** Move from A to B while A loads and open B.
- **Perf:** Record `PREVIEW` including dwell and time to the first directory page.
- **Test:** *Functional:* verify the opened file. *Automated:* return stale content after moving. *Manual:* check caret and results focus after Back.

<a name="ui-450"></a>

### UI-450: Qualify macOS File Search under load
Host · Needs: [UI-009](#ui-009), [UI-454](#ui-454), [UI-455](#ui-455), [UI-456](#ui-456), [UI-155](#ui-155) · Sources: [integration checks](../ROADMAP.md#integration-checks), [load cases](../PERFORMANCE.md#responsiveness-under-load), [file benchmarks](../plugins/FILE-SEARCH.md#performance)

- **Scope:** Qualify the signed app and both helpers on disposable roots with known early and late hits. Record tool versions, fixture size, coverage, permission attribution and failures.
- **Not here:** Packaging, File Manager, mutations, optional renderers or backend fixes.
- **Outcome:** Users can search, browse, preview and open the exact file.
- **Done when:** All three commands work independently. Reopening within the ~5 min idle TTL reuses the warm bounded picker with zero per-entry `realpath`/`lstat` syscalls during `fd` ingestion (verifying top-K candidates only), while revoking a root, changing roots/exclusions, Rescan, TTL expiry or quit drops the picker and its names and previews immediately. Deny only content access and keep name search.
- **Review:** With Spotlight disabled, search by name, inspect, browse, switch to ripgrep and cancel. Check process cleanup.
- **Screens:** Missing helper, denied access, partial content matches and verified preview.
- **Clip:** Select a file, move to another, receive the old preview late, then open the current result.
- **Perf:** Separate `fd` startup, first paths, full listing (confirming zero ingestion `realpath`/`lstat` syscalls), peak memory, Nucleo matching, top-K verification, warm across-dismissal `FILENAME` and `rg`. Report the 1,000-entry folder target, viewport-first 64 KiB `PREVIEW` (initial ~80–120 lines vs deferred full-excerpt highlight), cancellation delay and local input and launch during a stall.
- **Test:** *Functional:* check the opened target and content match in a truncated 64 KiB preview. *Automated:* run the same page append, stale preview and retry script against both hosts; verify warm picker TTL retention across dismissal and immediate drop on revocation, root/exclusion change, Rescan or quit. Inject caps and tool loss. Count missing hits separately from partial pages and timeouts. *Manual:* verify exclusions, revocation and cleanup.

<a name="ui-451"></a>

### UI-451: Qualify macOS layouts and previews
Host · Needs: [UI-009](#ui-009), [UI-150](#ui-150), [UI-455](#ui-455), [UI-456](#ui-456) · Sources: [resize checks](../../design/dwight-ui-design.md#8-rendering-motion-and-verification), [platform checks](../ROADMAP.md#macos-launch-matrix)

- **Scope:** Measure `compact` fixed-surface SDF resizing, explicit List, Preview and Miller window/layout transitions and viewport-first 64 KiB preview navigation on a real Mac. Check native accessibility and IME after layout changes.
- **Not here:** New transitions, budget changes or Linux results.
- **Outcome:** Larger layouts remain readable and responsive on tested displays.
- **Done when:** Results cover 60 and 120 Hz where available, two scales and 200% text. Each untested case is named.
- **Review:** Cycle search layouts while typing, enter a folder explicitly, resize Miller and move every 15 ms through 64 KiB files.
- **Screens:** Each real window layout on the tested displays.
- **Clip:** Layout cycle and rapid preview navigation at native speed.
- **Perf:** `FRAME`, viewport-first `PREVIEW`, missed frames, swapchain reallocations (verify zero on `compact` result changes; measure on explicit layout/display resizes) and peak GPU memory.
- **Test:** *Functional:* compare focus and query after each switch. *Automated:* replay one script for every run; expect identical intent log. *Manual:* VoiceOver and a real IME during transitions; expect no lost composition.

<a name="ui-452"></a>

### UI-452: Connect reviewed file changes
Host · Needs: [UI-456](#ui-456), [UI-413](#ui-413), [FS-012](engine-tasks.md#fs-012) · Gate G13 · Sources: [actions](../plugins/FILE-SEARCH.md#act-on-the-selected-file)

- **Scope:** Wire the rename and trash dialogs to the reviewed single-file operation. Use disposable files only.
- **Not here:** Batch changes, File Manager or permanent deletion.
- **Outcome:** The user can confirm or cancel a change to the exact file on screen.
- **Done when:** Replacement invalidates approval. A lost acknowledgement prompts verification without replay.
- **Review:** Cancel, race replacement, then approve a fresh rename and trash request.
- **Screens:** Review, changed target, success and unknown outcome.
- **Clip:** Show the old and new names, confirmation and directory refresh.
- **Perf:** Time confirmation to acknowledgement and refresh separately.
- **Test:** *Functional:* inspect the directory and Trash. *Automated:* check zero calls after cancellation. *Manual:* verify Cancel focus and target announcement.

## Deferred UI work

These proposals are outside the [current objective](../ROADMAP.md#current-objective). Keep IDs for traceability. Recheck designs, contracts and dependencies before selecting any of them. Pending Enter also needs evidence and explicit approval.

<a name="ui-303"></a>

### UI-303: Collapse list sections
Fixture · Needs: [UI-302](#ui-302) · Gate G2 · Sources: [List](../PALETTE.md#list)

- **Scope:** Introduce collapsible headings with the first grouped view that needs them. Add the fixed time column with Calendar.
- **Review:** Collapse a selected group, refresh and expand. Focus the heading and disable hidden actions. Verify keyboard and accessibility state. Capture both states and measure `FRAME` on 500 rows.

<a name="ui-305"></a>

### UI-305: Show brief result messages
Fixture · Needs: [UI-302](#ui-302) · Sources: [effects](../PROTOCOL.md#action-effects-and-navigation), [Hello result](../plugins/HELLO.md#from-query-to-action)

- **Scope:** Introduce a plain status toast with Hello. Show it once before navigation. Errors remain beside the affected item.
- **Review:** Choose Hola, replay a duplicate and deliver a stale effect. Capture Compact and narrow List. Verify one announcement, no focus change and one expiry wake.

### Calculator and Paste

<a name="ui-106"></a>

### UI-106: Show Calculator guidance and answers
Fixture · Needs: [UI-104](#ui-104) · Gate G10 · Sources: [root behavior](../plugins/CALCULATOR.md#get-an-answer-in-root-search), [compact](../PALETTE.md#compact)

- **Scope:** Render supplied guidance, answer and error states in one card. Cover the variable route (`120 +`) and literal route (`= 2^8`). Use the answer as a selectable item.
- **Not here:** Parsing, evaluating, choosing the route or formatting a number.
- **Outcome:** An operator gives immediate help, then a complete expression gives a copyable answer in the same place.
- **Done when:** `120 +` shows “Enter a number to add” without selection or Copy. `120 + 18%` shows `141.6` and Copy. Division by zero replaces the old answer and offers no action.
- **Review:** Replay `120`, `120 +`, `120 + 18%`, `12 + 3 /`, `12 / 0`, then delete back to `12`.
- **Screens:** Catalog result, guidance, answer, focused answer, error and an answer at the 128-digit limit.
- **Clip:** The same sequence. Focus stays in search throughout.
- **Perf:** UI share of `SUBMIT` and `PRESENT` for guidance and answer, separately.
- **Test:** *Functional:* displayed text equals the fixture's action value exactly. *Automated:* replay late replies; expect no old answer. *Manual:* `A11Y`; expect guidance and errors announced once, without moving focus.

<a name="ui-152"></a>

### UI-152: Copy an answer and return focus on macOS
Host · Needs: [UI-150](#ui-150), [UI-151](#ui-151), [UI-106](#ui-106) · External: Calculator · Sources: [copy flow](../plugins/CALCULATOR.md#copy-or-paste-the-displayed-answer), [commit rules](../CORE-DATA-MODEL.md#commit-exactly-once)

- **Scope:** Implement the approved clipboard adapter and acknowledgement. Close only after success, then return input when the user has not switched apps.
- **Not here:** Reading the clipboard, Paste or retrying.
- **Outcome:** Copying an answer closes Dwight once and leaves the editor ready.
- **Done when:** Clipboard text equals displayed text. Denial keeps the answer. A late acknowledgement cannot close a new session.
- **Review:** Run success, refusal, edit-before-commit and missing acknowledgement with the recording adapter, then one real Copy.
- **Screens:** Denied Copy and unknown outcome.
- **Clip:** Calculate in Dwight, copy, then paste manually in the editor.
- **Perf:** Time clipboard acknowledgement separately from `DISMISS`.
- **Test:** *Functional:* real clipboard contains `141.6`. *Automated:* commit races; expect one write only when commit wins. *Manual:* switch apps during Copy; expect no focus theft.

<a name="ui-208"></a>

### UI-208: Show richer calculations
Fixture · Needs: [UI-106](#ui-106) · Sources: [calculation families](../plugins/CALCULATOR.md#what-can-i-calculate), [rate failure](../plugins/CALCULATOR.md#acceptance-cases)

- **Scope:** Render supplied units, radix, dates, time zones and currency provenance. Show rate time, offline age and missing-rate errors.
- **Not here:** Conversion, clock lookup or rate refresh.
- **Outcome:** Users can tell what an answer means and how old its rate is.
- **Done when:** Rate age is text, not color alone. Long zones wrap without changing the copied value. A replaced answer loses its old action.
- **Review:** Open `calc/unit`, `calc/time`, `calc/rate-old` and `calc/rate-missing`.
- **Screens:** All four, including narrow width.
- **Clip:** Cached answer, replacement rate, then attempted old Copy.
- **Perf:** UI share of `PRESENT`; no frame tied to rate refresh when unchanged.
- **Test:** *Functional:* compare displayed and bound values. *Automated:* update while selected; expect old selection rejected. *Manual:* `A11Y`; expect units, zone and age in reading order.

<a name="ui-209"></a>

### UI-209: Show a verified Paste handoff
Fixture · Needs: [UI-110](#ui-110), [UI-202](#ui-202) · Sources: [Paste](../PALETTE.md#focus-recovery-and-accessibility), [outcomes](../plugins/CALCULATOR.md#copy-or-paste-the-displayed-answer)

- **Scope:** Hide without ending the session while Paste runs. Dismiss on success. Restore on definite failure when still relevant. Show explicit Copy or “verify the destination” as supplied.
- **Not here:** Finding windows, sending input or changing the clipboard.
- **Outcome:** A failed Paste returns users safely to the same answer without trying another window.
- **Done when:** A user app switch prevents restoration. Unknown outcome never retries or copies. A late reply cannot affect a new palette.
- **Review:** Run success, refusal, target lost, unknown outcome and user-switched fixtures.
- **Screens:** Restored failure with Copy, permission help and unknown outcome.
- **Clip:** Hide, refusal, restore, then choose Copy explicitly.
- **Perf:** Report hide and restore frames separately from adapter time.
- **Test:** *Functional:* edit before commit; expect cancellation. *Automated:* handoff state table; expect one Paste intent and no automatic Copy. *Manual:* `A11Y`; expect failure and restored focus announced.

<a name="ui-250"></a>

### UI-250: Qualify Paste on macOS
Host · Needs: [UI-209](#ui-209), [UI-152](#ui-152) · External: core policy and Accessibility grant · Sources: [target capture](../ARCHITECTURE.md#opening-the-palette), [checks](../ROADMAP.md#qualification-by-capability)

- **Scope:** Capture a target without delaying open. Inspect it after the first frame with a 250 ms limit. Implement approved Paste, clipboard preservation and consent loss.
- **Not here:** Paste on Linux or a fallback to the foreground window.
- **Outcome:** Calculator Paste reaches only the original window.
- **Done when:** An uncertain target withholds Paste. External clipboard changes survive. Revocation stops dispatch. A lost acknowledgement is never replayed.
- **Review:** Test two same-titled editor windows, close one, stall inspection, revoke access and replace the clipboard.
- **Screens:** Before consent, after refusal and lost target.
- **Clip:** Calculate from a spreadsheet, Paste, then repeat after closing the original sheet.
- **Perf:** `OPEN` with inspection stalled for two seconds; record Paste acknowledgement separately.
- **Test:** *Functional:* verify the exact receiving window. *Automated:* fake target and clipboard races; expect no wrong-window input. *Manual:* repeat with VoiceOver active; expect permission reason before the OS prompt.

<a name="ui-309"></a>

### UI-309: Show Calculator history
Fixture · Needs: [UI-208](#ui-208), [UI-302](#ui-302) · Gate G13 · Sources: [history](../plugins/CALCULATOR.md#review-a-calculation)

- **Scope:** Render supplied expressions, original answers and times in List. Add disable collection and Clear intents, with confirmation if requested.
- **Not here:** Recording, retention or recalculating entries.
- **Outcome:** Users can reuse an earlier answer without changing its original value.
- **Done when:** Old rate results keep their value and time. Empty and failed loads differ. Clearing calculator history does not mention clipboard or ranking history.
- **Review:** Open `calc/history`, select a conversion, disable collection and clear.
- **Screens:** Filled, empty, disabled and read failure.
- **Clip:** Open from Actions, move to an old conversion and return with `Mod+[`.
- **Perf:** `FRAME` with 500 supplied entries.
- **Test:** *Functional:* compare old values after a fixture rate change. *Automated:* independent clear intent; expect exact scope. *Manual:* `A11Y`; expect expression, answer and time.

<a name="ui-418"></a>

### UI-418: Inspect apps and calculations
Fixture · Needs: [UI-210](#ui-210), [UI-309](#ui-309), [UI-401](#ui-401) · Sources: [app details](../plugins/APP-LAUNCHER.md#reveal-copy-or-manage-an-app), [calculation breakdown](../plugins/CALCULATOR.md#review-a-calculation)

- **Scope:** Render supplied app metadata and process actions, plus Calculator breakdowns. Mark unknown running state honestly.
- **Not here:** Reading processes, quitting apps or calculating steps.
- **Outcome:** Users can inspect an app or answer without losing its original actions.
- **Done when:** Hide, Quit, Force Quit and Restart appear only when supplied. Force Quit confirms the exact app. PID and memory disappear when unavailable.
- **Review:** Open running, stopped, unknown and duplicate apps; open `540 × 0.32`.
- **Screens:** App detail, missing metadata, Force Quit and calculation breakdown.
- **Clip:** Inspect Terminal, cancel Force Quit and return to its row.
- **Perf:** UI share of `PREVIEW` for lazy details.
- **Test:** *Functional:* compare displayed fields with fixtures. *Automated:* target replacement during confirmation; expect zero approval intents. *Manual:* `A11Y`; expect unknown values described, not guessed.

### Conditional activation and custom plugins

<a name="ui-203"></a>

### UI-203: Hold one early Enter
Fixture · Needs: [UI-108](#ui-108) · Gate G5 · Sources: [pending Enter](../PALETTE.md#fast-typing-and-activation), [performance case](../PERFORMANCE.md#acceptance-tests)

- **Scope:** If approved, hold one plain `Enter` for the current pending query for at most 100 ms. Use only the host's eligibility flag. Show “Press Enter to run” after expiry.
- **Not here:** Queuing secondary, destructive, fallback, file or plugin actions.
- **Outcome:** Fast users can launch a local match without a second press when it is still safe.
- **Done when:** Editing, navigation, focus or mode change, dialog, dismissal, ineligible or empty results and timeout all cancel it.
- **Review:** Replay replies at 0, 5, 10, 25, 99 and 101 ms. Repeat each cancellation.
- **Screens:** Waiting and expired footers.
- **Clip:** Eligible reply before expiry, then the same query after expiry.
- **Perf:** Report activations, extra presses and wrong launches separately.
- **Test:** *Functional:* hold `Enter`; expect repeat ignored. *Automated:* virtual-clock tests for every rule; expect at most one intent. *Manual:* `A11Y`; expect expiry announced once.

<a name="ui-307"></a>

### UI-307: Review plugins and grant approval
Fixture · Needs: [UI-206](#ui-206), [UI-210](#ui-210), [UI-302](#ui-302) · Gate G4 · Sources: [trust](../PLUGINS.md#host-requirements), [trigger approval](../CONFIGURATION.md#settings-and-local-data)

- **Scope:** Build the approved plugin list and detail views. Show executable, requested access, native privilege warning, trigger, changed approval, and enable or disable.
- **Not here:** Installing, hashing, sandboxing or granting access locally in the view.
- **Outcome:** Users can make an informed trust decision and see why approval is needed again.
- **Done when:** Approval and query-trigger consent are separate. A manifest change invalidates the old view. Empty permissions are never described as sandboxed.
- **Review:** Use new, changed executable, changed manifest, trigger conflict and disabled fixtures.
- **Screens:** Each state at wide and narrow widths.
- **Clip:** Review a plugin, decline its trigger, approve trust, then receive a changed manifest.
- **Perf:** `REST`; scrolling the longest permission list meets `FRAME`.
- **Test:** *Functional:* compare all approval fields with the fixture. *Automated:* stale approval tests; expect no reply for changed content. *Manual:* `A11Y`; expect warning before controls and Cancel first.

<a name="ui-350"></a>

### UI-350: Exercise Hello through the real host
Host · Needs: [UI-151](#ui-151), [UI-305](#ui-305), [UI-306](#ui-306), [UI-307](#ui-307) · External: runtime and Hello · Sources: [Hello](../plugins/HELLO.md), [qualification](../ROADMAP.md#qualification-by-capability)

- **Scope:** Connect list, approval, toast and failure updates to the real plugin path. Run direct and native Hello through the same scripts.
- **Not here:** Plugin features, preview or runtime fixes.
- **Outcome:** A native plugin looks and behaves like a linked one.
- **Done when:** Both modes show the same rows and toast. Root typing sends Hello nothing. Restart and reapproval states are visible.
- **Review:** Open Choose Greeting, type `HOL`, choose Hola; kill and update the child.
- **Screens:** Direct, native, restarting and reapproval states.
- **Clip:** Find, approve, filter and choose Hola.
- **Perf:** Report host round trip from [Hello](../plugins/HELLO.md#performance) and UI `PRESENT` separately.
- **Test:** *Functional:* compare trees from both modes. *Automated:* restart during query; expect one clear failure and a later recovery. *Manual:* `A11Y` on the approval and greeting flow.

### File Manager

<a name="ui-414"></a>

### UI-414: Add File Manager tabs and marks
Fixture · Needs: [UI-408](#ui-408), [UI-412](#ui-412) · Sources: [navigation](../plugins/FILE-MANAGER.md#navigate-and-filter), [marks and tabs](../plugins/FILE-MANAGER.md#mark-files-and-work-across-tabs)

- **Scope:** Add eight-tab and 256-mark limits, tab shortcuts, hidden-mark count, Show Hidden and separate state per tab. Support Miller and List.
- **Not here:** Staging, file writes or restored tabs after close.
- **Outcome:** Users can collect files while comparing folders.
- **Done when:** Marks survive filtering but not directory change. `Mod+Enter` changes only the highlighted mark. Plain Tab still moves focus. Limits explain why no item was added.
- **Review:** Mark two files, hide one with a filter, open another tab, switch back and try the limits.
- **Screens:** Two tabs, hidden mark count, both limits and narrow List.
- **Clip:** The first four review steps with macOS and Linux key labels.
- **Perf:** Tab switch UI time and `FRAME` with 256 marks.
- **Test:** *Functional:* restore query, scroll, focus and preview per tab. *Automated:* state isolation; expect no mark to cross tabs. *Manual:* `A11Y`; expect tab, count and marked state.

<a name="ui-415"></a>

### UI-415: Review a staged file change
Fixture · Needs: [UI-413](#ui-413), [UI-414](#ui-414) · Sources: [staging](../plugins/FILE-MANAGER.md#mark-files-and-work-across-tabs), [plan review](../plugins/FILE-MANAGER.md#review-and-apply-changes)

- **Scope:** Show the staged operation and source. Render destination plan, skips, conflicts and name corrections. Enable Copy Here or Move Here for an empty folder.
- **Not here:** Writing, overwriting, merging or cross-device copying.
- **Outcome:** Users can check every destination and resolve conflicts before approval.
- **Done when:** Replacing the stage is explicit. Every conflict offers Skip, another name or Cancel. Apply stays disabled while unresolved or when all items are skipped.
- **Review:** Stage `menu.png` and `panel.png`, choose Design, rename the conflict and change it again.
- **Screens:** Staged status, empty destination, conflict, resolved and stale review.
- **Clip:** Complete the documented two-screenshot move through confirmation.
- **Perf:** `FRAME` for a 256-entry review.
- **Test:** *Functional:* compare each source and destination with the plan. *Automated:* plan version tests; expect old approval unusable. *Manual:* `A11Y`; expect conflict list, errors and final totals.

<a name="ui-416"></a>

### UI-416: Report file progress honestly
Fixture · Needs: [UI-415](#ui-415) · Sources: [commit and report](../plugins/FILE-MANAGER.md#review-and-apply-changes), [recovery](../plugins/FILE-MANAGER.md#recover-from-external-changes)

- **Scope:** Show progress and applied, skipped, failed, unstarted and unknown entries. Add cancellation and review of known failures.
- **Not here:** Retrying completed or unknown work, rollback claims or writing files.
- **Outcome:** After an interruption, users know what changed and what needs checking.
- **Done when:** Cancelled and failed batches keep completed results. Unknown entries say where to verify. No action offers automatic replay.
- **Review:** Run a three-file copy with success, full-disk failure and unstarted file; repeat with lost acknowledgement.
- **Screens:** Running, cancelling, partial report and unknown result.
- **Clip:** The three-file failure, then open a fresh review of eligible files.
- **Perf:** Progress redraws are coalesced; report `FRAME` during 256 updates.
- **Test:** *Functional:* totals equal individual outcomes. *Automated:* late and duplicate progress; expect completed entries never move backward. *Manual:* `A11Y`; expect summary and individual failures, not every byte update.

<a name="ui-417"></a>

### UI-417: Enter and recover File Manager
Fixture · Needs: [UI-412](#ui-412), [UI-410](#ui-410) · Sources: [starting points](../plugins/FILE-MANAGER.md#start-here-or-from-file-search), [external changes](../plugins/FILE-MANAGER.md#recover-from-external-changes)

- **Scope:** Add root chooser, no-root state, handoff from search, missing folder, denied root, stale coverage and nearest-parent recovery.
- **Not here:** Granting roots, watching files or crossing root boundaries.
- **Outcome:** Users can start from a search result or recover when a folder disappears.
- **Done when:** The handed-off file is highlighted and unmarked. Failed handoff leaves search intact. Revocation clears every tab. Parent is available even in an empty list.
- **Review:** Open from a file, root command, no access and removed folder fixtures.
- **Screens:** Root choice, no access, stale folder, removed folder and restored search.
- **Clip:** Search, open containing folder in Manager, pop and continue the original search.
- **Perf:** UI share from handoff reply to visible anchor; report host listing separately.
- **Test:** *Functional:* compare source search before and after. *Automated:* revoke an inactive tab; expect all private names gone. *Manual:* `A11Y`; expect root names and recovery choices.

### System controls and external requests

<a name="ui-501"></a>

### UI-501: Preview a system setting
Fixture · Needs: [UI-202](#ui-202), [UI-306](#ui-306) · Sources: [commands](../plugins/SYSTEM-COMMANDS.md#find-and-apply-a-command), [groups](../UTILITIES.md#system-commands)

- **Scope:** Render proposed values, toggles, ranges and exact targets for audio, media, display, network and storage commands. Show unavailable, changed-device and failed states.
- **Not here:** Reading or changing a system setting.
- **Outcome:** Users see what will change, and where, before pressing `Enter`.
- **Done when:** Typing and highlighting send no change. `> volume 40` shows its output. Invalid ranges have no action. Success appears only after acknowledgement.
- **Review:** Open `system/volume`, `system/toggle`, `system/range-error` and `system/device-lost`.
- **Screens:** Each state and an unsupported control omitted beside a supported one.
- **Clip:** Type volume, press early, wait, press again and receive confirmation.
- **Perf:** UI share of `PRESENT` for the final `0` in `> volume 40`.
- **Test:** *Functional:* compare target and value in the intent. *Automated:* device change before settlement; expect stale failure. *Manual:* `A11Y`; expect current value, proposed value and target.

<a name="ui-502"></a>

### UI-502: Add inline sliders
Fixture · Needs: [UI-302](#ui-302) · Gate G13 · Sources: [slider behavior](../../design/dwight-ui-design.md#62-feature-states), [commit and cancel](../plugins/SYSTEM-COMMANDS.md#audio-and-media)

- **Scope:** Add labeled sliders with value and range. Arrow keys and pointer movement change a local draft. `Enter` or pointer release commits; Escape restores the last confirmed value.
- **Not here:** Sending every intermediate value or changing audio.
- **Outcome:** Users can adjust a level precisely and cancel before it applies.
- **Done when:** Slider focus never moves the result highlight. One commit sends one value. Failure restores the confirmed value and explains why.
- **Review:** Change `slider/volume` by key and pointer, cancel, then commit and reject.
- **Screens:** Resting, focused, editing, disabled and failed.
- **Clip:** Keyboard adjustment, Escape, pointer adjustment and commit.
- **Perf:** `FRAME` while dragging; one intent per commit.
- **Test:** *Functional:* compare displayed and committed value. *Automated:* bounds and step tests; expect no out-of-range value. *Manual:* `A11Y`; expect name, value and range and screen-reader adjustment.

<a name="ui-503"></a>

### UI-503: Build mixer and device lists
Fixture · Needs: [UI-501](#ui-501), [UI-502](#ui-502) · Sources: [audio and devices](../plugins/SYSTEM-COMMANDS.md#audio-and-media), [connectivity](../plugins/SYSTEM-COMMANDS.md#display-connectivity-and-storage)

- **Scope:** Build Audio Mixer, input and output choice, Bluetooth Devices and ejectable volume lists. Keep app and device identity stable across updates.
- **Not here:** Discovering devices, pairing or choosing a fallback device.
- **Outcome:** Users can control one app or device without affecting another.
- **Done when:** A removed device cannot receive a change. Missing per-app audio hides those sliders. Busy eject keeps the volume and explains the refusal.
- **Review:** Reorder 32 apps, quit one while editing, disconnect headphones and eject a busy volume.
- **Screens:** Mixer, output choice, lost device and busy volume.
- **Clip:** Edit a music level, app exits, and no master level changes.
- **Perf:** `FRAME` in a 32-app mixer with updates.
- **Test:** *Functional:* compare app ID and value. *Automated:* reorder and removal; expect focus never transfers to another slider. *Manual:* `A11Y`; expect connection and current-device state.

<a name="ui-504"></a>

### UI-504: Confirm power and Empty Trash
Fixture · Needs: [UI-210](#ui-210), [UI-501](#ui-501) · Sources: [power](../plugins/SYSTEM-COMMANDS.md#power-and-confirmation), [storage](../plugins/SYSTEM-COMMANDS.md#display-connectivity-and-storage)

- **Scope:** Add Power Menu and Empty Trash views. Show exact operation, affected scope, confirmation, cancellation and unknown outcome.
- **Not here:** Real power operations or permanent deletion fallback.
- **Outcome:** Users can choose a power or trash action without accidental activation.
- **Done when:** Unsupported actions are omitted. Cancel starts focused. Each approval is single-use. “Accepted” is not shown as proof that the machine slept.
- **Review:** Cancel Restart, then confirm Empty Trash using recording adapters.
- **Screens:** Power Menu, Restart, Empty Trash and unknown outcome.
- **Clip:** Cancel one request and approve the other; logs show only the second.
- **Perf:** `REST` while a confirmation waits.
- **Test:** *Functional:* compare dialog and intent. *Automated:* reuse approval; expect rejection. *Manual:* `A11Y`; expect exact verb and consequence.

<a name="ui-505"></a>

### UI-505: Choose a window placement
Fixture · Needs: [UI-202](#ui-202) · Sources: [placement](../plugins/WINDOW-MANAGEMENT.md#find-the-window-and-choose-a-placement), [restore](../plugins/WINDOW-MANAGEMENT.md#restore-after-moving-or-unplugging-a-display)

- **Scope:** Render placement rows with delayed app, window and display details. Show next display, Restore, minimum-size, permission and lost-target states.
- **Not here:** Inspecting or moving windows, or choosing another target.
- **Outcome:** Users know exactly which window will move.
- **Done when:** Rows stay inactive until verified. Late details update in place. A different foreground window never appears. Restore is unavailable without saved bounds.
- **Review:** Resolve `window/left-half` after 200 ms, then expire, close target and remove a display.
- **Screens:** Waiting, verified, permission, lost target and no Restore.
- **Clip:** Search, target resolves, Left Half becomes available and succeeds.
- **Perf:** UI share of `PRESENT` with a verified target; no wait on inspection.
- **Test:** *Functional:* compare subtitle and target ID. *Automated:* late reply after reopen; expect no text. *Manual:* `A11Y`; expect placement, app, window and display together.

<a name="ui-506"></a>

### UI-506: Queue external confirmation requests
Fixture · Needs: [UI-210](#ui-210) · External: requester details in the port · Sources: [external approval](../MCP.md#authorization-and-confirmation), [limits](../PROTOCOL.md#action-validation-and-errors), [queue case](../PERFORMANCE.md#acceptance-tests)

- **Scope:** Show one request at a time with requester, exact arguments, target, consequence and expiry. Support three waiting requests and queue withdrawal.
- **Not here:** Verifying requesters, granting tools or letting agents answer.
- **Outcome:** Users can identify who asked and decline safely.
- **Done when:** A fifth request is never shown. Each new prompt restarts the 400 ms guard. Expiry, disconnect and revocation remove the right request.
- **Review:** Send five requests, decline one, withdraw one waiting and expire the last.
- **Screens:** Request details, queue count, long arguments and expired state.
- **Clip:** Two prompts in sequence, showing that held `Enter` approves neither.
- **Perf:** `REST` except a visible expiry update.
- **Test:** *Functional:* compare arguments with each request. *Automated:* replies out of order; expect exact request IDs. *Manual:* `A11Y`; expect requester and consequence before controls.

<a name="ui-507"></a>

### UI-507: Build external access settings
Fixture · Needs: [UI-206](#ui-206), [UI-506](#ui-506) · Gate G4 · Sources: [access](../MCP.md#default-access), [headless consent](../CONFIGURATION.md#headless-consent)

- **Scope:** Build approved views for tool, resource, action, calendar and file-root grants. Show separate CLI and MCP consent for protected files and calendar data.
- **Not here:** Editing policy files directly or granting OS access.
- **Outcome:** Users can see and revoke what each external client may access.
- **Done when:** Missing grants show off. Root and consent are separate. Revocation takes effect visibly. The screen explains that other software can launch an approved client.
- **Review:** Grant one root, leave consent off, then grant and revoke consent.
- **Screens:** Default off, scoped root, consent warning and revoked state.
- **Clip:** Enable MCP search for demo files, review its exact scope and revoke it.
- **Perf:** `REST` after state changes.
- **Test:** *Functional:* compare one intent per grant. *Automated:* table of root, tool and consent combinations; expect no implied grant. *Manual:* `A11Y`; expect caller, data and scope together.

<a name="ui-508"></a>

### UI-508: Assign command shortcuts
Fixture · Needs: [UI-115](#ui-115), [UI-206](#ui-206), [UI-505](#ui-505) · Gate G4, G13 · Sources: [placement shortcuts](../plugins/WINDOW-MANAGEMENT.md#use-a-shortcut), [binding rules](../PALETTE.md#opening-the-palette)

- **Scope:** Let users assign, change and remove shortcuts for commands and window placements. Show the granted binding, conflicts and failed target capture.
- **Not here:** Registering keys, running a command or skipping its permission checks.
- **Outcome:** Frequent commands can have a shortcut without hiding conflicts.
- **Done when:** Reserved palette keys and overlapping bindings are refused. A failed registration keeps search access. Destructive actions offer no shortcut field.
- **Review:** Assign Left Half, cause a conflict, choose another key and remove it.
- **Screens:** Unassigned, capture, conflict, granted and failed capture of a target.
- **Clip:** The review steps with the granted binding visible.
- **Perf:** `REST` while capturing a key.
- **Test:** *Functional:* compare saved chord with the granted one. *Automated:* reserved and overlapping chords; expect refusal. *Manual:* `A11Y`; expect command name and current shortcut together.

<a name="ui-550"></a>

### UI-550: Connect system and window controls
Host · Needs: [UI-250](#ui-250), [UI-503](#ui-503), [UI-504](#ui-504), [UI-505](#ui-505), [UI-506](#ui-506) · External: system and window services · Sources: [system acceptance](../plugins/SYSTEM-COMMANDS.md#acceptance-cases), [window acceptance](../plugins/WINDOW-MANAGEMENT.md#acceptance-cases)

- **Scope:** Connect supported local adapters and exact availability. Test harmless audio and window changes on macOS. Use recording adapters for power and trash.
- **Not here:** Policy, silent consent requests or real destructive tests.
- **Outcome:** Approved controls change the displayed setting or window once.
- **Done when:** Acknowledged state replaces the proposal. Target loss changes nothing else. Window Restore works after a display disappears.
- **Review:** Change one app level, unplug headphones, place one editor and restore it.
- **Screens:** Confirmed level, lost device, placement and failure.
- **Clip:** Mixer change followed by Left Half and Restore on a test window.
- **Perf:** UI shares from [System Commands](../plugins/SYSTEM-COMMANDS.md#performance) and [Window Management](../plugins/WINDOW-MANAGEMENT.md#performance); separate OS time.
- **Test:** *Functional:* read the real setting and window after each action. *Automated:* recording power adapter; expect zero calls after Cancel. *Manual:* `A11Y` plus display and consent changes.

### Utilities

<a name="ui-601"></a>

### UI-601: Add labeled form fields
Fixture · Needs: [UI-301](#ui-301) · Gate G13 · Sources: [form behavior](../PLUGINS.md#view-model), [field states](../../design/dwight-ui-design.md#62-feature-states)

- **Scope:** Add single-line and multiline fields, labels, help, inline errors, Save and Cancel. Keep drafts local and separate from search.
- **Not here:** Template expansion, storage or provider-specific rules.
- **Outcome:** Users can enter data without changing their search or losing it after an error.
- **Done when:** Literal `hjkl` and IME input work in every Vim setting. Escape cancels only the form. Reopening starts empty. Failed Save preserves text.
- **Review:** Compose `hjkl`, trigger an error, correct it, cancel and reopen.
- **Screens:** Empty, filled, composition, error and disabled Save.
- **Clip:** The review sequence with the search intent log visible.
- **Perf:** Typing uses the same UI measure as `PRESENT`.
- **Test:** *Functional:* Tab through every field and button. *Automated:* draft lifetime and IME cases; expect zero search intents. *Manual:* `A11Y`; expect label, error and required state together.

<a name="ui-602"></a>

### UI-602: Create and fill snippets
Fixture · Needs: [UI-209](#ui-209), [UI-306](#ui-306), [UI-601](#ui-601) · Gate G13 · Sources: [definitions](../plugins/SNIPPETS.md#create-and-maintain-definitions), [fill flow](../plugins/SNIPPETS.md#find-and-fill-a-reply)

- **Scope:** Build list, create, edit, duplicate, delete and fill views. Render the supplied template preview and explicit Copy or Paste actions.
- **Not here:** Body search, code evaluation, storage or automatic expansion in other apps.
- **Outcome:** Users can review a complete reply before copying it.
- **Done when:** One field fills repeated placeholders. Fixed text skips the prompt. Changed definitions require review again. Bodies never appear in Root Search.
- **Review:** Create Follow-up, reject a duplicate keyword, fill `Sam`, cancel and reopen.
- **Screens:** Empty list, editor error, live preview, final review and delete confirmation.
- **Clip:** Find `follow`, fill `Sam`, review and copy.
- **Perf:** UI share of the 20-placeholder [Snippets target](../plugins/SNIPPETS.md#performance).
- **Test:** *Functional:* compare preview and bound text. *Automated:* privacy log; expect no draft in search or trace. *Manual:* `A11Y`; expect placeholder label and updated preview.

<a name="ui-603"></a>

### UI-603: Create and review Quicklinks
Fixture · Needs: [UI-306](#ui-306), [UI-601](#ui-601) · Gate G13 · Sources: [template rules](../plugins/QUICKLINKS.md#template-rules), [review](../plugins/QUICKLINKS.md#find-fill-and-review)

- **Scope:** Build list, create, edit, fill and full-URL review. Keep Open disabled while required fields are empty. Show fixed host separately.
- **Not here:** URL validation, encoding, network previews or browser launch.
- **Outcome:** Users can check the exact destination before opening it.
- **Done when:** Displayed URL never truncates in review. Editing disables the old result at once. Typing and cancelling contact no site.
- **Review:** Fill `a&b`, inspect `q=a%26b`, edit it, then reject an origin-changing fixture.
- **Screens:** Editor error, missing value, full review and changed-origin error.
- **Clip:** Find issues, fill `a&b`, review and open with a recording adapter.
- **Perf:** UI share of the [URL review target](../plugins/QUICKLINKS.md#performance).
- **Test:** *Functional:* compare review URL with supplied action. *Automated:* late result after edit; expect Open disabled. *Manual:* `A11Y` at 200%; expect full host and URL readable.

<a name="ui-604"></a>

### UI-604: Show My Schedule
Fixture · Needs: [UI-402](#ui-402), [UI-408](#ui-408), [UI-409](#ui-409) · Gate G13 · Sources: [agenda](../plugins/CALENDAR.md#browse-my-schedule), [join and copy](../plugins/CALENDAR.md#join-or-copy-from-the-agenda)

- **Scope:** Render Today, Tomorrow and Upcoming in List, event detail in Preview, calendar and date filters, source failures and link choices.
- **Not here:** Reading calendars, parsing links or choosing between meetings.
- **Outcome:** Users can find a room, read notes and join the correct meeting.
- **Done when:** Same-title events stay distinct. Two links require a choice. No link means no Join. One failed source leaves other events visible.
- **Review:** Use the 10:22 agenda, two reviews at 10:30, no-link event and one failed source.
- **Screens:** Agenda, detail, link choice, partial failure and narrow subtitle time.
- **Clip:** Filter `review`, compare two events and choose one meeting link.
- **Perf:** UI share of the 64 KiB notes `PREVIEW`; `FRAME` with 1,000 supplied events.
- **Test:** *Functional:* compare event, room and link IDs. *Automated:* change link before Enter; expect stale action. *Manual:* `A11Y`; expect time, title, room and service.

<a name="ui-605"></a>

### UI-605: Show the next meeting at root
Fixture · Needs: [UI-604](#ui-604) · Gate G8, G13 · Sources: [widget](../plugins/CALENDAR.md#join-from-root-search), [timing](../plugins/CALENDAR.md#performance)

- **Scope:** After a fresh first frame, show the supplied next event on empty Root Search. Add countdown and Join or a labeled My Schedule fallback.
- **Not here:** Calendar reads, old cached events on the first frame or queued Enter.
- **Outcome:** Users can join the next meeting without opening the agenda.
- **Done when:** Typing removes the widget and discards its late reply. An unchanged refresh causes no frame. A changed link needs a new selection.
- **Review:** Deliver after 50 ms, then repeat with 500 ms and type `term`.
- **Screens:** Fresh empty, “In 8m”, changed event and unsupported fallback.
- **Clip:** Open, receive event, press Join; then show the late-reply case.
- **Perf:** UI share of the 75 ms [widget target](../plugins/CALENDAR.md#performance); `IDLE` after hiding.
- **Test:** *Functional:* compare shown and joined event. *Automated:* virtual clock; expect countdown changes only when text changes. *Manual:* `A11Y`; expect no repeated countdown announcement.

<a name="ui-606"></a>

### UI-606: Add the Grid layout
Fixture · Needs: [UI-205](#ui-205), [UI-304](#ui-304), [UI-409](#ui-409) · Sources: [Grid](../PALETTE.md#grid), [dimensions](../../design/dwight-ui-design.md#51-layout-sizes)

- **Scope:** Add responsive tiles, one-line inspection strip, bottom selection rail, two-dimensional arrows and Vim movement. Keep selection across layout and text-size changes.
- **Not here:** Emoji data, media playback or category rules.
- **Outcome:** Users can scan visual choices and move through them predictably.
- **Done when:** Up and down keep the column where possible. Tiles stay at least `64 px × text scale`. Focus ring and rail do not overlap. Grid starts with tiles focused, except fresh Modal Root Search.
- **Review:** Move through uneven rows at 100 and 200%, then resize and cycle layouts.
- **Screens:** Full, narrow, focused, last uneven row and inspection strip.
- **Clip:** Arrow and `hjkl` movement, then increase text size with the same item selected.
- **Perf:** `STEP` and `FRAME`; record live tile count.
- **Test:** *Functional:* compare selected key before and after resizing. *Automated:* navigation table for uneven rows; expect deterministic movement. *Manual:* `A11Y`; expect item name, row and column.

<a name="ui-607"></a>

### UI-607: Build the Emoji Picker
Fixture · Needs: [UI-209](#ui-209), [UI-408](#ui-408), [UI-606](#ui-606) · Gate G13 · Sources: [browse](../plugins/EMOJI-PICKER.md#browse-and-inspect), [actions](../plugins/EMOJI-PICKER.md#paste-or-copy)

- **Scope:** Add category tabs, enlarged inspection, supplied variants, pins and explicit Paste, Copy, shortcode and code point actions.
- **Not here:** Searching names, learning frequency or changing clipboard data.
- **Outcome:** Users can find and insert the exact character they see.
- **Done when:** `Enter` is Paste and `Shift+Enter` is Copy. Losing Paste never changes either shortcut. Multi-code-point text stays intact. Tone changes invalidate old choices.
- **Review:** Find rocket, choose a skin-tone gesture, pin twice and lose Paste support.
- **Screens:** Category grid, rocket inspection, long sequence, missing glyph and List fallback.
- **Clip:** Search rocket, inspect, paste; then change tone on another character.
- **Perf:** `STEP` and UI share of Root Search `PRESENT`.
- **Test:** *Functional:* compare shown and bound Unicode sequences. *Automated:* scale change and tone race; expect same key or stale rejection. *Manual:* `A11Y`; expect name even when the glyph is missing.

<a name="ui-608"></a>

### UI-608: Build the local GIF Picker
Fixture · Needs: [UI-209](#ui-209), [UI-405](#ui-405), [UI-407](#ui-407), [UI-408](#ui-408), [UI-606](#ui-606) · Gate G13 · Sources: [local workflow](../plugins/GIF-PICKER.md#find-and-keep-a-gif), [playback](../plugins/GIF-PICKER.md#decode-and-play-safely)

- **Scope:** Add Local and Favorites, still tiles, labels, inspection, favorites and one bounded Quick Preview player. Support original GIF Copy and verified Paste.
- **Not here:** Decoding files, online search or copying a link as a GIF.
- **Outcome:** Users can find a saved reaction offline and inspect it before copying.
- **Done when:** `Enter` copies and `Shift+Enter` pastes. Only the visible selection may animate, at most 15 fps for five seconds or one loop. Reduced motion stays still.
- **Review:** Open `gif/wave`, favorite twice, preview, move, hide and reopen.
- **Screens:** Empty setup, grid, Favorites, playing preview, still preview and metadata fallback.
- **Clip:** Find wave, preview one loop, move and copy; repeat with reduced motion.
- **Perf:** `STEP`, 75 ms still preview target, decoded and GPU memory, `IDLE`.
- **Test:** *Functional:* compare selected, previewed and exported IDs. *Automated:* playback clock; expect zero hidden ticks and one player. *Manual:* `A11Y`; expect useful label, favorite and playback state.

<a name="ui-609"></a>

### UI-609: Search GIFs online deliberately
Fixture · Needs: [UI-608](#ui-608), [UI-615](#ui-615) · Gate G4, G14 · Sources: [online rules](../plugins/GIF-PICKER.md#search-online-deliberately)

- **Scope:** Add approved provider setup and disclosure, Online source, explicit Search Online, attribution, paging, quota, offline and revoked states.
- **Not here:** Selecting a provider, sending on typing or bypassing provider limits.
- **Outcome:** Users know who receives a search before choosing to send it.
- **Done when:** Typing, switching and highlighting send nothing. Changed text clears old results. Attribution stays visible in Grid, List and Preview. Load More stops at five pages.
- **Review:** Type `wave`, switch sources, search explicitly, edit, then deliver the old page.
- **Screens:** Consent, ready to search, attributed results, quota and offline.
- **Clip:** Full review flow with a visible outbound-request counter.
- **Perf:** `STEP` while two media replies are delayed; report provider time separately.
- **Test:** *Functional:* compare displayed search with request fields. *Automated:* request log; expect exactly one explicit request. *Manual:* `A11Y`; expect provider and disclosure before submission.

<a name="ui-610"></a>

### UI-610: Browse clipboard entries
Fixture · Needs: [UI-210](#ui-210), [UI-209](#ui-209), [UI-402](#ui-402) · Gate G13 · Sources: [find](../plugins/CLIPBOARD-HISTORY.md#find-and-inspect-an-entry), [manage](../plugins/CLIPBOARD-HISTORY.md#manage-the-list)

- **Scope:** Render supplied entries in Preview, with pin, unpin, delete, clear, pause and explicit Copy or Paste actions.
- **Not here:** Reading the clipboard, storing entries or adding them to Root Search.
- **Outcome:** Users can find and reuse an earlier text entry without changing others.
- **Done when:** `Enter` copies full text; Paste stays in Actions. Clear shows total and pinned counts. New capture invalidates Clear approval. Reopening starts without old content.
- **Review:** Filter `parcel`, pin a hidden entry, try Clear, then add a new entry during approval.
- **Screens:** Entries, pinned, empty, paused, no match and Clear confirmation.
- **Clip:** Find a tracking number, copy it, reopen and observe a fresh first frame.
- **Perf:** UI share of the 1 KiB filter [target](../plugins/CLIPBOARD-HISTORY.md#performance) and 64 KiB `PREVIEW`.
- **Test:** *Functional:* compare copied ID and full fixture text. *Automated:* privacy snapshot after close; expect no entry text. *Manual:* `A11Y`; expect pin and truncation state.

<a name="ui-611"></a>

### UI-611: Set up clipboard capture
Fixture · Needs: [UI-206](#ui-206), [UI-610](#ui-610) · Gate G4, G13 · Sources: [capture controls](../plugins/CLIPBOARD-HISTORY.md#start-pause-and-stop-capture)

- **Scope:** Add consent, app exclusions, pause, resume, revoke and unavailable-protection states using the approved settings design.
- **Not here:** Observing the clipboard or promising that apps mark every secret.
- **Outcome:** Users can choose capture knowingly and stop it from visible controls.
- **Done when:** Plugin enablement alone leaves capture off. Warnings mention unmarked sensitive text. Pause keeps entries; revoke clears them. A failed exclusion suspends capture.
- **Review:** Enable plugin, decline consent, grant, exclude an app, pause and revoke.
- **Screens:** Off, consent, active, paused, suspended and revoked.
- **Clip:** Grant, pause and revoke with entry count visible.
- **Perf:** `REST`; real observation is measured in [UI-652](#ui-652).
- **Test:** *Functional:* check state after every choice. *Automated:* transition table; expect capture intent only after consent. *Manual:* `A11Y`; expect warning and current capture state.

<a name="ui-612"></a>

### UI-612: Compose an AI chat
Fixture · Needs: [UI-302](#ui-302), [UI-601](#ui-601) · Gate G13 · Sources: [compose](../plugins/AI-CHAT.md#set-up-and-compose), [states](../../design/dwight-ui-design.md#62-feature-states)

- **Scope:** Build conversation list, provider and model label, multiline composer, Send and New Chat. Render replies as plain supplied text.
- **Not here:** Credentials, provider calls, tool execution or streaming.
- **Outcome:** Users can write and send a multi-line message deliberately.
- **Done when:** `Shift+Enter` adds a line. `Enter` sends once, except during IME composition. Opening sends nothing. Replies containing commands remain text.
- **Review:** Compose two lines through an IME, cancel, compose again, send and start a new chat.
- **Screens:** Empty, multiline, sent, unavailable provider and new chat.
- **Clip:** Compose the documented release-note request and send it once.
- **Perf:** Composer typing UI share and `FRAME` with 20 prior turns.
- **Test:** *Functional:* compare submitted text exactly. *Automated:* key and IME cases; expect zero search intents. *Manual:* `A11Y`; expect speaker, message and composer label.

<a name="ui-613"></a>

### UI-613: Stream and recover a reply
Fixture · Needs: [UI-612](#ui-612) · Gate G13 · Sources: [stream](../plugins/AI-CHAT.md#send-and-read-a-reply), [stop and retry](../plugins/AI-CHAT.md#stop-retry-copy-or-start-over)

- **Scope:** Append supplied ordered text, keep scroll and selection, and add Stop, partial, Retry, Copy Response and uncertain-delivery states.
- **Not here:** Automatic Retry or provider cancellation.
- **Outcome:** Users can read, stop and reuse a partial reply without it moving or changing later.
- **Done when:** Stop ignores late text at once. New Chat receives no old text. Retry is explicit and starts a separate reply. Copy excludes status labels.
- **Review:** Stream 100 deltas, scroll up, miss one, stop after three and deliver a late chunk.
- **Screens:** Streaming, stopped partial, failed, unknown and retry.
- **Clip:** Send, Stop, Copy, Retry, then start New Chat while a late chunk arrives.
- **Perf:** `PRESENT` UI share for one delta and `FRAME` across all 100.
- **Test:** *Functional:* compare final text with the fixture. *Automated:* missing and late deltas; expect one ordered snapshot and no extra request. *Manual:* `A11Y`; expect progress summaries, not every delta.

<a name="ui-614"></a>

### UI-614: Explain AI provider access
Fixture · Needs: [UI-206](#ui-206), [UI-210](#ui-210), [UI-612](#ui-612) · Gate G4, G13 · Sources: [first remote send](../plugins/AI-CHAT.md#first-remote-send), [provider change](../plugins/AI-CHAT.md#stop-retry-copy-or-start-over)

- **Scope:** Add approved provider and credential entry views. Before the first remote send, show provider, model, message and prior-turn disclosure with Continue and Cancel.
- **Not here:** Credential storage, network calls or a default provider choice.
- **Outcome:** Users know what leaves their machine and can cancel before sending.
- **Done when:** Cancel keeps the draft and sends nothing. Provider changes start a new chat. Credentials are masked and never returned to fixtures, logs or trees.
- **Review:** Choose remote, compose, cancel, continue, then change provider with a prompt open.
- **Screens:** Provider setup, missing credential, disclosure and revoked grant.
- **Clip:** Disclosure Cancel, then fresh Send and Continue.
- **Perf:** `REST`; credential lookup is host time.
- **Test:** *Functional:* compare disclosed and submitted message. *Automated:* recording host; expect zero calls before Continue and no secret in output. *Manual:* `A11Y`; expect recipient and prior-turn notice before buttons.

<a name="ui-615"></a>

### UI-615: Choose calendar and GIF sources
Fixture · Needs: [UI-206](#ui-206) · Gate G4, G13 · Sources: [calendar access](../plugins/CALENDAR.md#choose-what-dwight-can-read), [GIF folder](../plugins/GIF-PICKER.md#find-and-keep-a-gif)

- **Scope:** Build approved setup for native calendars, local ICS files, remote feeds and a local GIF folder. Show each source's own permission, failure and removal.
- **Not here:** Reading sources, storing feed credentials or choosing an online GIF provider.
- **Outcome:** Users choose each source separately and know what Dwight will read.
- **Done when:** OS consent starts only from an explicit button. One grant never enables another source. Removing a source states what disappears.
- **Review:** Add a demo ICS file, decline native calendar access, add a GIF folder and remove both sources.
- **Screens:** No sources, each source type, denied access and removal.
- **Clip:** Decline native access while the local file stays enabled.
- **Perf:** `REST` after each change.
- **Test:** *Functional:* compare one intent with each choice. *Automated:* independent grant table; expect no implied source. *Manual:* `A11Y`; expect reason for access before the consent button.

<a name="ui-650"></a>

### UI-650: Connect forms to saved snippets and links
Host · Needs: [UI-250](#ui-250), [UI-602](#ui-602), [UI-603](#ui-603) · Gate G13 · External: Snippets, Quicklinks and plugin storage · Sources: [snippet acceptance](../plugins/SNIPPETS.md#acceptance-cases), [link acceptance](../plugins/QUICKLINKS.md#acceptance-cases)

- **Scope:** Connect saved definitions, metadata, validation, Copy, Paste and Open results. Keep drafts only in the active view.
- **Not here:** Storage design or new form controls.
- **Outcome:** Users can save definitions, restart and reuse them safely.
- **Done when:** Save failure preserves the old definition. Concurrent edits force review. Root matches appear only after opt-in. Each external action has one dispatch.
- **Review:** Save both demo items, restart, edit from another session and use each.
- **Screens:** Saved lists, conflicting edit and failed store.
- **Clip:** Create, restart, find and use a snippet and a Quicklink.
- **Perf:** [Snippet](../plugins/SNIPPETS.md#performance) and [Quicklink](../plugins/QUICKLINKS.md#performance) presentation targets; storage separately.
- **Test:** *Functional:* compare clipboard and browser-adapter values. *Automated:* concurrent edit; expect old approval rejected. *Manual:* `A11Y`, plus log inspection for private text.

<a name="ui-651"></a>

### UI-651: Connect the agenda and meeting widget
Host · Needs: [UI-151](#ui-151), [UI-605](#ui-605), [UI-615](#ui-615) · Gate G13 · External: Calendar service and consent · Sources: [calendar failures](../plugins/CALENDAR.md#failure-and-recovery), [acceptance](../plugins/CALENDAR.md#acceptance-cases)

- **Scope:** Connect agenda, detail, widget, source failures and Join or Copy results. Verify macOS permission transitions.
- **Not here:** Calendar writes, feed implementation or automatic consent prompts.
- **Outcome:** Users can join the displayed authorized event.
- **Done when:** Revocation removes events and details. One failed source leaves others. A changed link cannot open. Root typing discards late widget data.
- **Review:** Use a test calendar, two same-title events, one failed local feed and revocation during preview.
- **Screens:** Consent, partial failure and revoked agenda.
- **Clip:** Empty root to next meeting Join with a recording browser adapter.
- **Perf:** [Calendar targets](../plugins/CALENDAR.md#performance) with fixture data; EventKit separately.
- **Test:** *Functional:* compare joined event and URL. *Automated:* clock and revocation races; expect zero stale opens. *Manual:* `A11Y` with a real test calendar; expect no unexpected OS prompt.

<a name="ui-652"></a>

### UI-652: Connect clipboard capture
Host · Needs: [UI-250](#ui-250), [UI-611](#ui-611) · Gate G13 · External: clipboard observer, plugin and policy · Sources: [acceptance](../plugins/CLIPBOARD-HISTORY.md#acceptance-cases), [monitoring checks](../plugins/CLIPBOARD-HISTORY.md#performance)

- **Scope:** Connect entries and capture state. Exercise ordinary, excluded, confidential, paused and temporary Dwight writes on supported macOS versions.
- **Not here:** Claiming support where exclusions cannot be enforced, or Linux monitoring.
- **Outcome:** Users can recover eligible text while controlling what Dwight keeps.
- **Done when:** Only eligible entries appear. Session end, disable and revoke clear them. Paste does not add its own entry. Polling stops when capture stops.
- **Review:** Use synthetic copied text in ordinary and excluded test apps; repeat across pause and restart.
- **Screens:** Active, suspended and cleared states, with synthetic entries only.
- **Clip:** Copy ordinary and excluded text, find the ordinary entry, then revoke.
- **Perf:** Idle wakeups with capture off, active and paused; [history targets](../plugins/CLIPBOARD-HISTORY.md#performance).
- **Test:** *Functional:* compare entry list after each copy. *Automated:* observer fixtures; expect exclusions before retention. *Manual:* real macOS privacy prompts and VoiceOver; expect consent reason and exact state.

<a name="ui-653"></a>

### UI-653: Connect emoji and GIF output
Host · Needs: [UI-250](#ui-250), [UI-607](#ui-607), [UI-608](#ui-608), [UI-615](#ui-615) · Gate G13 · External: both plugins and media services · Sources: [emoji acceptance](../plugins/EMOJI-PICKER.md#acceptance-cases), [GIF acceptance](../plugins/GIF-PICKER.md#acceptance-cases)

- **Scope:** Connect local catalog, pins, media handles and exact output operations. Verify text and original GIF bytes separately.
- **Not here:** Online providers, link substitution or unsupported clipboard formats.
- **Outcome:** Users can copy the exact displayed character or original GIF.
- **Done when:** Character sequences and GIF bytes match their sources. Stale media never exports. Unsupported Paste leaves permitted Copy explicit.
- **Review:** Copy rocket, a tone variant and `wave.gif`; replace the file, then lose the Paste target.
- **Screens:** Successful receiving app, lost target and unsupported format.
- **Clip:** Find and paste rocket; find, preview and copy a local GIF.
- **Perf:** `STEP`, still preview target and peak media memory.
- **Test:** *Functional:* inspect clipboard bytes and receiver. *Automated:* stale handles and late acknowledgements; expect no write or replay. *Manual:* `A11Y`, missing emoji font and reduced motion.

<a name="ui-654"></a>

### UI-654: Connect AI chat
Host · Needs: [UI-151](#ui-151), [UI-613](#ui-613), [UI-614](#ui-614) · Gate G13 · External: chat service and credential store · Sources: [chat acceptance](../plugins/AI-CHAT.md#acceptance-cases), [performance](../plugins/AI-CHAT.md#performance)

- **Scope:** Connect send, stream, stop, retry, copy, provider and permission updates. Use a local recording provider for required tests.
- **Not here:** Choosing a provider, paid live tests or executing model text.
- **Outcome:** Users can hold one private conversation that ends when its view closes.
- **Done when:** One explicit Send causes one request. Stop remains available after revocation. Provider change, pop and dismissal clear old turns. Logs contain no messages.
- **Review:** Run the documented request, stop after three deltas, retry, revoke and reopen.
- **Screens:** Remote disclosure, stopped reply, revoked access and empty reopened chat.
- **Clip:** Recording-provider conversation from Send through Stop and Retry.
- **Perf:** [Chat presentation and Stop targets](../plugins/AI-CHAT.md#performance), with provider time separate.
- **Test:** *Functional:* compare submitted turns with the request. *Automated:* skipped delta and late first token; expect one complete snapshot and no late text. *Manual:* `A11Y`; inspect logs for demo message text and expect none.

### Linux desktops

<a name="ui-701"></a>

### UI-701: Support a normal Linux window
Linux · Needs: [UI-112](#ui-112) · Sources: [platform behavior](../../design/dwight-ui-design.md#7-platform-behavior), [minimum](../../design/dwight-ui-design.md#52-responsive-collapse)

- **Scope:** Add a decorated, square, opaque fallback with user-controlled position and size. Keep the `360 × 320` minimum and the same focus behavior.
- **Not here:** Global shortcuts, positioning claims or compositor detection by environment variable alone.
- **Outcome:** Dwight remains usable where an overlay is unavailable.
- **Done when:** Native move, resize and close work. There is no simulated shadow. Escape dismisses, and user size is respected.
- **Review:** Force `frame/window`, resize to the minimum, double text size and dismiss.
- **Screens:** Normal window on GNOME, KDE and X11 if available; label untested environments.
- **Clip:** Open, resize, type, navigate and dismiss.
- **Perf:** `FRAME` while resizing on each available backend.
- **Test:** *Functional:* compare all compact actions with the overlay. *Automated:* fallback selection using the opened connection; expect no reliance on `DISPLAY`. *Manual:* `A11Y` with Orca; expect native window name and focus.

<a name="ui-702"></a>

### UI-702: Open Dwight on Wayland
Linux · Needs: [UI-151](#ui-151), [UI-115](#ui-115), [UI-701](#ui-701) · Sources: [Wayland](../ARCHITECTURE.md#desktop-integrations), [shortcut setup](../PALETTE.md#opening-the-palette)

- **Scope:** Use the shortcut portal where present, show its granted binding, and use activation tokens. Support compositor-approved overlay or the normal window. Handle remap, denial and revocation.
- **Not here:** Paste, X11 grabs or repeated focus requests.
- **Outcome:** Wayland users can open Dwight through an approved shortcut or a manual command.
- **Done when:** Missing portal still allows manual launch. The UI never promises the requested binding if another was granted. Focus refusal does not loop.
- **Review:** Test granted, remapped, denied, revoked and missing portal states.
- **Screens:** Granted binding, missing portal guide and normal fallback.
- **Clip:** Approve a shortcut, open from another app, dismiss and use manual launch.
- **Perf:** `OPEN` only where input and presentation clocks are observable; otherwise unmeasured.
- **Test:** *Functional:* verify first characters and focus on every route. *Automated:* fake portal transitions; expect one registration. *Manual:* repeat with IME and Orca on the named compositor.

<a name="ui-703"></a>

### UI-703: Open Dwight on X11
Linux · Needs: [UI-151](#ui-151), [UI-115](#ui-115), [UI-701](#ui-701) · Sources: [X11](../ARCHITECTURE.md#desktop-integrations), [Linux qualification](../ROADMAP.md#qualification-by-capability)

- **Scope:** Register the shortcut on the active display, report conflicts, release it on exit and request activation through the window manager. Use a normal window when needed.
- **Not here:** Wayland support, Paste or bypassing the window manager.
- **Outcome:** X11 users can open and focus Dwight without leaving a stale shortcut behind.
- **Done when:** Conflict offers another binding or manual launch. Quit and crash recovery release the grab. Focus denial is reported once.
- **Review:** Create a conflict, change shortcut, open, quit, crash and restart.
- **Screens:** Conflict, accepted binding and fallback window.
- **Clip:** Open over an editor, type, dismiss and restart.
- **Perf:** `OPEN`, with unavailable presentation times marked unmeasured.
- **Test:** *Functional:* confirm focus after open and close. *Automated:* fake X11 conflict; expect no success message. *Manual:* repeat with an X11 IME and Orca; record the window manager.

<a name="ui-704"></a>

### UI-704: Add Linux tray and app icons
Linux · Needs: [UI-116](#ui-116), [UI-701](#ui-701) · Sources: [Linux assets](../../design/dwight-ui-design.md#7-platform-behavior), [login entry](../ARCHITECTURE.md#desktop-integrations)

- **Scope:** Add StatusNotifierItem support, symbolic tinting, app launcher entry, icon sizes and XDG login entry. Keep the launcher useful when no tray exists.
- **Not here:** Package repositories or compositor-specific extensions.
- **Outcome:** Linux users can find, open and quit Dwight without depending on a tray.
- **Done when:** Missing tray support is visible and harmless. Light and dark panels get a readable symbol. Login uses one app instance.
- **Review:** Install the entry, test tray present and absent, then toggle login.
- **Screens:** Launcher icon and light and dark trays; missing-tray help.
- **Clip:** Open from launcher, use tray, quit and reopen.
- **Perf:** `IDLE` with and without a tray host.
- **Test:** *Functional:* launch twice; expect one instance. *Automated:* desktop-entry validation and icon path checks; expect every declared size. *Manual:* keyboard and Orca through tray, where the desktop permits it.

<a name="ui-705"></a>

### UI-705: Copy and qualify Paste on Wayland
Linux · Needs: [UI-209](#ui-209), [UI-702](#ui-702) · External: core policy · Sources: [Linux limits](../ARCHITECTURE.md#desktop-integrations), [Paste](../PALETTE.md#focus-recovery-and-accessibility)

- **Scope:** Implement approved Copy and clipboard lifetime. Probe exact-target Paste independently and hide it when it cannot be verified.
- **Not here:** Guessing a target, enabling Paste from portal access or X11 behavior.
- **Outcome:** Users can copy reliably even when their compositor does not allow safe Paste.
- **Done when:** Copied text survives Dwight closing. Unsupported Paste gives explicit Copy only. Losing target support removes its hint.
- **Review:** Copy, close Dwight and paste manually; then run target-capable and target-unavailable adapters.
- **Screens:** Copy success, Paste unavailable and permission loss.
- **Clip:** Calculate, Copy, dismiss and paste manually into a test editor.
- **Perf:** Record clipboard acknowledgement separately; do not assign a new target.
- **Test:** *Functional:* compare received bytes. *Automated:* availability changes; expect no automatic Copy. *Manual:* run on each named compositor; expect no input to any other window.

<a name="ui-706"></a>

### UI-706: Copy and qualify Paste on X11
Linux · Needs: [UI-209](#ui-209), [UI-703](#ui-703) · External: core policy · Sources: [Linux limits](../ARCHITECTURE.md#desktop-integrations), [Paste](../PALETTE.md#focus-recovery-and-accessibility)

- **Scope:** Implement X11 selection ownership and explicit Copy. Enable Paste only after the exact window is restored and verified.
- **Not here:** Wayland code or assuming synthetic input succeeded.
- **Outcome:** X11 users keep copied text after dismissal and never paste into the wrong window.
- **Done when:** Selection remains available after the palette closes. Closed and same-titled targets are rejected. External clipboard changes survive temporary Paste.
- **Review:** Copy to two apps, close the source, close one of two same-titled targets and change clipboard during Paste.
- **Screens:** Success, lost target and uncertain result.
- **Clip:** Copy, dismiss and paste manually; then show a refused lost target.
- **Perf:** Record clipboard acknowledgement and target restoration separately.
- **Test:** *Functional:* compare received text and target ID. *Automated:* ownership and target races; expect zero wrong-window input. *Manual:* repeat with the named window manager and input method.

<a name="ui-707"></a>

### UI-707: Qualify GNOME Wayland
Linux · Needs: [UI-114](#ui-114), [UI-704](#ui-704), [UI-705](#ui-705) · Sources: [qualification](../PERFORMANCE.md#platform-qualification), [platform gate](../ROADMAP.md#qualification-by-capability)

- **Scope:** Record compact UI support on one named GNOME Wayland environment. Include portal, tray, IME, accessibility, display and normal-window results.
- **Not here:** KDE, X11, unfinished layouts or feature fixes.
- **Outcome:** GNOME users see tested support and manual alternatives, not a broad Linux claim.
- **Done when:** Every capability is supported, limited, unsupported or untested. Versions, architecture and failures are listed.
- **Review:** Repeat the common desktop script from a fresh login.
- **Screens:** Actual binding, window form, setup fallback and failures.
- **Clip:** Open, launch a test app, calculate, copy and return to an editor.
- **Perf:** Applicable shared targets on the named machine, with unobservable timings unmeasured.
- **Test:** *Functional:* complete the two primary flows. *Automated:* run the packaged build's desktop smoke script. *Manual:* Orca, real IME, 200% text and reduced motion; expect findings beside each capability.

<a name="ui-708"></a>

### UI-708: Qualify KDE Plasma Wayland
Linux · Needs: [UI-114](#ui-114), [UI-704](#ui-704), [UI-705](#ui-705) · Sources: [qualification](../PERFORMANCE.md#platform-qualification), [platform gate](../ROADMAP.md#qualification-by-capability)

- **Scope:** Repeat the common desktop script on one named KDE Plasma Wayland environment. Test portal remapping, panel icon and compositor focus separately from GNOME.
- **Not here:** Reusing GNOME results or adding desktop-specific fixes.
- **Outcome:** KDE users see an independent support statement.
- **Done when:** Each capability has its own result and manual alternative where needed.
- **Review:** Fresh login, remap shortcut, close and reopen, then run both primary flows.
- **Screens:** Actual binding, panel icon, window form and failures.
- **Clip:** Shortcut remap followed by app launch and calculation.
- **Perf:** Applicable shared targets on the named machine, separate from GNOME.
- **Test:** *Functional:* complete both flows. *Automated:* run the same packaged smoke script. *Manual:* Orca, real IME, 200% text and reduced motion; expect KDE-specific limits recorded.

<a name="ui-709"></a>

### UI-709: Qualify an X11 session
Linux · Needs: [UI-114](#ui-114), [UI-704](#ui-704), [UI-706](#ui-706) · Sources: [qualification](../PERFORMANCE.md#platform-qualification), [platform gate](../ROADMAP.md#qualification-by-capability)

- **Scope:** Test one named X11 desktop and window manager, including shortcut release, clipboard lifetime, focus, IME, tray and accessibility.
- **Not here:** XWayland as evidence, Wayland claims or feature fixes.
- **Outcome:** X11 users see support based on a real X11 session.
- **Done when:** The report confirms the opened connection is X11. Every capability has a result, including unavailable screen-reader cases.
- **Review:** Run both flows, close during clipboard ownership, crash and restart.
- **Screens:** Session details, shortcut, window form and failures.
- **Clip:** Open, launch, calculate, close and paste manually.
- **Perf:** Applicable shared targets on the named machine; unobservable timings unmeasured.
- **Test:** *Functional:* complete both flows and recovery. *Automated:* packaged smoke script; expect shortcut released after exit. *Manual:* Orca, real IME, 200% text and reduced motion; record exact limits.

## Requirement map

Use this table to find the work for a requirement. A review should fail if a spec changes here without its task changing too.

| Requirement | Source | Tasks |
|---|---|---|
| Signed prototype and scheduler evidence | [Mac checks](../ROADMAP.md#macos-launch-matrix) | [UI-009](#ui-009), [UI-010](#ui-010), [UI-153](#ui-153) |
| Real settings and secondary actions | [Settings](../CONFIGURATION.md#settings-and-local-data), [Reveal](../plugins/APP-LAUNCHER.md) | [UI-251](#ui-251), [UI-252](#ui-252) |
| Exact app launch and history | [Launch handoff](../plugins/APP-LAUNCHER.md#launch-handoff) | [UI-155](#ui-155), [UI-153](#ui-153) |
| Rune stays in `dwight-ui`; deterministic test host | [Client boundary](../PALETTE.md#native-desktop-client), [adapters](../ARCHITECTURE.md#shared-code-and-native-adapters) | [UI-001](#ui-001), [UI-002](#ui-002), [UI-003](#ui-003), [UI-151](#ui-151) |
| Color, contrast, type and text scale | [Tokens](../../design/dwight-ui-design.md#2-semantic-color-tokens), [type](../../design/dwight-ui-design.md#3-typography-and-text-scale) | [UI-004](#ui-004), [UI-005](#ui-005), [UI-008](#ui-008) |
| Matched characters, hover and smooth scrolling | [Gold text](../../design/dwight-ui-design.md#22-ink-accents--semantic-status), [hover](../../design/dwight-ui-design.md#41-highlight-and-focus) | [UI-105](#ui-105), [UI-111](#ui-111) |
| Keycaps, ivory rule and shortcut labels | [Hints](../../design/dwight-ui-design.md#43-footer-hints-and-the-ivory-rule), [platforms](../../design/dwight-ui-design.md#7-platform-behavior) | [UI-006](#ui-006), [UI-104](#ui-104), [UI-202](#ui-202) |
| Corners, rim, shadow and opaque fallback | [Geometry](../../design/dwight-ui-design.md#51-layout-sizes) | [UI-007](#ui-007), [UI-701](#ui-701) |
| Identity, About, menu and icons | [Identity](../../design/dwight-ui-design.md#11-app-identity--placement) | [UI-116](#ui-116), [UI-154](#ui-154), [UI-200](#ui-200), [UI-206](#ui-206), [UI-704](#ui-704) |
| Search editing, graphemes and IME | [Shortcuts](../PALETTE.md#keyboard-shortcuts) | [UI-101](#ui-101), [UI-601](#ui-601), [UI-612](#ui-612) |
| `Ctrl+J` / `Ctrl+K`, arrows, Tab and focus return | [Dispatch](../PALETTE.md#keyboard-shortcuts), [focus](../../design/dwight-ui-design.md#41-highlight-and-focus) | [UI-103](#ui-103), [UI-201](#ui-201), [UI-301](#ui-301), [UI-407](#ui-407) |
| Optional Vim, modes, grid and Miller movement | [Vim](../PALETTE.md#vim-navigation) | [UI-204](#ui-204), [UI-205](#ui-205), [UI-412](#ui-412), [UI-606](#ui-606) |
| Escape order, dismissal and fresh first frame | [Recovery](../PALETTE.md#focus-recovery-and-accessibility) | [UI-110](#ui-110), [UI-150](#ui-150), [UI-301](#ui-301) |
| Literal and variable routes | [Routing](../SEARCH.md#routing-a-query) | [UI-106](#ui-106), [UI-306](#ui-306), [UI-410](#ui-410), [UI-501](#ui-501), [UI-607](#ui-607) |
| Early Calculator guidance and exact answer | [Root behavior](../plugins/CALCULATOR.md#get-an-answer-in-root-search) | [UI-106](#ui-106), [UI-152](#ui-152), [UI-208](#ui-208) |
| Fresh Enter, stale result safety and optional pending Enter | [Activation](../PALETTE.md#fast-typing-and-activation) | [UI-107](#ui-107), [UI-108](#ui-108), [UI-203](#ui-203) |
| Loading, empty, timeout, denial and retry | [States](../../design/dwight-ui-design.md#61-palette-states) | [UI-109](#ui-109), [UI-306](#ui-306), [UI-410](#ui-410) |
| Shortcut conflict and manual opening | [Opening](../PALETTE.md#opening-the-palette) | [UI-115](#ui-115), [UI-150](#ui-150), [UI-154](#ui-154), [UI-702](#ui-702), [UI-703](#ui-703) |
| Action Panel, secondary actions and live grants | [Actions](../../design/dwight-ui-design.md#45-action-panel-and-confirmation) | [UI-201](#ui-201), [UI-202](#ui-202) |
| Cancel-first confirmation, delay, queue and expiry | [Confirmation](../PROTOCOL.md#action-validation-and-errors), [MCP](../MCP.md#authorization-and-confirmation) | [UI-210](#ui-210), [UI-504](#ui-504), [UI-506](#ui-506) |
| Navigation effects, requested views and brief messages | [Effects](../PROTOCOL.md#action-effects-and-navigation) | [UI-301](#ui-301), [UI-305](#ui-305) |
| Copy, verified Paste and unknown outcomes | [Recovery](../PALETTE.md#focus-recovery-and-accessibility) | [UI-152](#ui-152), [UI-209](#ui-209), [UI-250](#ui-250), [UI-705](#ui-705), [UI-706](#ui-706) |
| Compact, List, Preview, Miller and Grid | [Layouts](../PALETTE.md#layouts) | [UI-102](#ui-102), [UI-302](#ui-302), [UI-401](#ui-401), [UI-411](#ui-411), [UI-606](#ui-606) |
| Layout choice, save and transition | [Resolution](../PALETTE.md#layout-resolution) | [UI-304](#ui-304), [UI-451](#ui-451) |
| Position, breakpoints and minimum size | [Collapse](../../design/dwight-ui-design.md#52-responsive-collapse) | [UI-112](#ui-112), [UI-302](#ui-302), [UI-401](#ui-401), [UI-407](#ui-407), [UI-411](#ui-411), [UI-606](#ui-606), [UI-701](#ui-701) |
| Motion, reduced motion and no highlight animation | [Motion](../../design/dwight-ui-design.md#8-rendering-motion-and-verification) | [UI-006](#ui-006), [UI-008](#ui-008), [UI-103](#ui-103), [UI-113](#ui-113), [UI-304](#ui-304), [UI-608](#ui-608) |
| Screen readers, names, values and announcements | [Accessibility](../PALETTE.md#focus-recovery-and-accessibility) | [UI-114](#ui-114), [UI-153](#ui-153), [UI-451](#ui-451), [UI-707](#ui-707), [UI-708](#ui-708), [UI-709](#ui-709) |
| Settings, live reload and Vim choice | [Configuration](../CONFIGURATION.md#settings-and-local-data) | [UI-200](#ui-200), [UI-206](#ui-206), [UI-207](#ui-207) |
| Command rows, plugin trust and Hello | [Host requirements](../PLUGINS.md#host-requirements), [Hello](../plugins/HELLO.md) | [UI-306](#ui-306), [UI-307](#ui-307), [UI-350](#ui-350) |
| Filters, sections, accessories and paging | [View model](../PLUGINS.md#view-model) | [UI-302](#ui-302), [UI-303](#ui-303), [UI-408](#ui-408), [UI-409](#ui-409) |
| Lazy previews, code, media, Markdown and metadata | [Preview](../PALETTE.md#preview), [files](../plugins/FILE-SEARCH.md#inspect-a-match) | [UI-402](#ui-402), [UI-403](#ui-403), [UI-404](#ui-404), [UI-405](#ui-405), [UI-406](#ui-406) |
| File Search and tool states | [File Search](../plugins/FILE-SEARCH.md) | [UI-154](#ui-154), [UI-410](#ui-410), [UI-413](#ui-413), [UI-419](#ui-419), [UI-453](#ui-453), [UI-454](#ui-454), [UI-455](#ui-455), [UI-456](#ui-456), [UI-450](#ui-450), [UI-452](#ui-452) |
| File Manager tabs, marks, plans and reports | [File Manager](../plugins/FILE-MANAGER.md) | [UI-412](#ui-412), [UI-414](#ui-414), [UI-415](#ui-415), [UI-416](#ui-416), [UI-417](#ui-417) |
| App detail, duplicate apps and process actions | [App Launcher](../plugins/APP-LAUNCHER.md) | [UI-102](#ui-102), [UI-202](#ui-202), [UI-418](#ui-418) |
| Calculator history and breakdown | [Review](../plugins/CALCULATOR.md#review-a-calculation) | [UI-309](#ui-309), [UI-418](#ui-418) |
| System settings, sliders, devices and power | [System Commands](../plugins/SYSTEM-COMMANDS.md) | [UI-501](#ui-501), [UI-502](#ui-502), [UI-503](#ui-503), [UI-504](#ui-504), [UI-550](#ui-550) |
| Window placement and restore | [Window Management](../plugins/WINDOW-MANAGEMENT.md) | [UI-505](#ui-505), [UI-508](#ui-508), [UI-550](#ui-550) |
| MCP grants, headless consent and external prompts | [Access](../MCP.md), [consent](../CONFIGURATION.md#headless-consent) | [UI-506](#ui-506), [UI-507](#ui-507) |
| Calendar agenda and root widget | [Calendar](../plugins/CALENDAR.md) | [UI-604](#ui-604), [UI-605](#ui-605), [UI-615](#ui-615), [UI-651](#ui-651) |
| Emoji, variants and pins | [Emoji](../plugins/EMOJI-PICKER.md) | [UI-607](#ui-607), [UI-653](#ui-653) |
| Local and optional online GIFs | [GIF Picker](../plugins/GIF-PICKER.md) | [UI-608](#ui-608), [UI-609](#ui-609), [UI-615](#ui-615), [UI-653](#ui-653) |
| Clipboard consent and history | [Clipboard](../plugins/CLIPBOARD-HISTORY.md) | [UI-610](#ui-610), [UI-611](#ui-611), [UI-652](#ui-652) |
| Snippet and Quicklink forms | [Snippets](../plugins/SNIPPETS.md), [Quicklinks](../plugins/QUICKLINKS.md) | [UI-601](#ui-601), [UI-602](#ui-602), [UI-603](#ui-603), [UI-650](#ui-650) |
| Chat, streaming and provider disclosure | [AI Chat](../plugins/AI-CHAT.md) | [UI-612](#ui-612), [UI-613](#ui-613), [UI-614](#ui-614), [UI-654](#ui-654) |
| Latency, load and idle measurements | [Performance](../PERFORMANCE.md) | [UI-009](#ui-009), [UI-153](#ui-153), [UI-450](#ui-450), [UI-451](#ui-451) |
| GNOME Wayland, KDE Wayland and X11 | [Qualification](../PERFORMANCE.md#platform-qualification) | [UI-702](#ui-702), [UI-703](#ui-703), [UI-705](#ui-705), [UI-706](#ui-706), [UI-707](#ui-707), [UI-708](#ui-708), [UI-709](#ui-709) |

## What not to copy from the preview

[The HTML preview](../../design/dwight-ui-preview.html) is a visual reference, not a product contract. The current file already shows exclusive routing, although the design document and docs index still say it predates it.

| Preview behavior | Product treatment |
|---|---|
| Toolbar for theme, contrast, text, width, keys, Vim and motion; example-query chips; size labels; swatches and guide cards; “Reopen” dialog; simulated success messages | Review tools only. Use scenes and fixtures. |
| JavaScript matching, arithmetic, routing and syntax coloring | Never port into the UI |
| `Alt+Enter` opens Quick Preview from search or Actions | Needs approval (G7). Use `Space` with results focused. |
| `Home` / `End` jump through results | Needs approval (G7). Keep normal text editing in search. |
| `Ctrl+J` / `Ctrl+K` change files inside a focused preview; Vim and Page keys scroll it | Needs approval (G7). Results keep their documented keys. |
| `Mod+[` first closes Quick Preview | Needs approval (G7). The documented action pops the view. |
| Ivory `↵ / →` combined hint; clickable next-layout hint | Needs approval (G7). Only `↵` is ivory; hints stay non-interactive. |
| Prefix tips with More and Less; Edit search, all-name search and content-search suggestions after a miss | Needs approval (G8). Show only host-supplied choices. |
| No match mark on category results | Mark only ranges supplied by the host |
| Resize delays and minimum heights | Needs approval (G11) |
| Hero font reduction, digit grouping and extra height | Needs approval (G10). Exact copied text wins. |
| `12 / 16` headings and drawn row icons | Needs approval (G9). Use the design document. |
| All, Folders and Content as file filters | Use the File Search set and a separate content toggle |
| Runnable fallback in Modal Normal with no matches | The design says `Enter` does nothing there; keep that until the specs agree |
| Double-click runs a result | Needs approval (G6) |

## Keep this backlog current

- Update the task, its dependency and the requirement map in the same PR as a spec change.
- When a gate closes, record the decision and source in its row, then revise affected tasks.
- Mark a task done by linking its merged PR beside the title. Keep evidence in the PR.
- Recheck links, task references and dependency cycles whenever this file changes.
