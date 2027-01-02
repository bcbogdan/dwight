# Core, palette UI and App Launcher: PR stack

[Dwight docs](../README.md) · [Overview](#stack-overview) · [Shared rules](#shared-rules) · [Task cards](#task-cards) · [Coverage](#coverage) · [Decisions](#decisions-and-gaps) · Planned

Thirty-four PRs take this repository from specifications to a signed macOS launcher: press `⌘ Space`, type `term`, press `Enter` and Terminal opens. Each PR leaves `main` building, tested and safe to stop at.

- **In scope:** the shared core logic that launcher needs, the macOS palette, and [App Launcher](../plugin-app-launcher.md) discovery, launch, Reveal and running status.
- **Out of scope:** File Search, Calculator, CLI, MCP, native plugins and everything else under [Deferred](#deferred). This is narrower than the [roadmap objective](../roadmap.md#current-objective), which also includes File Search.

**First usable launcher:** [LAUNCH-17](#launch-17). **Distribution decision:** [LAUNCH-31](#launch-31). Only approval to start blocks the whole stack. [Later prerequisites](#blocking) concern signing, shortcut storage and access to 60 Hz and 120 Hz displays.

## Stack overview

**Base** is the branch a PR targets. **Also needs** lists prerequisites on other branches; they must be merged to `main`, and the base rebased onto them, before the PR opens.

| # | PR title | Base | Also needs | What a reviewer can verify |
|---|---|---|---|---|
| [01](#launch-01) | Create the Cargo workspace and portable checks | `main` | – | A clean clone builds and tests on macOS and Linux. CI rejects forbidden dependencies. |
| [02](#launch-02) | Add dwight-ui with reproducible scenes | 01 | – | One command renders a scene to PNG, tree and video. A one-pixel change fails. |
| [03](#launch-03) | Apply Dwight's themes, type and window frame | 02 | – | The empty palette matches the design in four appearances and passes contrast tests. |
| [04](#launch-04) | Open a non-activating overlay from a global shortcut | 02 | – | The overlay opens over a full-screen app, accepts typing and returns focus on `Escape`. |
| [05](#launch-05) | Define the SDK contract and command registry | 01 | – | A publisher registers, bad declarations are rejected and re-enabling retires old handles. |
| [06](#launch-06) | Publish and withdraw catalog sources atomically | 05 | – | Readers see the old or the complete new catalog, never a mix. |
| [07](#launch-07) | Match and rank catalog rows | 06 | – | `term` ranks reproducibly across 500 rows and agrees with exhaustive ranking. |
| [07A](#launch-07a) | Offload large catalogs to a bounded worker | 07 | – | Inline and worker results agree. Superseded work stops between batches. |
| [08](#launch-08) | Answer queries through a palette session | 07A | – | Superseded requests and withdrawn rows never publish. |
| [09](#launch-09) | Commit each selected action at most once | 08 | – | Every race between `Enter` and an edit gives one launch or none. |
| [10](#launch-10) | Discover installed macOS apps | 05 | – | Synthetic app folders list with stable IDs. Changes arrive as coalesced events. |
| [11](#launch-11) | Publish installed apps from App Launcher | 06 | – | Installing during a scan never exposes a partial list. |
| [12](#launch-12) | Launch the exact app installation on macOS | 10 | – | Of two apps sharing a bundle ID, only the chosen copy opens. |
| [13](#launch-13) | Show matching apps while typing | 08 | 03 | Typing `term` in a demo window shows Terminal with matched letters marked. |
| [14](#launch-14) | Move through results by keyboard and pointer | 13 | – | Arrows, `Ctrl+J/K`, `Tab`, `Escape`, scroll and click work without losing the caret. |
| [15](#launch-15) | Explain indexing, misses and failed scans | 14 | – | Each state says what happened and offers the correct recovery. |
| [16](#launch-16) | Launch the displayed app with Enter | 14 | 09 | `Enter` runs only what was on screen, once. Footer hints match. |
| [17](#launch-17) | Launch real apps from the resident palette | 16 | 04, 11, 12, 15 | Shortcut, type, `Enter`: a real app opens and the palette closes. |
| [18](#launch-18) | Keep Dwight in the menu bar and report late failures | 17 | – | Open and Quit work. A late launch failure appears without reopening the palette. |
| [19](#launch-19) | Package signed development and release apps | 18 | – | Both bundles verify, start and use separate identities. |
| [19A](#launch-19a) | Reopen the resident app on a second launch | 19 | – | Launching twice keeps one process. After a crash the next launch works. |
| [19B](#launch-19b) | Offer Launch at Login in the menu bar | 19 | – | The setting survives logout and reflects macOS approval. |
| [20](#launch-20) | Reveal the selected app with Shift+Enter | 17 | – | Finder selects the chosen copy. Nothing launches. |
| [21](#launch-21) | Open the Action Panel | 20 | – | `⌘.` lists Open and Reveal for the highlighted app and restores focus on close. |
| [22](#launch-22) | Show which apps are running | 17 | – | Dots change in place. Order, highlight and bindings do not. |
| [23](#launch-23) | Rank apps by confirmed launches | 09 | – | One confirmed launch adds the specified bonus. Submission alone adds none. |
| [24](#launch-24) | Remember launch history across restarts | 18 | 23 | Learned order returns after a restart. A corrupt file is left untouched. |
| [25](#launch-25) | Load settings and apply changes live | 18 | – | Saving `config.toml` changes the theme or hides app results at once. |
| [26](#launch-26) | Turn learning off and clear launch history | 24 | 25 | Cleared history never returns, even with a write in flight. |
| [27](#launch-27) | Guide shortcut setup and conflicts | 25 | – | A Spotlight conflict is detected, explained and recoverable. |
| [28](#launch-28) | Add optional Vim navigation | 25 | 21 | Both Vim modes work and never leak keys into the query. |
| [29](#launch-29) | Fit the palette to any display and text size | 21 | – | The palette stays usable at 200% text, on narrow displays and after a display is removed. |
| [30](#launch-30) | Measure input through presentation | 17 | – | One command reports latency per edit with sample counts and failures. |
| [31](#launch-31) | Qualify the signed macOS launcher | `main` | 19A, 19B, 22, 26, 27, 28, 29, 30 | A published report covers the launch matrix and performance targets. |

Solid arrows are bases, dotted arrows are merged prerequisites.

```mermaid
flowchart TD
    L01[01 Workspace] --> L02[02 Scenes]
    L02 --> L03[03 Theme]
    L02 --> L04[04 Overlay]
    L01 --> L05[05 SDK and registry]
    L05 --> L06[06 Catalog]
    L06 --> L07[07 Ranking]
    L07 --> L07A[07A Worker]
    L07A --> L08[08 Session]
    L08 --> L09[09 Commit]
    L05 --> L10[10 Discovery]
    L06 --> L11[11 Publisher]
    L10 --> L12[12 Launch]
    L08 --> L13[13 Rows]
    L03 -.-> L13
    L13 --> L14[14 Navigate]
    L14 --> L15[15 States]
    L14 --> L16[16 Enter]
    L09 -.-> L16
    L16 --> L17[17 Real launcher]
    L04 -.-> L17
    L11 -.-> L17
    L12 -.-> L17
    L15 -.-> L17
    L17 --> L18[18 Menu bar]
    L18 --> L19[19 Package]
    L19 --> L19A[19A Reopen]
    L19 --> L19B[19B Login]
    L17 --> L20[20 Reveal]
    L20 --> L21[21 Action Panel]
    L17 --> L22[22 Running]
    L09 --> L23[23 Frecency]
    L18 --> L24[24 Persist]
    L23 -.-> L24
    L18 --> L25[25 Settings]
    L24 --> L26[26 Clear]
    L25 -.-> L26
    L25 --> L27[27 Shortcut]
    L25 --> L28[28 Vim]
    L21 -.-> L28
    L21 --> L29[29 Fit]
    L17 --> L30[30 Measure]
    L19A -.-> L31[31 Qualify]
    L19B -.-> L31
    L22 -.-> L31
    L26 -.-> L31
    L27 -.-> L31
    L28 -.-> L31
    L29 -.-> L31
    L30 -.-> L31
```

### Parallel work

| After | Can proceed independently |
|---|---|
| 01 | UI foundation (02, then 03 and 04) and SDK (05) |
| 05 | Core (06 to 09) and macOS discovery and launch (10, 12) |
| 06 | App Launcher plugin (11), against fake adapters |
| 09 | Frecency (23), headless |
| 14 | States (15) and activation (16) |
| 17 | Menu bar (18), Reveal (20), running status (22) and measurement (30) |
| 18 | Packaging (19), persistence (24, once 23 lands) and settings (25) |
| 19 | Reopen (19A) and Launch at Login (19B) |
| 21, 25 | Fit (29) after 21; shortcut setup (27) after 25 |

Start [LAUNCH-04](#launch-04) early. It tests the riskiest platform assumptions, and a failure there changes the window design.

### Safety at each step

Nothing is distributed before [LAUNCH-31](#launch-31), so `main` can hold an incomplete launcher. Development builds use [separate settings, data and locks](../configuration.md#development-builds) from their first write. There are no released users, stored data or external API consumers to migrate. Two formats need care once 31 ships because changing them loses ranking history: [`AppId` derivation](../plugin-app-launcher.md#macos-catalog) (10) and the [SQLite schema](../core.md#schema) (24).

## Shared rules

**Branches.** One task, one branch, one PR: `launch-13-search-rows`. Target the base in the table. Link prerequisites in the [PR body](#pr-body-template) and show only this task's diff. After the base merges, retarget to `main` and repeat the checks. If a task grows beyond one sitting of review, split it and give each part an unused ID.

**Code.** Follow the [workspace layout](../architecture.md#cargo-workspace). Only `dwight-ui` links Rune. Pass time through an injected clock. Hold no lock across I/O, an `await` or an OS call. Add a type, field or variant with its first user.

**Docs.** When a PR settles a [decision](#decisions-and-gaps), update the spec that [owns the rule](../README.md#where-each-rule-lives) in the same PR.

### Checks

`STD` means all of these pass locally and in CI:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
scripts/check-boundaries.sh   # added by LAUNCH-01
```

Tasks descended from LAUNCH-02 also compare affected scenes, as part of `cargo test -p dwight-ui`. Every UI task is completed by keyboard alone and checked at 200% text, in High Contrast and with reduced motion, once [LAUNCH-03](#launch-03) supplies them.

### Fixtures

| Name | Added by | Contents |
|---|---|---|
| `demo` | 05 | Terminal, TextEdit, System Settings, Café Notes and two copies of Demo Editor, in `/Applications` and `~/Applications`. Fixed IDs, versions and clock. |
| Fake adapters | 05 | Recording versions of each OS trait that can delay, reorder, fail or drop replies. Each OS trait brings its fake. |
| `catalog-500`, `catalog-2000` | 07 | Generated rows with broad matches, long titles, accents and non-Latin scripts |
| `catalog-4000` | 07A | Same generator above the initial inline threshold; include late high-scoring matches |
| `make-app-fixtures.sh` | 10 | Builds disposable `.app` folders, including duplicates, symlinks, nested helpers and background-only bundles |
| Runnable stub | 12 | An app that records its bundle path and launch count in the fixture folder. It can be built under any fixture name, such as Demo Editor or TextEdit. A `broken` variant passes Dwight's check but fails to start. |

Shared fakes and `demo` live behind a `testing` feature of `dwight-sdk` that release builds never enable. Development builds accept two overrides, ignored by release builds: `DWIGHT_DEMO=1` (from 13) uses the demo catalog with simulated effects, and `DWIGHT_APP_ROOTS=<dir>` (from 10) replaces the real app folders.

### Evidence

This is a public repository. Record synthetic data only, never a personal app list, path, notification or window. Use `DWIGHT_APP_ROOTS` or a clean macOS test account on a real desktop.

- **Capture from the running app** and attach files to the PR. For every changed screen show before and after against the immediate base at identical settings, including all affected widths and text sizes. Record a short clip of the specified flow. Label both commits, OS, route, scale, fixture and replay steps. If capture is blocked, state in the PR what is missing and why.
- **Default viewport:** `compact`, 680 × 440 logical pixels maximum, at 2×, on a neutral background. Cards name exceptions.
- **Default appearances** once LAUNCH-03 is available: Obsidian, Paper and both High-Contrast variants at 100%, and Obsidian at 200% text. Cards list the states to capture in them.
- **Scenes** are named `group/state`. The flags below exist in Rune at the [pinned revision](../roadmap.md#workspace). Scene names are defined by the task that adds them.

```sh
cargo run --locked -p dwight-ui -- --scene search/results --snap out.png --tree out.json --settle
cargo run --locked -p dwight-ui --features keys-overlay -- --scene search/empty --script apps/dwight-ui/scenes/term.json --video out.mp4 --keys
```

- **Headless video** is enough for behavior inside the palette. Use a **real screen recording** for shortcuts, focus, Spaces, Finder, the menu bar, real IME and VoiceOver. The cards say which.
- **All PRs:** include the review template's diagram, reproducible checks and relevant measurements. For headless tasks, attach the named trace or test output, including one failure case, plus a terminal screenshot and short replay of the manual check. Mark unavailable measurements explicitly.

### PR body template

````markdown
## Summary
**Task:** <task ID> · **Base:** `branch` (PR #___) · **Next in stack:** <task ID>
**Prerequisites:** <links to other required PRs>

Why this matters to the user, in one or two sentences.

```mermaid
flowchart LR
    Press[Enter on displayed app] --> Intent[Send selection handle]
    Intent --> Reply[Launch submitted]
    Reply --> Close[Dismiss matching view]
```

## Evidence
| Scene | Before | After |
|---|---|---|
| `group/state` | image or “new” | image |

**Recording:** link, replay steps and what to watch for.

## Tests
| Environment | What I did | Expected | Actual |
|---|---|---|---|
| OS, display, scale, build | Exact command or steps | | |

**Accessibility:** keyboard, screen reader, 200% text, High Contrast, reduced motion. State which were run.
**Performance:** machine, build, workload, sample count, median, P95, missed frames, base comparison. Otherwise “not measured” and why.

## Limits
Fixture-only behavior, missing evidence and why, untested platforms and follow-up task IDs.

## Risk and rollback
What could regress, how to detect it and how to revert this step safely.
````

## Task cards

### Foundation

<a name="launch-01"></a>

#### LAUNCH-01: Create the Cargo workspace and portable checks

**Base:** `main` · **Also needs:** – · Blocked by [D1](#d1)

- **Outcome:** Anyone can clone, build and test Dwight on macOS or Linux. It comes first because every later PR relies on its checks.
- **Specs:** [workspace](../architecture.md#cargo-workspace), [pins](../roadmap.md#workspace), [canonical IDs](../core.md#identities)
- **Scope:** Workspace manifest, lockfile, Rust `1.99.1`, macOS and Linux CI. Add `dwight-sdk` with validated `PluginId`, `CommandId` and `ActionName`, and an otherwise empty `dwight-core` that uses them. Add `scripts/check-boundaries.sh`, which fails if `dwight-core` or `dwight-sdk` depends on Rune, `dwight-os` or a plugin.
- **Not here:** Rune (02), other SDK types (05), signing (19). Create other crates with their first code.
- **Accept:**
  - A fresh clone passes `STD` on both systems with `--locked`.
  - `@builtin/app-launcher:open:launch` parses and prints unchanged. Empty segments and extra colons are rejected.
  - Adding Rune to `dwight-core` on a scratch branch fails CI with a message naming the dependency.
- **Verify:** Run `STD`. Manually: clone to a new folder, run `STD`, add a Clippy warning and then a forbidden dependency. Each fails its own check.
- **Review focus:** ID grammar, which later grants and stored history use. CI that fails for the right reason.
- **Evidence:** CI links for both systems, and the two deliberate failures.

<a name="launch-02"></a>

#### LAUNCH-02: Add dwight-ui with reproducible scenes

**Base:** [LAUNCH-01](#launch-01) · **Also needs:** –

- **Outcome:** Every later screenshot and recording can be reproduced with one command. It comes before visual work so that work is reviewable.
- **Specs:** [headless verification](../ui.md#native-desktop-client), [headless comparisons](../performance.md#headless-comparisons-and-desktop-checks), [pins](../roadmap.md#workspace)
- **Scope:** Add `apps/dwight-ui` with Rune pinned to the roadmap revision. Open a plain development window holding one text field. Register scene `shell/field`. Compare images and element trees in `cargo test`, save expected, actual and difference on failure, and document how to update references. Forward Rune's `keys-overlay` feature for recordings.
- **Not here:** Tokens and fonts (03), overlay window (04), results (13). Image comparison across operating systems: compare images on one named CI image, trees on both systems.
- **Accept:**
  - Two runs of a scene produce identical trees and images.
  - Changing one pixel fails and writes three images.
  - `check-boundaries.sh` now also proves only `dwight-ui` depends on Rune.
- **Verify:** `STD`. Manually: run both commands under [Evidence](#evidence) with `shell/field`, then follow the update guide from scratch. Expect a PNG, tree and video, and no undocumented step.
- **Review focus:** Determinism (clock, fonts, locale, scale). Whether the CI macOS image renders Rune at all; if not, say so and name the substitute.
- **Evidence:**
  - *Screenshots:* `shell/field`; the expected, actual and difference images from the deliberate failure. All new, so no before view.
  - *Recording:* start with an empty field, type `term`, end with `term` and the caret visible. Viewport 680 × 440, no seed data, script `term.json`.

<a name="launch-03"></a>

#### LAUNCH-03: Apply Dwight's themes, type and window frame

**Base:** [LAUNCH-02](#launch-02) · **Also needs:** –

- **Outcome:** The empty palette looks like Dwight in every supported appearance. Later screens use tokens instead of inventing values.
- **Specs:** [color](../../design/dwight-ui-design.md#2-semantic-color-tokens), [contrast pairs](../../design/dwight-ui-design.md#25-contrast-pairs), [High Contrast](../../design/dwight-ui-design.md#26-high-contrast-overrides), [type and scale](../../design/dwight-ui-design.md#3-typography-and-text-scale), [sizes](../../design/dwight-ui-design.md#51-layout-sizes)
- **Scope:** Tokens for Obsidian, Paper and both high-contrast themes, following the OS appearance live. Inter and JetBrains Mono with their licenses, and vector modifier glyphs. Text scale from 100 to 200%. Header, search field, footer and window edge, including an active caret and underline.
- **Not here:** Keycaps (16), syntax colors, layouts other than `compact`, `theme` override (25), window fitting (29).
- **Accept:**
  - `cargo test -p dwight-ui wcag_aa_contrast` checks every §2.5 pair this scope uses, in all four themes, without rounding.
  - Fonts load from the bundle; removing a system font changes no scene.
  - At 200%, text, icon and bar sizes scale; spacing and radii do not.
- **Verify:** `STD`. Manually: open the development window, switch macOS between Light and Dark, then turn on Increase Contrast. The palette follows without a restart.
- **Review focus:** Token names and values against the design tables. No color literals outside the token module.
- **Evidence:**
  - *Screenshots:* `shell/empty` in all four themes at 100%, and Obsidian and Paper at 200%. Before: `shell/field`.
  - *Recording:* real window; start in Dark, switch to Light, then to Increase Contrast, ending on High-Contrast Light. No seed data.

<a name="launch-04"></a>

#### LAUNCH-04: Open a non-activating overlay from a global shortcut

**Base:** [LAUNCH-02](#launch-02) · **Also needs:** –

- **Outcome:** Proves on a real Mac that Rune can open instantly over another app, take typing and give focus back. It is early and separate because failure would change the design, and it needs no core or theme.
- **Specs:** [opening](../architecture.md#opening-the-palette), [focus and placement](../ui.md#focus-recovery-and-accessibility), [fixed surface](../ui.md#layouts), [placement formula](../../design/dwight-ui-design.md#52-responsive-collapse)
- **Scope:** A prewarmed, hidden overlay toggled by a global shortcut, on the pointer's display at the specified position. Fixed maximum-size surface with a drawn panel whose height can change. Clicks outside the panel pass through. Dismiss on `Escape`, toggle or external focus loss. Resolve [D5](#d5) and [D6](#d6).
- **Not here:** Conflict guidance (27), configurable shortcut (25), display removal and text-scaled width (29), search (13).
- **Accept:**
  - With TextEdit focused, the shortcut shows the overlay and four immediate keystrokes arrive once. `Escape` returns typing to TextEdit without Dwight inspecting its window.
  - It opens above a full-screen app on the same Space.
  - Switching between one and eight placeholder rows moves only the panel edge. No window resize or surface reallocation occurs.
  - A click just below the panel reaches the app underneath. Hidden, the overlay draws zero frames for 60 seconds.
- **Verify:** `STD`; unit-test the placement formula. Manually, on a real Mac: run the cases above in a window, in a full-screen Space and on a second display, then repeat typing with a Japanese IME and confirm the composition window is placed correctly.
- **Review focus:** Window type and Space behavior, key focus without activation, shadow clipping. Record any Rune workaround.
- **Evidence:**
  - *Screenshots:* real desktop; overlay over a window, over a full-screen app, and with one and eight placeholder rows. New surface, no before view.
  - *Recording:* real desktop; start typing in TextEdit, press the shortcut, type `term`, press `Escape`, continue typing in TextEdit. Then click through the transparent area. Scene data: placeholder rows.

### Core

<a name="launch-05"></a>

#### LAUNCH-05: Define the SDK contract and command registry

**Base:** [LAUNCH-01](#launch-01) · **Also needs:** –

- **Outcome:** One contract lets the core, plugin, OS adapters and UI be built in parallel. Reviewable now through a fake publisher.
- **Specs:** [data boundaries](../core.md#data-boundaries), [registration](../core.md#command-registration), [SDK rules](../plugins.md#command-registration), [host operations](../plugins.md#typed-host-operations)
- **Scope:** Publisher registration, declared actions and capabilities, `Row`, typed errors used in this stack, and traits with value types for listing, watching and launching apps ([D7](#d7)). A registry that validates declarations, applies host grants and retires a registration on disable. Add the `testing` feature with `demo`, the clock and fakes.
- **Not here:** Query handlers, prefixes, views, `Answer`, `Message`, previews and confirmation, which [arrive with their consumers](#deferred). Publication (06). Reveal and status traits (20, 22).
- **Accept:**
  - Registering App Launcher's `open` publisher succeeds and adds no searchable command title.
  - Duplicate IDs, unknown capabilities, undeclared actions and external claims to `@builtin/` or `@core/` are rejected as a unit.
  - Disabling then re-enabling yields a fresh handle. The old one is refused permanently.
- **Verify:** `STD`. Manually: read the types beside the specs and run `cargo doc -p dwight-sdk --no-deps`. Every public type names a task in this stack that uses it, and none exposes a native locator.
- **Review focus:** This is the contract everything else compiles against. Check trait ownership, retirement semantics and absence of speculative fields.
- **Evidence:** Diagram of crate dependencies. Output of the rejection and re-enable tests.

<a name="launch-06"></a>

#### LAUNCH-06: Publish and withdraw catalog sources atomically

**Base:** [LAUNCH-05](#launch-05) · **Also needs:** –

- **Outcome:** A source can replace its rows while others read, with no partial state. Ranking and the plugin both need it.
- **Specs:** [app catalog](../core.md#app-catalog), [validation](../plugins.md#view-model), [changed meaning](../core.md#when-a-row-changes-meaning), [core tests](../core.md#testing) 7 and 13
- **Scope:** Source-scoped `PublishCatalog`, whole-batch validation and limits ([D14](#d14)), off-thread preparation with one build and one pending replacement per source, atomic swap, and withdrawal on disable or lost read access. Track indexing, ready-empty and failed-first-load separately. Add a coalesced refresh request from the core to a source ([D8](#d8)).
- **Not here:** Matching (07), session reactions (08), scanning (11), running status (22).
- **Accept:**
  - Concurrent readers always see the old or the complete new snapshot, including during an invalid or retired batch.
  - A failed refresh keeps the last permitted rows.
  - Two publishers can use the same item ID. Disabling one leaves the other's row.
  - Revoking `os:apps:read` removes rows at once. Revoking only `os:apps:launch` leaves them.
- **Verify:** `STD`, including randomized publication order with a fixed seed. Manually: run the printed trace for publish, replace, disable and late publish. Generations rise and the late batch is refused.
- **Review focus:** The handoff that rechecks registration, grants and freshness. Memory held by old snapshots.
- **Evidence:** That trace, and peak queued replacements during a burst.

<a name="launch-07"></a>

#### LAUNCH-07: Match and rank catalog rows

**Base:** [LAUNCH-06](#launch-06) · **Also needs:** –

- **Outcome:** Queries return the right apps in a stable order. Separate from sessions so relevance can be judged alone.
- **Specs:** [ranking](../search.md#ranking-and-fallback-actions), [matching rules](../search.md#matching-a-large-catalog), [matching tests](../search.md#matching-and-ranking), [target](../search.md#performance)
- **Scope:** `nucleo-matcher` over titles and keywords with data encoded at publication, one reused matcher, every permitted row scored, top 50 returned and match ranges for those only. Sort by score, then normalized title, subtitle and key.
- **Not here:** History bonus (23), alias priority ([D10](#d10)) and scheduling (07A).
- **Accept:**
  - `term` ranks Terminal first in `demo`. `cafe` finds Café Notes.
  - Results equal exhaustive ranking on `catalog-500` and `catalog-2000`, including ties. Repeating gives the same order.
  - Revoked sources and fields are excluded before scoring.
- **Verify:** `STD`; run the added ranking benchmark on `catalog-500` and `catalog-2000`, labelled preliminary below 1,000 iterations. Manually: run the added `rank` example with `te`, `demo` and `zzz` on `demo`. Expect a readable score list, two Demo Editor rows ordered by location, and nothing.
- **Review focus:** Tie-breaking, normalization and per-query allocation. Scoring that skips candidates is a defect.
- **Evidence:** Score lists for the three queries, and the benchmark beside the [5 ms target](../search.md#performance).

<a name="launch-07a"></a>

#### LAUNCH-07A: Offload large catalogs to a bounded worker

**Base:** [LAUNCH-07](#launch-07) · **Also needs:** –

- **Outcome:** The session can request a match without waiting on thousands of rows. The rank example from 07 lets a reviewer check scheduling independently of UI and session state.
- **Specs:** [large catalogs](../search.md#matching-a-large-catalog), [scheduling](../performance.md#scheduling-decisions), [matching tests](../search.md#matching-and-ranking)
- **Scope:** Use the same scoring code inline and on a bounded worker. Start at the [proposed threshold](#d11). Reuse matcher scratch storage per execution context. Cancel between batches and coalesce pending edits to the newest per session. Add `catalog-4000` and a test-only way to force either path.
- **Not here:** Publishing session snapshots (08), rank changes (23), final hardware calibration (31).
- **Accept:** At 2,000 rows a call returns results inline; at 2,001 it returns control even with the worker stalled. Forced paths produce identical rows, scores, ranges and order. A newer edit cancels the running pass and supersedes queued edits without an unbounded backlog.
- **Verify:** `STD` with a paused worker, boundary sizes and repeated edits. Manually run the `rank` example both ways on `catalog-4000` with `e`; diff the results, then interrupt a run with `term`. Expect an empty diff and only the latest pending query to finish.
- **Review focus:** Backpressure, scratch reuse, cancellation granularity and parity with exhaustive ranking, including a best match in the last batch.
- **Evidence:** Path comparison, peak queue depth, cancellation trace and elapsed time on both sides of the threshold.

<a name="launch-08"></a>

#### LAUNCH-08: Answer queries through a palette session

**Base:** [LAUNCH-07A](#launch-07a) · **Also needs:** –

- **Outcome:** The UI gets one API that never blocks and never shows obsolete results.
- **Specs:** [sessions and snapshots](../core.md#sessions-and-snapshots), [running a query](../core.md#running-a-query), [routing](../search.md#routing-a-query), [core tests](../core.md#testing) 1, 2, 3, 14, 17, 21 and 22
- **Scope:** `open_session`, `query`, `hold`, `recover` and close for Root Search. Fresh stamps, rising sequences, whole snapshots with private `SelectionHandle`s, wake signals, `Loading`, `Partial(indexing)`, `Complete` and `Failed`, plus Retry and Update results. Empty input clears. All nonempty text searches the local catalog.
- **Not here:** Activation (09). `load_more`, `preview`, `pop`, destinations, prefix routing and `Partial` reasons for files.
- **Accept:**
  - Opening and `query` perform no I/O. `term` completes inline on `demo`; on `catalog-4000` it returns promptly and wakes the session when results are ready. Closing cancels work and suppresses late replies.
  - When attempts 1 to 5 finish in any order, only 5 publishes.
  - Rows typed during the first scan appear when it finishes, under the same stamp. After `hold`, Update results is offered instead.
  - Replacing or removing a displayed app kills its handle at once, permanently, even if the same values return.
  - Typing makes zero plugin calls, including after a pause or a miss.
- **Verify:** `STD` with paused time and fakes. Manually: run the printed session trace for `t`, `te`, `term` with a catalog replacement in the middle. One lookup per edit and no restart.
- **Review focus:** Serialization of publication with invalidation. Handles must reveal nothing and expire with their offer.
- **Evidence:** That trace, and the reordering test output.

<a name="launch-09"></a>

#### LAUNCH-09: Commit each selected action at most once

**Base:** [LAUNCH-08](#launch-08) · **Also needs:** –

- **Outcome:** A selection launches exactly the intended item once, or not at all. This is the core safety guarantee, so it is reviewed without UI or OS code.
- **Specs:** [dispatch](../core.md#dispatch), [commit](../core.md#commit-at-most-once), [outcomes](../core.md#outcomes-after-dismissal), [errors](../core.md#error-kinds), [core tests](../core.md#testing) 2, 4, 5, 6, 20, 21 and 23
- **Scope:** `activate`, one action slot per session, authorization, off-lock target check, the short in-memory commit, the 2-second adapter deadline, one settlement per operation, and tracking of completion after submission and session close.
- **Not here:** Confirmation and multi-step operations. Real launch (12), dismissal (16), notices (18), learning (23).
- **Accept:**
  - Racing commit against edit, dismissal, withdrawal, revocation and deadline gives one adapter call if commit wins and none otherwise.
  - Stalling the target check for 500 ms never delays `query`; the edit reports `cancelled` once.
  - Expiry before commit is `timeout`. A lost reply after commit is `outcome_unknown` and is never retried.
  - Known submission ends the deadline. Completion five seconds later is recorded without affecting a newer session.
- **Verify:** `STD`; run the race tests repeatedly with varied seeds. Manually: read the trace for a successful launch and a cancelled one against the [state diagram](../core.md#commit-at-most-once).
- **Review focus:** No I/O or `await` under the lock, and the lock is released before the adapter call. Every path settles exactly once.
- **Evidence:** Both traces, race-test counts, and activation-to-dispatch timing against the [5 ms target](../core.md#performance) with fakes.

### App Launcher

<a name="launch-10"></a>

#### LAUNCH-10: Discover installed macOS apps

**Base:** [LAUNCH-05](#launch-05) · **Also needs:** –

- **Outcome:** Dwight can list and watch real apps with identities that survive updates. It needs only the traits from 05.
- **Specs:** [macOS catalog](../plugin-app-launcher.md#macos-catalog), [publication timing](../plugin-app-launcher.md#catalog-publication), [adapters](../core.md#desktop-adapters)
- **Scope:** Add `dwight-os` with macOS listing and watching: the three app roots plus Finder, symlink handling, filtered bundle types, `AppId` and `InstallVersion`, and raw change and overflow events. Add `make-app-fixtures.sh`, `DWIGHT_APP_ROOTS` and an example that lists a folder. On Linux the crate compiles and reports `unsupported_platform`.
- **Not here:** Debounce, rescans and duplicate labels (11), launch (12), running apps (22), icons ([D9](#d9)).
- **Accept:**
  - Fixture roots list visible apps only, skipping nested helpers and background-only bundles.
  - Two copies with one bundle ID get different IDs. Updating in place or retargeting a symlink keeps the ID and changes the version. Moving changes the ID.
  - `AppId` matches committed test vectors.
  - Finder and Safari are found with Spotlight indexing off. Native paths stay inside the adapter and out of ID strings.
- **Verify:** `STD`; macOS CI runs the fixture tests. Manually: run the list example on the fixtures, replace one bundle and rerun. Only its version changes. Check Finder and Safari on a test account.
- **Review focus:** ID derivation and path normalization, which are [hard to change after release](#safety-at-each-step). Native code and its ownership rules.
- **Evidence:** Before-and-after fixture listings, scan time, and the event log for an install, update and removal.

<a name="launch-11"></a>

#### LAUNCH-11: Publish installed apps from App Launcher

**Base:** [LAUNCH-06](#launch-06) · **Also needs:** –

- **Outcome:** The plugin keeps the catalog correct as apps change. Uses fake listing and watching, so it does not wait for 10.
- **Specs:** [ownership](../plugin-app-launcher.md#what-owns-the-app-list), [publication](../plugin-app-launcher.md#catalog-publication), [recovery](../plugin-app-launcher.md#refresh-and-recovery), [plugin tests](../plugin-app-launcher.md#testing)
- **Scope:** Add `plugins/app-launcher`. Watch before listing, coalesce events, discard a scan that became dirty, build one row per installation with keywords and a location subtitle for duplicates, retry failures with backoff and respond to refresh requests. Stop on disable.
- **Not here:** Native scanning (10), Reveal action (20), running status (22), dedicated view.
- **Accept:**
  - Installing, moving and removing apps during a scan publishes only a clean, complete result.
  - A burst causes one rescan. The max-wait cap bounds the delay before starting a scan. Continuous relevant churn never forces a dirty publication; the first clean scan publishes once.
  - Two Demo Editor rows carry distinct locations. A single app has none.
  - A batch from before a disable is refused. Only a new registration restores rows.
- **Verify:** `STD` with paused time; the plugin builds and tests on Linux. Manually: read the trace for a burst during a scan followed by watcher overflow. Expect two scans and one publication.
- **Review focus:** The final dirty check serialized with publication. Bounded work under churn.
- **Evidence:** That trace, with scan and publication counts.

<a name="launch-12"></a>

#### LAUNCH-12: Launch the exact app installation on macOS

**Base:** [LAUNCH-10](#launch-10) · **Also needs:** –

- **Outcome:** Given an ID and version, macOS opens that copy and reports what really happened.
- **Specs:** [launch handoff](../plugin-app-launcher.md#launch-handoff), [launch by URL](../plugin-app-launcher.md#macos-catalog), [limits](../core.md#commit-at-most-once)
- **Scope:** Implement the launch trait with separate target check, submission and completion through `NSWorkspace`. Cover apps already running, ambiguous copies, and comparison of the opened bundle with the requested one. Add the [runnable stub](#fixtures) and a launch example.
- **Not here:** The commit decision (09), palette behavior (16), Reveal (20), quitting apps.
- **Accept:**
  - Selecting the second Demo Editor increments only that copy's launch count.
  - A bundle replaced after selection fails the check as `stale_view`, with no OS call.
  - Submission returns without waiting for startup. Success or refusal arrives later, once.
  - If macOS opens a different copy, the result is a late failure. An instance that is already running comes forward and reports success.
- **Verify:** `STD` with fakes on CI. Real launches are manual because they need a desktop: run the launch example for each copy, then a replaced copy, a broken bundle and a running app. Compare counts after each.
- **Review focus:** Distinguishing submission from completion. Main-thread use limited to the short OS call. The remaining check-to-launch gap is documented, not claimed closed.
- **Evidence:** Terminal transcript with launch counts for all five cases and macOS version.
  - *Screenshots:* clean 1440 × 900 logical desktop, base listing example, new launch example before dispatch and the second stub in front with its fixture path.
  - *Recording:* start with two stopped Demo Editor copies, launch the second by ID and show counts `0, 1`.

### Palette interactions

<a name="launch-13"></a>

#### LAUNCH-13: Show matching apps while typing

**Base:** [LAUNCH-08](#launch-08) · **Also needs:** [LAUNCH-03](#launch-03)

- **Outcome:** The first visible search: type and see ranked apps. Runs the real core over demo data in an ordinary window, so it needs neither the overlay nor real discovery.
- **Specs:** [compact](../ui.md#compact), [IME and editing](../ui.md#keyboard-shortcuts), [selection styling](../../design/dwight-ui-design.md#41-highlight-and-focus), [row geometry](../../design/dwight-ui-design.md#51-layout-sizes)
- **Scope:** Connect the UI directly to `Session`, with no parallel display types. Search text with IME composition, compact rows, first-result highlight, matched characters, location for duplicate names, result-driven height, accessible names and a result-count announcement. Add `DWIGHT_DEMO=1`. Apply [D9](#d9) and [D12](#d12).
- **Not here:** Moving the highlight (14), status messages (15), `Enter` (16), the running dot (22).
- **Accept:**
  - Each committed edit issues one query. Composing text issues none until committed.
  - `demo` shows two rows distinguishable by location. Clearing the field removes all rows.
  - Editing in the middle of `term` keeps the caret and treats emoji as single characters.
  - Height follows the row count in the next frame while the search field stays put.
- **Verify:** `STD`, driving the real core with a fixed clock. Manually: run `DWIGHT_DEMO=1 cargo run --locked -p dwight-ui`, type `te`, `demo` and a Japanese word through the system IME. Listen with VoiceOver for the field name and result count.
- **Review focus:** No matching or policy in the UI. Old rows stop being selectable as soon as text changes.
- **Evidence:**
  - *Screenshots:* `search/results` (`te`), `search/duplicates` (`demo`) and `search/composing`. Before: `shell/empty`.
  - *Recording:* `demo` data; start empty, type `te`, extend to `term`, clear. Ends with an empty palette. Add a real recording of IME composition.

<a name="launch-14"></a>

#### LAUNCH-14: Move through results by keyboard and pointer

**Base:** [LAUNCH-13](#launch-13) · **Also needs:** –

- **Outcome:** Users can reach any result without losing their text.
- **Specs:** [shortcuts](../ui.md#keyboard-shortcuts), [fast typing](../ui.md#fast-typing-and-activation), [focus styling](../../design/dwight-ui-design.md#41-highlight-and-focus), [virtualization](../../design/dwight-ui-design.md#8-rendering-motion-and-verification)
- **Scope:** `↑`/`↓` and `Ctrl+K`/`Ctrl+J` from search or results, `Tab` and `Shift+Tab`, printable text returning to search, `Escape` clearing then dismissing, hover, click ([D13](#d13)), scrolling with virtualized rows and a call to `hold` on first interaction.
- **Not here:** `Enter` (16), Vim keys (28), Actions in the tab order (21).
- **Accept:**
  - Moving the highlight changes neither text, caret nor focus, and issues no query.
  - `←`/`→` in search move the caret. Typing `x` with results focused appends it at the saved caret.
  - After any interaction, a catalog update cannot reorder rows. A removed highlighted row clears the highlight and never selects its neighbor.
  - Only visible rows plus a small overscan are built for 50 results. Hover never looks selected.
- **Verify:** `STD` with scripts for the keyboard cases. Manually: in the demo window type `demo`, place the caret mid-word and use every key above. Switch to `catalog-500`, type `e`, scroll and click. VoiceOver reports the selected row and position.
- **Review focus:** One dispatch order for keys, with IME first. Highlight and focus remain separate.
- **Evidence:**
  - *Screenshots:* `navigate/search-focus`, `navigate/results-focus`, `navigate/hover`, and `navigate/scrolled` with `catalog-500`. Before: the first two scenes' states on the base.
  - *Recording:* `catalog-500`; start with `e` typed, press `↓` three times, `Ctrl+K`, `Tab`, `x`, then `Escape` twice. Ends dismissed.

<a name="launch-15"></a>

#### LAUNCH-15: Explain indexing, misses and failed scans

**Base:** [LAUNCH-14](#launch-14) · **Also needs:** –

- **Outcome:** An empty list always has an explanation. Independent of activation.
- **Specs:** [palette states](../../design/dwight-ui-design.md#61-palette-states), [feature states](../../design/dwight-ui-design.md#62-feature-states), [phases and recovery](../core.md#snapshot-contents), [feedback](../ui.md#focus-recovery-and-accessibility)
- **Scope:** Messages for initial indexing, no matches, failed first load, denied access and retrying. Retry and Update results controls reachable by keyboard. Announce each change once.
- **Not here:** Launch errors (16), menu-bar notices (18), fallback actions after a miss, settings links.
- **Accept:**
  - With the first scan stalled, typed `term` stays editable and Terminal appears when the scan ends, without another edit.
  - After moving the highlight during indexing, later rows wait behind Update results.
  - A miss never appears while indexing is incomplete. A failed refresh with usable rows shows those rows.
  - Retry after a failed first scan requests one new scan ([D8](#d8)) and keeps the query. `Enter` does nothing unless Retry has focus.
- **Verify:** `STD` with each state scripted through fake publishers. Use one ready publisher and one stalled publisher for Update results. Manually: run the `states/*` scripts, reach Retry by keyboard and press it. VoiceOver announces failure, then results, without moving focus.
- **Review focus:** Each message matches a real phase. Copy distinguishes unavailable, denied and empty.
- **Evidence:**
  - *Screenshots:* `states/indexing`, `states/no-matches`, `states/failed`, `states/denied`, `states/retrying`, `states/update-results`. Before: the same inputs on the base, which show blank results.
  - *Recording:* fake publisher that fails once; start with `term` typed during indexing, show failure, press Retry, end with Terminal highlighted.

<a name="launch-16"></a>

#### LAUNCH-16: Launch the displayed app with Enter

**Base:** [LAUNCH-14](#launch-14) · **Also needs:** [LAUNCH-09](#launch-09)

- **Outcome:** `Enter` runs exactly what the user sees. Uses a simulated launcher, so timing and failures can be controlled before real apps are involved.
- **Specs:** [fast typing and activation](../ui.md#fast-typing-and-activation), [footer and ivory key](../../design/dwight-ui-design.md#43-footer-hints-and-the-ivory-rule), [keycaps](../../design/dwight-ui-design.md#23-sculpted-3d-keycap-tokens-keycapsswift-bevel-math), [effects](../core.md#action-effects-and-navigation)
- **Scope:** Send the handle from the last displayed frame, ignore repeats, apply settlements once and dismiss on submission. Show errors found before submission beside the results. Draw keycaps and the footer's `↵ Open`, including pressed and reduced-motion states.
- **Not here:** Real launch (17), secondary action (20), late failures (18), pending `Enter`, which the specs rule out.
- **Accept:**
  - `Enter` before a result is displayed does nothing and is not remembered. Once displayed, a fresh press launches.
  - A newer snapshot that has not been drawn cannot change what `Enter` runs.
  - Editing after `Enter` but before commit cancels the launch. Editing after commit keeps the palette open.
  - Holding `Enter` launches once. `stale_view`, `launch_failed` and `permission_denied` keep the palette open with a readable reason.
  - The ivory key shows only when `Enter` will act. A launch denied by policy shows no Open hint.
- **Verify:** `STD`, including scripts for each case. Manually: in the demo window type `term` and press `Enter`; the log shows one simulated launch and the window closes. Repeat with the replaced-app script.
- **Review focus:** Which frame counts as displayed. Settlement handling when the view has moved on.
- **Evidence:**
  - *Screenshots:* `activate/ready`, `activate/pressed`, `activate/no-selection`, `activate/failed` and `activate/stale`. Before: `search/results` without a footer hint.
  - *Recording:* `demo` data with key overlay; start empty, type `term`, press `Enter`, end dismissed. Then replay with a failing launcher, ending on the error with `term` intact.

### Real launcher

<a name="launch-17"></a>

#### LAUNCH-17: Launch real apps from the resident palette

**Base:** [LAUNCH-16](#launch-16) · **Also needs:** [LAUNCH-04](#launch-04), [LAUNCH-11](#launch-11), [LAUNCH-12](#launch-12), [LAUNCH-15](#launch-15)

- **Outcome:** The first end-to-end launcher. Everything it connects has already been reviewed, so this PR is mostly assembly.
- **Specs:** [launch flow](../architecture.md#launch-an-app-with-term), [assembly](../architecture.md#shared-code-and-native-adapters), [opening](../architecture.md#opening-the-palette), [plugin tests](../plugin-app-launcher.md#testing)
- **Scope:** At startup, link App Launcher, inject the macOS adapters, move the palette into the overlay and open a fresh session per showing. Keep demo mode isolated from real effects.
- **Not here:** Menu bar and Quit (18), single instance (19A), settings (25), new palette behavior.
- **Accept:**
  - From another app: shortcut, `term`, `Enter` opens Terminal once, the palette closes on submission and the launched app keeps focus.
  - Opening during a stalled first scan still accepts all typed characters.
  - Reopening starts empty and shows nothing from the previous session. A slow launch result cannot affect it.
  - Installing or removing a fixture app updates the next search without a restart. Typing triggers no scan.
  - `DWIGHT_DEMO=1` opens no real app and reads no real folder.
- **Verify:** `STD`. Manually, with `DWIGHT_APP_ROOTS` set to the fixtures: launch each Demo Editor and check its count, replace a bundle between highlight and `Enter`, stall a launch by five seconds and reopen. On a test account, repeat with Terminal, including when it is already running.
- **Review focus:** Assembly order and shutdown of sessions. No feature logic added in the host.
- **Evidence:**
  - *Screenshots:* real desktop with fixture apps; results over a window and over a full-screen app. Before: LAUNCH-04's placeholder overlay beside LAUNCH-16's demo window.
  - *Recording:* real desktop; start in TextEdit, press the shortcut, type `demo`, move to the second copy, press `Enter`, end with that copy in front. Show its launch count.

<a name="launch-18"></a>

#### LAUNCH-18: Keep Dwight in the menu bar and report late failures

**Base:** [LAUNCH-17](#launch-17) · **Also needs:** –

- **Outcome:** Users can open and quit Dwight without the shortcut and learn when a launch failed after the palette closed.
- **Specs:** [hide or quit](../architecture.md#startup-and-recovery), [late outcomes](../core.md#outcomes-after-dismissal), [menu-bar art](../../design/dwight-ui-design.md#11-app-identity--placement), [roadmap check](../roadmap.md#integration-checks)
- **Scope:** Template menu-bar icon with Open and Quit. Notices for late failures and unknown outcomes, kept in memory until viewed ([D15](#d15)). Clean shutdown of workers, watcher and shortcut.
- **Not here:** Launch at Login (19B), settings errors (25), Clear (26).
- **Accept:**
  - A launch refused five seconds later names the action and app, omits paths and neither reopens the palette nor retries.
  - Two failures produce two notices. Viewing clears them. A success shows none.
  - Open works when the shortcut is unavailable. Quit leaves no process or registered shortcut.
- **Verify:** `STD` with delayed outcomes through the fake launcher. Manually: launch the `broken` stub, wait, open the menu, then Quit and check that the process is gone. Navigate the menu with VoiceOver.
- **Review focus:** Outcomes that arrive with no session, during a new session and during quit.
- **Evidence:**
  - *Screenshots:* real menu bar in light and dark with no notice, one failure and an unknown outcome. Before: no menu-bar item.
  - *Recording:* real desktop, fixture roots; start at the palette, launch the `broken` stub, show the palette close, the notice arrive and the menu open. End with Quit.

<a name="launch-19"></a>

#### LAUNCH-19: Package signed development and release apps

**Base:** [LAUNCH-18](#launch-18) · **Also needs:** – · Blocked by [D2](#d2)

- **Outcome:** A reviewer can install the launcher and check its real bundle identity before login and reopen depend on it.
- **Specs:** [development builds](../configuration.md#development-builds), [launch matrix](../roadmap.md#macos-launch-matrix), [identity](../../design/dwight-ui-design.md#11-app-identity--placement)
- **Scope:** Reproducible `Dwight.app` and `Dwight Dev.app` with separate IDs, signed executables, icons, fonts and licenses. Validate contents in CI without signing credentials.
- **Not here:** Single instance (19A), login registration (19B), public download, updates or notarization.
- **Accept:** Both signatures verify; each bundle opens from Finder on a clean account without the checkout. The menu, shortcut, bundled fonts and Quit work. Release ignores development overrides.
- **Verify:** `STD` plus unsigned bundle checks in CI. Manually verify each with `codesign --verify --deep --strict`, install, start from Finder, open the palette and quit. Repeat with `DWIGHT_DEMO=1` to verify isolation.
- **Review focus:** Permanent identity, minimum OS, release contents, reproducibility and absence of signing material from the repo and logs.
- **Evidence:**
  - *Screenshots:* both new Finder icons and each installed app's open menu and empty palette. Before: the base's unpackaged launcher and menu.
  - *Recording:* clean account, Finder open to Applications; launch the signed bundle, select Open in the menu, show the palette, dismiss and Quit. Attach signature and bundle reports.

<a name="launch-19a"></a>

#### LAUNCH-19A: Reopen the resident app on a second launch

**Base:** [LAUNCH-19](#launch-19) · **Also needs:** –

- **Outcome:** Reopening Dwight is a reliable way back into the palette if the global shortcut fails. This needs the two real identities from 19.
- **Specs:** [startup and recovery](../architecture.md#startup-and-recovery), [runtime directory](../protocol.md#endpoint), [development builds](../configuration.md#development-builds)
- **Scope:** Per-user instance ownership before registering shortcuts or starting the watcher, native reopen delivery, stale-owner recovery and separate development locks.
- **Not here:** Login registration (19B), external control socket or CLI.
- **Accept:** Concurrent launches yield one resident per identity. Opening the bundle or its executable again shows fresh Root Search in the existing process. After a forced kill, a new launch succeeds without replaying the old action.
- **Verify:** `STD` with concurrent startup and stale-lock tests. Manually launch each signed app twice, inspect process counts and locks, kill one, then relaunch it. The other remains usable.
- **Review focus:** Lock lifetime, runtime directory permissions, race during initialization and separation of release and development state.
- **Evidence:**
  - *Screenshots:* before and after a second launch on the base and head: empty palette, menu bar and process count on a clean account.
  - *Recording:* start with the signed app hidden, reopen from Finder, dismiss, run the executable again and show one resident PID. Attach the crash-recovery trace.

<a name="launch-19b"></a>

#### LAUNCH-19B: Offer Launch at Login in the menu bar

**Base:** [LAUNCH-19](#launch-19) · **Also needs:** –

- **Outcome:** Users can start the signed launcher automatically. Registration relies on the packaged identity; a second launch is unnecessary for this check.
- **Specs:** [startup and recovery](../architecture.md#startup-and-recovery), [launch matrix](../roadmap.md#macos-launch-matrix)
- **Scope:** Read and change macOS login registration from the menu. Reflect approval-required, refused and disabled states. Start hidden at login.
- **Not here:** Reopen behavior (19A) or shortcut setup (27). Verify their combination in 31.
- **Accept:** Enabling survives logout and login. The palette stays hidden until requested. Disabling in System Settings updates the menu. A refused request never appears enabled.
- **Verify:** `STD` with simulated status transitions. On a clean test account, enable login, log out and back in, open Dwight from its menu, disable registration in System Settings and check the menu again.
- **Review focus:** Treat macOS as the source of truth. If login and manual starts cannot be distinguished reliably, document the fallback of starting hidden in both cases.
- **Evidence:**
  - *Screenshots:* base menu and new menu with Launch at Login off, on, needing approval and refused; matching System Settings entry.
  - *Recording:* real signed app, clean account; start with login off, enable it, show System Settings, then record the post-login desktop through Open. Exclude credentials.

### App actions and status

<a name="launch-20"></a>

#### LAUNCH-20: Reveal the selected app with Shift+Enter

**Base:** [LAUNCH-17](#launch-17) · **Also needs:** –

- **Outcome:** Users can find the selected copy on disk. Adds the secondary action through every layer as one behavior.
- **Specs:** [Reveal](../plugin-app-launcher.md#reveal-copy-or-manage-an-app), [secondary action](../ui.md#keyboard-shortcuts), [slots](../core.md#actions), [host operations](../plugins.md#typed-host-operations)
- **Scope:** `RevealApp` trait, macOS adapter, declared secondary action under `os:open`, `Shift+Enter` and its footer hint.
- **Not here:** Action Panel (21), Copy Path and process controls.
- **Accept:**
  - Revealing the second Demo Editor selects that copy in Finder and launches nothing.
  - A replaced or removed bundle gives `stale_view`.
  - Denying Open leaves `Enter` empty; Reveal does not take its place. Denying Reveal removes its hint and `Shift+Enter` does nothing.
  - The result reports submission and never claims Finder confirmed it.
- **Verify:** `STD` with permission combinations. Manually: with fixture roots, reveal each copy, then remove one between highlight and keypress.
- **Review focus:** Slots resolved before permission filtering. No fallback to another action or copy.
- **Evidence:**
  - *Screenshots:* footer with both hints, with only Open and with only Reveal. Before: `activate/ready`.
  - *Recording:* real desktop, fixture roots; start at the palette, type `demo`, choose the second copy, press `Shift+Enter`, end with it selected in Finder.

<a name="launch-21"></a>

#### LAUNCH-21: Open the Action Panel

**Base:** [LAUNCH-20](#launch-20) · **Also needs:** –

- **Outcome:** Users can discover actions without knowing their shortcuts. Two real actions now exist to list.
- **Specs:** [Action Panel keys](../ui.md#keyboard-shortcuts), [panel design](../../design/dwight-ui-design.md#45-action-panel-and-confirmation), [ivory rule](../../design/dwight-ui-design.md#43-footer-hints-and-the-ivory-rule)
- **Scope:** `⌘.` and the footer's Actions button, a panel naming the selected app, its own highlight and keys, and focus restoration. Read the shortcut from an injected binding with a default; use a test override before settings arrive. Actions joins the tab order. Opening it holds the result order.
- **Not here:** Filtering actions, destructive styling and confirmation dialogs, which need a consumer.
- **Accept:**
  - Arrows and `Ctrl+J/K` move only the action highlight. `Enter` runs it once, under the same rules as LAUNCH-16.
  - `Escape` closes only the panel and restores focus, text, caret and result highlight.
  - If the app is withdrawn while open, the panel closes and nothing runs. If one action loses permission, only it disappears.
  - The ivory key moves into the panel and the footer shows `Esc Close`.
- **Verify:** `STD` with scripts for keyboard, pointer and withdrawal. Manually: in the demo window open the panel from search and results focus, run Reveal, then repeat with VoiceOver; it announces the panel name and item position.
- **Review focus:** Key priority between panel and results. Handles captured from the displayed panel.
- **Evidence:**
  - *Screenshots:* `actions/open`, `actions/second-highlighted` and `actions/one-denied`. Before: the same result with no panel.
  - *Recording:* `demo` data with key overlay; start with the second Demo Editor highlighted, press `⌘.`, `Ctrl+J`, `Escape`, reopen, select Reveal and press `Enter`. End on dismissal and attach the log showing one simulated Reveal.

<a name="launch-22"></a>

#### LAUNCH-22: Show which apps are running

**Base:** [LAUNCH-17](#launch-17) · **Also needs:** –

- **Outcome:** Users can see whether `Enter` opens an app or switches to it.
- **Specs:** [running status](../core.md#app-catalog), [publish status](../plugin-app-launcher.md#catalog-publication), [status design](../../design/dwight-ui-design.md#44-badges-and-filters), [core tests](../core.md#testing) 3 and 22
- **Scope:** Observe running instances on macOS, publish status by item and version separately from the catalog, and draw an accessible dot.
- **Not here:** Process IDs, memory, Quit or Hide.
- **Accept:**
  - Starting or quitting an app changes its dot without moving rows, restarting a search or invalidating `Enter`.
  - Of two Demo Editor copies, only the running one has a dot. If macOS cannot tell them apart, neither does.
  - Changes while hidden cause no wakeup or frame. Reopening shows current status.
  - Stale events for an old version are ignored. VoiceOver says “Running”.
- **Verify:** `STD` with reordered fake events. Manually: with fixture roots, keep `demo` on screen, start and quit one copy from Terminal, then repeat while hidden.
- **Review focus:** Status never touches matching data or bindings. Association of a process with an exact bundle.
- **Evidence:**
  - *Screenshots:* `status/running` and `status/one-of-two`. Before: the same rows without dots.
  - *Recording:* real desktop, fixture roots; start with `demo` typed and the second row highlighted, start the first copy externally, then quit it. The highlight never moves.

### History and settings

<a name="launch-23"></a>

#### LAUNCH-23: Rank apps by confirmed launches

**Base:** [LAUNCH-09](#launch-09) · **Also needs:** –

- **Outcome:** Frequently opened apps rise, without trusting launches that failed. Kept headless so formula and timing can be checked exactly.
- **Specs:** [formula](../search.md#ranking-and-fallback-actions), [learning](../search.md#learning-from-selections), [tickets and epochs](../core.md#learn-save-and-clear), [core tests](../core.md#testing) 9 and 11
- **Scope:** In-memory weights with decay, capped bonus, a history ticket per accepted launch and epoch-based invalidation. Exercise learning in the headless harness only until 24 wires it into the resident. Calibrate the proposed constants against real matcher scores and record the reasoning.
- **Not here:** Saving (24), Clear and disable controls (26), per-query learning.
- **Accept:**
  - Bonus is 0 unseen, 16 after one launch and never above 63. After 14 days it is 9. A clock moving backward never raises it.
  - Only confirmed `Opened` trains, once. Submission, failure, unknown outcome and observed focus do not.
  - A ticket from an older epoch is ignored. Learning never reorders rows already shown.
- **Verify:** `STD` with a fixed clock. Manually: run the `rank` example for `te` before and after one and ten simulated launches of TextEdit. Scores change by the documented bonus.
- **Review focus:** Training happens at completion. Whether history can bury a clearly better match.
- **Evidence:** The three score lists and the calibration note. There is no app to capture at this base. LAUNCH-24 supplies the visual evidence that learning changes result order.

<a name="launch-24"></a>

#### LAUNCH-24: Remember launch history across restarts

**Base:** [LAUNCH-18](#launch-18) · **Also needs:** [LAUNCH-23](#launch-23)

- **Outcome:** Learned order survives a restart, and typing never waits for the disk.
- **Specs:** [schema](../core.md#schema), [save and load](../core.md#learn-save-and-clear), [data locations](../configuration.md#settings-and-local-data)
- **Scope:** Wire confirmed learning into the resident. Use one dedicated SQLite connection on a worker, WAL, the specified schema and permissions, asynchronous load, batched saves, final flush on Quit and menu notices for corrupt or unrecognized files. Until 26, enable persistence only in an explicitly opted-in disposable test profile.
- **Not here:** Clear and `history_enabled` (26). Backup or sync.
- **Accept:**
  - In the test profile, open TextEdit, wait for verified completion, quit Dwight, relaunch and type `te`: TextEdit ranks above Terminal after loading.
  - A launch during startup loading is kept. Search works unpersonalized until loading ends.
  - A failed write keeps its data for the next one. A corrupt or newer file stays byte-identical and history is off for that run.
  - The file holds no app name, path or query. Mode is user-only. Development and release files are separate.
- **Verify:** `STD` with injected write failures and delayed loads. Manually: follow the first case with the runnable stubs, inspect the file with `sqlite3`, then truncate it and relaunch.
- **Review focus:** Load and learn ordering. No database work on the input thread. A future schema change has a defined, non-destructive path.
- **Evidence:**
  - *Screenshots:* results for `te` before learning and after restart. Before: the base after the same restart, where the learned order is lost.
  - *Recording:* real app with a disposable profile and runnable stubs named Terminal and TextEdit; start with Terminal first, launch TextEdit, quit, relaunch, type `te`, end with TextEdit first. Attach the schema and row dump.

<a name="launch-25"></a>

#### LAUNCH-25: Load settings and apply changes live

**Base:** [LAUNCH-18](#launch-18) · **Also needs:** –

- **Outcome:** Users can change Dwight by editing one file, and a mistake never breaks a running app.
- **Specs:** [reload](../configuration.md#reload-settings), [example](../configuration.md#example-configuration), [disable](../core.md#command-registration), [configuration tests](../configuration.md#testing)
- **Scope:** Read and watch `config.toml` off the input path. Apply `hotkey`, `theme`, `reduced_motion`, `dismiss_on_focus_loss` and App Launcher's `enabled` as one revision. Validate `action_panel_hotkey` against a test binding; connect it to the real panel when both branches meet in 28. Report the invalid field as a menu-bar notice. Treat documented but unimplemented keys per [D16](#d16).
- **Not here:** `history_enabled` (26), `vim_navigation` (28), shortcut conflict UI (27), a settings window ([D17](#d17)).
- **Accept:**
  - A missing file uses defaults. An invalid first file uses defaults and reports the field.
  - A file with one valid and one invalid change applies neither.
  - Disabling App Launcher removes its rows, handles and uncommitted launches at once. Re-enabling starts fresh.
  - Changing the shortcut never leaves the user without one if the new one cannot be registered. The documented example file loads.
- **Verify:** `STD`, including atomic-replace saves and rapid rewrites. Manually: use a timed script to save a theme change, then `enabled = false`, then a typo with `demo` open. Typing continues throughout.
- **Review focus:** All-or-nothing application, and disable using the same retirement path as 05 and 06.
- **Evidence:**
  - *Screenshots:* palette after a theme change, after disabling App Launcher, and the menu notice naming a bad field. Before: the same palette on the base.
  - *Recording:* real desktop, disposable profile, fixture roots, editor beside the palette; start with `demo` results, save each change in turn, end on the error notice with the previous settings still active.

<a name="launch-26"></a>

#### LAUNCH-26: Turn learning off and clear launch history

**Base:** [LAUNCH-24](#launch-24) · **Also needs:** [LAUNCH-25](#launch-25)

- **Outcome:** Users control what Dwight remembers, and cleared data is really gone. Needs saved history and both places it is controlled.
- **Specs:** [clear](../core.md#learn-save-and-clear), [history setting](../configuration.md#what-stays-local), [core tests](../core.md#testing) 10
- **Scope:** `history_enabled`, **Clear Ranking History** in the menu bar with success, failure and Retry, epoch changes, verified deletion and reranking of an open search. Remove the test-profile gate only when these controls work. Respect a disabled setting from startup, before creating tickets or loading history.
- **Not here:** Selective deletion, clearing any other plugin's records.
- **Accept:**
  - Clearing with a launch and a write in flight restores nothing, now or after a restart.
  - A failed deletion keeps ranking unpersonalized, reports failure and succeeds on Retry. Success is reported only after the checkpoint completes.
  - Turning learning off removes its effect from the open palette. Turning it on restores earlier saved preferences.
  - Clear works while learning is off and recreates a corrupt file.
- **Verify:** `STD` with failures injected at each step. Manually: learn TextEdit, toggle the setting, clear, relaunch, and check the table is empty with `sqlite3`.
- **Review focus:** Epoch ordering against late `Opened`, loads and writes. Truthful success messages.
- **Evidence:**
  - *Screenshots:* menu item, success notice and failure with Retry; results before and after Clear. Before: the immediate base's menu and learned order in the opted-in profile.
  - *Recording:* real app, disposable profile, the LAUNCH-24 fixtures; start with TextEdit ranked first for `te`, clear from the menu, show Terminal first, relaunch and show the same.

### Setup, accessibility and fit

<a name="launch-27"></a>

#### LAUNCH-27: Guide shortcut setup and conflicts

**Base:** [LAUNCH-25](#launch-25) · **Also needs:** – · Blocked by [D3](#d3)

- **Outcome:** A new user gets `⌘ Space` working even though Spotlight owns it.
- **Specs:** [shortcut setup](../ui.md#opening-the-palette), [conflict state](../../design/dwight-ui-design.md#61-palette-states), [UI tests](../ui.md#opening-focus-and-recovery)
- **Scope:** First-run setup that asks the user to press the shortcut and confirms Dwight received it. Name the conflicting macOS setting when known and offer Retry, Change shortcut and Skip. Reopen setup from the menu bar. Show the active shortcut.
- **Not here:** Changing system settings for the user, general preferences, other platforms. `dwight ui open` is not available ([D18](#d18)).
- **Accept:**
  - With Spotlight still using `⌘ Space`, setup does not report success and names where to change it. After the user changes it, Retry and a real press succeed.
  - Change shortcut rejects unmodified keys and registration conflicts, keeps the old shortcut until the new one works, and survives a restart.
  - Skip leaves Open in the menu bar usable and does not ask again at each start. Check native reopen after Skip in 31, when 19A is present.
- **Verify:** `STD` with registration results simulated. Manually, on a test account: run the development app with `hotkey` set to `⌘ Space` to override [the development default](#d19). Run the Spotlight path in full, then repeat with an input-source conflict. Remove the override for the Change shortcut case. Complete setup with the keyboard and VoiceOver.
- **Review focus:** Success means observed delivery, not successful registration. Precedence with `config.toml`.
- **Evidence:**
  - *Screenshots:* `setup/press`, `setup/conflict`, `setup/change` and `setup/done`. Include the menu before and after adding setup.
  - *Recording:* real desktop on a test account with Spotlight enabled; start at first run, show the conflict, change the Spotlight setting, retry, press `⌘ Space`, end with an empty palette.

<a name="launch-28"></a>

#### LAUNCH-28: Add optional Vim navigation

**Base:** [LAUNCH-25](#launch-25) · **Also needs:** [LAUNCH-21](#launch-21)

- **Outcome:** Vim users can navigate without leaving home row. Comes after the Action Panel because the panel must keep priority.
- **Specs:** [Vim navigation](../ui.md#vim-navigation), [configuration](../configuration.md#vim-navigation), [footer label](../../design/dwight-ui-design.md#42-focus-and-vim-cases), [keyboard tests](../ui.md#keyboard-and-vim)
- **Scope:** `"results"` and `"modal"` in `vim_navigation`, including older boolean values, live changes, the footer mode label and its announcement. Connect the validated Action Panel binding from 25 and test its priority in each mode.
- **Not here:** `h`/`l` in other layouts, a settings screen, other Vim commands.
- **Accept:**
  - Off is unchanged from LAUNCH-14. In Results only, `j` and `k` navigate when results have focus and other text returns to search.
  - In Modal, `Escape` leaves Insert first. `i` and `/` return to the saved caret without typing. `gg` and `G` reach the first and last loaded rows.
  - A lone `g` expires after 500 ms. No navigation key reaches the query.
  - IME composition and the Action Panel keep priority. Each new palette starts in Insert.
- **Verify:** `STD` running the full key table under all three settings and a remapped panel shortcut. Manually: in `catalog-500` set `modal`, type `e`, `Escape`, `j`, `G`, `gg`, `/`, and continue typing. VoiceOver announces each mode.
- **Review focus:** One key dispatcher with modes as state, not a second path. Mode follows focus changes from `Tab` and pointer.
- **Evidence:**
  - *Screenshots:* `vim/insert`, `vim/normal` and `vim/normal-no-matches`. Before: the same states with Vim off.
  - *Recording:* `catalog-500` with key overlay, `modal`; start with `e` typed, press `Escape`, `j`, `G`, `gg`, `/`, type `d`. Ends with `ed` in search and `INSERT` in the footer.

<a name="launch-29"></a>

#### LAUNCH-29: Fit the palette to any display and text size

**Base:** [LAUNCH-21](#launch-21) · **Also needs:** –

- **Outcome:** The launcher stays usable on small or changing displays and with large text. Done after the Action Panel so the final set of surfaces is covered together.
- **Specs:** [responsive sizing](../ui.md#responsive-sizing), [collapse rules](../../design/dwight-ui-design.md#52-responsive-collapse), [placement](../ui.md#focus-recovery-and-accessibility), [layout tests](../ui.md#layouts)
- **Scope:** Width that grows with text, narrow-width rules for rows, footer and panel, a minimum size with a scrolling body, and response to text-scale, resolution and display changes while open.
- **Not here:** Other layouts and `Mod+L` ([deferred](#deferred)). New visual design.
- **Accept:**
  - At 200% text, every row, hint, error and action is readable and reachable. Nothing overlaps.
  - Below 560 px effective width, kind labels disappear first. Locations of duplicate apps and the Actions button remain.
  - Moving the pointer to another display leaves the palette in place. Removing its display moves it to a remaining one with the query intact.
  - Result changes still cause no window or surface resize. Display or scale changes may.
- **Verify:** `STD` with scenes at each width and scale boundary. Manually, with two displays: open, change text size and resolution, then unplug the palette's display.
- **Review focus:** One sizing calculation shared by window, panel and hit area. Long names and localized text.
- **Evidence:**
  - *Screenshots:* `fit/*` scenes for results, error and Action Panel at 680, 560 and 360 px wide, each at 100% and 200%. Before: the same sizes on the base.
  - *Recording:* `demo` data, real two-display Mac; start with `demo` typed on the external display, raise text size, unplug the display, end with the palette on the built-in display and text unchanged. If a second display is unavailable, say so.

### Release evidence

<a name="launch-30"></a>

#### LAUNCH-30: Measure input through presentation

**Base:** [LAUNCH-17](#launch-17) · **Also needs:** –

- **Outcome:** Performance claims come from a repeatable tool. Separate from qualification so reviewers can trust the instrument before its numbers.
- **Specs:** [benchmark protocol](../performance.md#benchmark-protocol), [load cases](../performance.md#responsiveness-under-load), [UI targets](../ui.md#performance), [activation target](../core.md#performance)
- **Scope:** Opt-in traces from OS event to handler, query, publication, GPU submission and presentation. A runner for open, type, navigate, launch and idle, with delayed scan, slow launch, catalog refresh and changing-height loads. Count lookups, plugin calls, missed frames and surface reallocations. Expose the forced paths from 07A to a benchmark-only build and measure higher-level `nucleo` separately per the [scheduling comparison](../performance.md#scheduling-decisions).
- **Not here:** Optimization, pass or fail claims (31), telemetry. Traces never contain query or app names.
- **Accept:**
  - Reports give sample count, median, nearest-rank P95 and failures. Fewer than 1,000 iterations is labelled preliminary.
  - A deliberate 50 ms delay appears in the correct stage.
  - Unavailable presentation timestamps are reported as unmeasured, never replaced by submission time.
  - With tracing off, the hidden app still draws zero frames.
- **Verify:** `STD`, checking percentile math and redaction. Manually: in a release-optimized benchmark build with synthetic inputs, run `typing` on `catalog-500` twice, then with the deliberate delay. Compare the three reports.
- **Review focus:** Where each interval starts and ends. Overhead of the instrument itself.
- **Evidence:** The three reports with machine, display and build. No UI changes.

<a name="launch-31"></a>

#### LAUNCH-31: Qualify the signed macOS launcher

**Base:** `main` · **Also needs:** [LAUNCH-19A](#launch-19a), [LAUNCH-19B](#launch-19b), [LAUNCH-22](#launch-22), [LAUNCH-26](#launch-26), [LAUNCH-27](#launch-27), [LAUNCH-28](#launch-28), [LAUNCH-29](#launch-29), [LAUNCH-30](#launch-30) · Blocked by [D2](#d2), [D4](#d4)

- **Outcome:** An evidence-based decision on whether the launcher can be distributed. It runs on the complete signed app because parts cannot prove the whole.
- **Specs:** [launch matrix](../roadmap.md#macos-launch-matrix), [scheduling](../performance.md#scheduling-decisions), [platform qualification](../performance.md#platform-qualification), [plugin tests](../plugin-app-launcher.md#testing)
- **Scope:** Add `docs/qualification/macos-launcher.md` with environment, results, failures and untested cases. Cover startup, shortcut, focus, IME, VoiceOver, Spaces, displays, discovery, launch and history. Verify login followed by reopen after skipping setup, and settings reload with a remapped Action Panel shortcut. Measure at 60 and 120 Hz, idle and under load. Compare inline and worker results on 500, 2,000 and 4,000 rows. Report whether the inline threshold and ranking constants need adjustment.
- **Not here:** Feature or performance fixes. Each failure gets its own PR and this task reruns. File rows of the matrix stay with File Search.
- **Accept:**
  - Every matrix row in scope is marked passed, failed or untested, with the build and macOS version.
  - Each target has at least 1,000 iterations, or says why not. Any wrong, duplicate or lost action is a failure regardless of latency.
  - A failed capability stays disabled or blocks distribution. The report states the overall decision.
- **Verify:** `STD` on the release commit. Manually: a second person installs the signed app on a test account and follows the report's short path from setup to launch, Reveal, clear history and quit.
- **Review focus:** Whether results support the claims. Differences from unsigned development behavior.
- **Evidence:**
  - *Screenshots:* signed build of the immediate base in Obsidian and Paper over a window and a full-screen Space, each at the tested scale; VoiceOver caption for a selected app. This report changes no UI.
  - *Recording:* clean test account with fixture apps; start at login, press `⌘ Space`, type `term`, launch, reopen, reveal and quit. Add native-speed clips at each refresh rate and link the raw reports.

## Coverage

### Requirements

| Requirement | Tasks |
|---|---|
| Portable core with no Rune, `dwight-os` or plugin dependency ([core test](../core.md#testing) 12) | [01](#launch-01), [02](#launch-02), [05](#launch-05) |
| Register, validate, disable and re-enable a plugin | [05](#launch-05), [06](#launch-06), [25](#launch-25) |
| Atomic, scoped catalog publication (7, 13) | [06](#launch-06), [11](#launch-11) |
| Local matching, stable ranking, bounded scheduling and no plugin calls while typing (11) | [07](#launch-07), [07A](#launch-07a), [08](#launch-08) |
| Sessions, snapshots, recovery and stale-result rejection (1, 2, 3, 14, 17, 21, 22) | [08](#launch-08), [15](#launch-15), [16](#launch-16) |
| At-most-once actions, deadlines and errors (4, 5, 6, 20, 23) | [09](#launch-09), [16](#launch-16), [18](#launch-18) |
| Ranking history: learn, save, disable, clear (9, 10, 11) | [23](#launch-23), [24](#launch-24), [26](#launch-26) |
| Discover, identify and watch macOS apps | [10](#launch-10), [11](#launch-11) |
| Open or focus the exact installation, with late failures reported | [12](#launch-12), [16](#launch-16), [17](#launch-17), [18](#launch-18) |
| Reveal and running status | [20](#launch-20), [22](#launch-22) |
| Overlay, global shortcut, focus return, Spaces and displays | [04](#launch-04), [17](#launch-17), [27](#launch-27), [29](#launch-29) |
| Compact layout, themes, type, High Contrast and text scale | [03](#launch-03), [13](#launch-13), [29](#launch-29) |
| Editing, IME, keyboard, pointer and scrolling | [13](#launch-13), [14](#launch-14) |
| Indexing, empty, denied and failed states | [15](#launch-15), [16](#launch-16) |
| Action Panel and footer hints | [16](#launch-16), [20](#launch-20), [21](#launch-21) |
| Optional Vim navigation | [28](#launch-28) |
| Screen reader, reduced motion and keyboard-only use | Each UI task, [16](#launch-16) for motion, [31](#launch-31) for the full pass |
| Menu bar: Open, Quit, Launch at Login, Clear, notices | [18](#launch-18), [19B](#launch-19b), [26](#launch-26) |
| Signed bundles, single instance, reopen, crash recovery, separate development data | [19](#launch-19), [19A](#launch-19a), [24](#launch-24) |
| Settings file with live reload | [25](#launch-25), [26](#launch-26), [28](#launch-28) |
| Demo mode and deterministic adapters | [02](#launch-02), [05](#launch-05), [13](#launch-13), [17](#launch-17) |
| Latency, idle and load targets | [30](#launch-30), [31](#launch-31) |
| macOS launch matrix, except files | [31](#launch-31) |

### Deferred

| Deferred work | Reason | Arrives with |
|---|---|---|
| [File Search](../plugin-file-search.md): prefix routing, `Message`, dedicated views, paging, previews, folder access and core tests 8, 15, 16, 18, 19 (18 is covered for app indexing in 08) | User scope | File Search |
| [Calculator](../plugin-calculator.md): `Answer`, Copy, variable prefix | User scope | Calculator |
| [CLI](../cli.md), [MCP](../mcp.md), [control socket](../protocol.md), `dwight explain` and external caller scopes | User scope | Each client |
| [Native plugin hosting](../plugins.md#host-requirements) and every other [plugin](../README.md#plugins) | User scope | Each plugin |
| [Confirmation](../core.md#confirmation), multi-step commits and core tests 24 and 25 | No action here needs approval | First such action |
| [List, Preview, Miller and Grid](../ui.md#layouts), `Mod+L`, `root_layout`, nested views and `Mod+[` | App Launcher has one layout and no view of its own | First second layout or view |
| App Launcher [later actions](../plugin-app-launcher.md#reveal-copy-or-manage-an-app): Quit, Force Quit, Hide, Restart, Copy | The spec puts Reveal first and leaves process contracts open | Follow-up after 21 |
| Paste and target-window inspection | No consumer; the specs require none here | Paste |
| Linux and Windows desktops | [macOS comes first](../architecture.md#platform-support); CI still tests shared code on Linux | Platform qualification |
| Settings and About windows | No screen design ([D17](#d17)) | Design |

Typing `fs abc` or `12 + 3` in this release searches app names for that text. Reserve those prefixes when their plugins register.

## Decisions and gaps

No release date or distribution channel was supplied. This plan assumes macOS first and no distribution before [LAUNCH-31](#launch-31).

### Blocking

| ID | What needs resolving | Blocks | Recommendation |
|---|---|---|---|
| <a name="d1"></a>D1 | The repository is in [design review](../README.md) and the roadmap waits for implementation approval. | All tasks | The maintainer confirms approval and this narrower scope. |
| <a name="d2"></a>D2 | Signing identity, bundle ID and minimum macOS version are not specified. Rune's bundler defaults to macOS 13, which Launch at Login also needs. | [19](#launch-19), [31](#launch-31) | Choose a permanent bundle ID and Developer ID before 19. Start at macOS 13 unless there is a reason to go higher. |
| <a name="d3"></a>D3 | Setup offers Change shortcut, but the specs never say where the choice is saved or how it interacts with `hotkey` in `config.toml`. | [27](#launch-27) | Save it in local data and never rewrite the dotfile. An explicit `hotkey` wins; setup then shows that source. |
| <a name="d4"></a>D4 | The targets require real 60 Hz and 120 Hz displays. Presentation timestamps from Rune also need checking on this hardware. | [31](#launch-31) | Name the test Mac and displays. Leave anything unavailable unmeasured. |

### Conflicts and gaps with a default

Work can start with these defaults. Changing one affects the listed tasks.

| ID | Conflict or gap | Default | Affects |
|---|---|---|---|
| <a name="d5"></a>D5 | The design caps the fixed surface at [440 px high and the panel's width](../../design/dwight-ui-design.md#51-layout-sizes) but also draws a shadow outside the panel, which would be clipped. | Panel keeps those dimensions. Add a transparent margin for the shadow. | [04](#launch-04), [29](#launch-29) |
| <a name="d6"></a>D6 | The fixed surface needs clicks to pass through its empty part. Rune documents that per region for overlays, not for its launcher-panel window. Both support non-activating keyboard input. | Prefer the overlay with region input. Record the comparison. | [04](#launch-04) |
| <a name="d7"></a>D7 | The core calls OS adapters but must not depend on `dwight-os`. The specs do not place the shared traits. | Traits and value types in `dwight-sdk`, implementations in `dwight-os`. | [05](#launch-05), [10](#launch-10), [12](#launch-12), [20](#launch-20), [22](#launch-22) |
| <a name="d8"></a>D8 | Retry is defined as repeating the query, which cannot fix a failed first app scan. | Retry also asks the failed source for one coalesced rescan. Typing never does. | [06](#launch-06), [11](#launch-11), [15](#launch-15) |
| <a name="d9"></a>D9 | The plugin spec lists an icon reference. The design shows monochrome tiles with initials and never says how real app icons look. | Initials only. Add icon loading after a design decision. | [05](#launch-05), [10](#launch-10), [13](#launch-13) |
| <a name="d10"></a>D10 | Explicit aliases must outrank history, but only commands declare aliases and this scope has no searchable command. | Leave the alias rank out until the first searchable command. | [07](#launch-07), [23](#launch-23) |
| <a name="d11"></a>D11 | The [inline threshold](../search.md#matching-a-large-catalog) needs hardware calibration. | Start at 2,000 rows, use a bounded worker above that and lower the threshold if stress tests miss budget. | [07A](#launch-07a), [08](#launch-08), [30](#launch-30), [31](#launch-31) |
| <a name="d12"></a>D12 | Compact rows are one line, yet duplicates need a location. The mockup also groups rows by section, which conflicts with one global ranking. Empty search has no design. | Show location in place of the kind label. No section headings. An empty query shows only header and footer. | [13](#launch-13), [29](#launch-29) |
| <a name="d13"></a>D13 | Specs define hover but not click. The HTML preview runs an item on double-click but is [not a contract](../../design/dwight-ui-design.md). | Click highlights and focuses results. It never runs an item. | [14](#launch-14) |
| <a name="d14"></a>D14 | Publication limits are required but not given, apart from 64 KiB per text field. | Start at 5,000 rows and 4 MiB per source. Reject the whole batch and report it. | [06](#launch-06) |
| <a name="d15"></a>D15 | Late failures go to the menu bar, with no design for how notices look or when they count as viewed. | Text entries at the top of the menu, cleared after it has been opened. | [18](#launch-18), [25](#launch-25), [26](#launch-26) |
| <a name="d16"></a>D16 | The example settings include unimplemented features. Rejecting them would break the documented file. | Ignore documented but unimplemented keys and log them. Reject unknown keys. | [25](#launch-25) |
| <a name="d17"></a>D17 | The UI spec refers to **Settings → Keyboard**, but no settings window is designed. | Use `config.toml` and the menu bar. | [25](#launch-25), [28](#launch-28) |
| <a name="d18"></a>D18 | Shortcut recovery relies on `dwight ui open`, which needs the deferred CLI. | Use Open in the menu bar or reopen the app. | [18](#launch-18), [27](#launch-27) |
| <a name="d19"></a>D19 | Release and development apps can run together, but only one can own `⌘ Space`. | Development builds default to `⌃⌥ Space`. | [04](#launch-04), [19](#launch-19) |
| <a name="d20"></a>D20 | Desktop grants can be denied in the core, but no screen grants or revokes them. | Grant App Launcher its declared permissions by default. Test denial through a hook. | [05](#launch-05), [15](#launch-15), [20](#launch-20) |

Assumptions that affect order: Rune stays at the pinned revision through 31, GitHub Actions remains available for both systems, and a maintainer can run real-desktop checks for 02 to 04 and for 12 onward, except 23. The Rune capabilities named here were read from its source at the pin, not run.
