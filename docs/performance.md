# Performance method

[Dwight docs](README.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Proposed targets and planned tests

How to measure Dwight, which load scenarios to run and where each target is defined. Every target is a proposal and unmeasured.

[Where targets live](#where-targets-live) · [Benchmark protocol](#benchmark-protocol) · [Scheduling decisions](#scheduling-decisions) · [Responsiveness under load](#responsiveness-under-load) · [Platform qualification](#platform-qualification)

## Where targets live

Each number has one owner: the doc that describes the work being timed. Establish baselines during [desktop qualification](roadmap.md#macos-launch-matrix). Document workloads and the reasons for any target change in that doc.

| Component | Headline workloads | Owner |
|---|---|---|
| Palette | Warm open, launch dismissal, edit to GPU submission and presentation, scrolling and layout changes, lazy text or code preview, hidden palette | [UI](ui.md#performance) |
| Root Search | Rank local apps and commands | [Search](search.md#performance) |
| Core | Activation to authorized adapter dispatch | [Core](core.md#performance) |
| Control API | Round trip on an established connection | [Protocol](protocol.md#performance) |
| CLI | `dwight calc "32% of 540"` from process launch to exit | [CLI](cli.md#performance) |
| MCP adapter | Tool calls through the resident | [MCP](mcp.md#performance) |
| Configuration | Startup and reload | [Configuration](configuration.md#performance) |
| Plugin SDK | Linked handlers and native transport | [Plugins](plugins.md#performance) |
| Whole system | Requirements that span components | [Architecture](architecture.md#performance) |

Plugin targets are for warm runs. Follow each link for all workloads, timing boundaries and failure checks.

| Plugin | Headline workload | Timed interval |
|---|---|---|
| [App Launcher](plugin-app-launcher.md#performance) | `term` against a catalog of apps and commands | Query submission to ranked results ready for display |
| [Calculator](plugin-calculator.md#performance) | `120 +` and `120 + 18%` in Root Search | Query submission to guidance or answer ready for display, measured separately |
| [File Search](plugin-file-search.md#performance) | Warm picker, known matches | Committed edit to first presented matching filename |
| [File Manager](plugin-file-manager.md#performance) | Enter a warm local directory | `→` keydown in Miller results to first presented page of current entries |
| [System Commands](plugin-system-commands.md#performance) | Commit one level in an app mixer | Action submission to authorized OS adapter dispatch |
| [Window Management](plugin-window-management.md#performance) | Left Half or Restore, two displays | Action submission to authorized desktop adapter dispatch |
| [Calendar](plugin-calendar.md#performance) | Filter the agenda to `review` | Query submission to filtered agenda ready for display |
| [Emoji and symbols](plugin-emoji-picker.md#performance) | First page of matches in the picker | Query submission to results ready for display |
| [GIF Picker](plugin-gif-picker.md#performance) | `wave` against local GIF names | Dedicated query submission to metadata ready, including queueing and policy, excluding decode |
| [Clipboard History](plugin-clipboard-history.md#performance) | Filter a full buffer | Filter receipt to matching rows ready for display |
| [Snippets](plugin-snippets.md#performance) | Fill one field used many times | Committed input to presented expansion |
| [Quicklinks](plugin-quicklinks.md#performance) | Resolve `a&b` in a URL query value | Open action submission to validated destination ready for dispatch |
| [AI Chat](plugin-ai-chat.md#performance) | Stop a streaming reply | Stop activation to active request invalidation |
| [Hello](plugin-hello.md#performance) | `HOL`, preview and choose over stdio | Start encoding query to decoded action outcome |

Compare like intervals. Returning a result to the core, presenting a frame and completing work in another app answer different questions.

### Separate dispatch from completion

Report adapter acknowledgement, observed focus, time to first token and other external delays separately. Measure from approval onward; report prompt time separately. Use one monotonic clock across processes or report separate spans.

### Failure paths

Use synthetic calendar, message and clipboard data. Simulate destructive actions and remote calls. Record fixtures and delays. Repeat with slow adapters, revoked access and superseded requests. Any stale result, leak or duplicate action fails.

## Glossary

**P95**:
The 95th percentile by nearest rank, computed from the measured iterations of one case. Report it with the count, median and failures.

**Warm run**:
A measurement taken after warming the case, with the warm-up iterations excluded.

**Preliminary run**:
A run with fewer measured iterations than the [benchmark protocol](#benchmark-protocol) requires.

**Input delay**:
Time from the OS event timestamp to the start of the input handler.

**GPU submission**:
The point at which the app submits a frame to the GPU. For search, this is the first frame containing current matches, excluding loading placeholders.

**Presentation**:
The actual appearance of that frame on the display, including compositor and refresh delay.

**Fixture**:
Fixed, versioned test data with known expected results, such as a directory tree with known matches.

Also used here:

- [Request stamp, submission, completion and unknown outcome](core.md#glossary). GPU submission is unrelated to handing an action to the OS.
- [Highlight and preview](ui.md#glossary)
- [Trigger prefix and frecency](search.md#glossary)

## Performance

### Benchmark protocol

Use release builds. Record machine, CPU, GPU, RAM, OS, refresh rate, scale, build and Rune revisions, enabled plugins, fixture and query set versions, index sizes and history state. Fix the clock for ranking. Use recording adapters for repeated external effects.

Warm each case, exclude warm-up and collect **at least 1,000 measured iterations** per latency case, variant, load, platform and refresh rate. Report counts, median, nearest-rank P95 and failures separately. Label smaller runs preliminary. Measure end to end directly; never sum percentiles. Mark unavailable presentation timing unmeasured.

**Trace each edit.** Measure input delay from the OS event timestamp to handler start. Trace input commit, routing, query submission, queue delay, publication, render wake, GPU submission and presentation. Distribute edits across the refresh interval, including just after vsync. Count lookups, plugin queries and child starts per `RequestStamp`, including replacements at unchanged text. Exclude query and result contents. Separate catalog and triggered latencies. Only current results count; an empty shell qualifies only for opening. Count timeouts and stale frames as failures.

### Scheduling decisions

The core runs local catalog matching within the [inline threshold](search.md#matching-a-large-catalog) and pure bounded arithmetic [synchronously inline](core.md#keeping-work-off-the-input-path) by default. This experiment checks that choice and calibrates the threshold.

On a real Mac at **60 and 120 Hz**, validate inline execution against a bounded worker for each workload separately. Hold the other path, renderer, fixtures and input timings fixed. Run idle and during catalog refresh.

1. **Catalog.** Run the inline `nucleo-matcher` path with its [matching rules](search.md#matching-a-large-catalog). Compare it with exhaustive ranking and with a bounded worker, using identical policy filtering, scoring, in-memory history, result cap and [tie-breaking](search.md#ranking-and-fallback-actions). Offload catalogs above the calibrated threshold to the worker. Measure higher-level `nucleo` separately to isolate its scheduling costs. Include 500-row baselines, broad matches, long Unicode fields and stress fixtures above the inline threshold.
2. **Arithmetic (when Calculator is implemented).** Run the [shared pure bounded evaluator](plugin-calculator.md#arithmetic) inline and validate it against a bounded worker. Measure guidance (`120 +`), complete answers (`120 + 18%`) and worst-case valid and rejected expressions separately. Check exact digits, guidance and errors.

Replay `term` with `Enter` **0, 5, 10 and 25 ms** after the final edit event, with pending activation off. Keep the [fresh press after early Enter](ui.md#fast-typing-and-activation) for async routes and unseen frames. Schedule input independently of handler progress. Report input delay, missed frames, required repeat presses, wrong launches and end-to-end presentation per condition. Measure uninterrupted presentation separately if activation dismisses the palette.

**Validate and calibrate per workload.** Retain inline execution where stress causes no input delay regression or missed frames and each of these targets holds:

- [local ranking](search.md#performance), or [guidance and answers](plugin-calculator.md#performance) for arithmetic
- [GPU submission and presentation](ui.md#performance) at 60 and 120 Hz

Any lost input, stale activation, wrong launch, ranking or arithmetic mismatch fails. If stress benchmarks exceed a target, calibrate the worker offload threshold downward. Move expensive cases to bounded workers without truncating valid input or skipping candidates.

### Additional measurements

- Separate cold startup, first run after install or update, catalog refresh, uncached reads and concurrent provider load. For files, record tool versions, fixture size, coverage and verification time. On macOS measure `fd` startup, first paths, full listing, Nucleo matching and peak memory separately. Include 64 KiB local UTF-8 previews.
- Measure pure CLI calculation with the app stopped. Time `dwight search term --json` against a warm app from process launch through connection, peer checks, policy, ranking, output and exit.
- Only if considering [service extraction](architecture.md#when-to-extract-a-service), compare embedded and local RPC with identical rendering, ranking, history and edits. Measure presentation, cold startup, total RSS, idle wakeups and recovery after killing either process. Repeat during external search.

## Testing

Functional cases live in the Testing section of the doc that owns the behavior. Select the cases for the [current objective](roadmap.md#integration-checks). Tests for other plugins and clients apply when those consumers are implemented. Use [test adapters](architecture.md#shared-code-and-native-adapters) for correctness and real desktop builds for latency.

### Headless comparisons and desktop checks

Pin fonts, locale, scale, fixture data and animation clock for headless tree and image comparisons. [Scenes](../apps/dwight-ui/README.md) do this with bundled fonts and a software renderer. Trees must match on macOS and Linux; images are compared on macOS 15 only, because each OS draws text differently. On real desktops, verify shortcut registration, focus restoration, IME input, screen-reader announcements and reduced motion.

### Responsiveness under load

Compare each case with idle. Report P95, change from baseline, missed frames and failures. The [opening, dismissal and presentation](ui.md#performance) and [local ranking](search.md#performance) targets still apply; "within target" below refers to them. Time catalog rebuilds separately.

| Case | Procedure | Required observation |
|---|---|---|
| Delayed source | Stall a source for 250 ms. Open and immediately type `term`. | `open_session` returns synchronously. Opening stays within target. Focus, caret and IME work; all four characters arrive once. Time delayed data separately. |
| Slow launch | Submit immediately and delay completion by five seconds. Reopen Dwight before delivering success or failure. | One dispatch, dismissal within target, no false timeout and no change to the reopened palette. Measure OS submission and actual startup separately. |
| Unresponsive foreground app | With no target-dependent features assert zero window inspections. For Paste, stall inspection for two seconds. Open Dwight, type, dismiss and reopen over a different window. | Opening and typing stay within target. After the [inspection deadline](architecture.md#opening-the-palette) the target stays unresolved. No late result enables Paste, moves the palette or redirects placement. |
| Busy adapter | Saturate preview delivery and compute workers, then cancel a read and issue a permitted Copy using a test adapter. | Input and cancellation progress. Record adapter queue delay and action completion independently. Withhold the Copy acknowledgement: at the default [adapter deadline](core.md#desktop-adapters) return `outcome_unknown` without replay. |
| Many registered commands | Register 1, 10 and 100 private search commands. Type `term` with 40 ms between edits, then pause for one second. Repeat with a miss. | One local lookup per committed edit. Zero plugin queries, backend reads or child starts, even after the pause. Record P95 for each registry size. |
| Slow system search | Stall a provider, switch from `fs abc` to `term` and launch. Deliver late output during cancellation. Repeat with the tool unavailable. | Local ranking and launch stay within target. No late page, fallback search, orphaned process or file entries in the catalog. Measure cancellation delay. |
| macOS picker reuse | Type `fs re` through `fs readme`. Delay the only match 500 ms. Repeat with navigation before a better match, a capped listing, dismiss-and-reopen within the idle TTL and a miss. | Show progress within the [initial feedback target](plugin-file-search.md#performance), then the hit without another edit. Freeze order on interaction. One listing across edits, Update results, Back and warm reopen within the [idle TTL](plugin-file-search.md#macos-picker); zero `rg` calls. Rescan starts one more. Report caps and verify immediate disposal on revocation, root/exclusion change, memory cap, TTL expiry or quit. |
| Slow verification | Stall target verification for 500 ms. Type after `Enter` while verification is pending. | Input stays responsive. Invalidation wins, no OS call occurs and the operation settles once. Measure lock hold time separately from I/O. |
| Changing result height | Alternate one, eight and zero compact rows every 80 ms. Render `compact` height changes inside a fixed max-bounds transparent overlay surface (resizing the native window and swapchain only on explicit layout switches or display changes). Compare immediate versus spring resizing at 60 and 120 Hz. | Search stays anchored. Count missed frames, input delay and swapchain reallocations (expect zero per-keystroke swapchain reallocations across compact height changes). Keep immediate resizing as the default. |
| Stale system results | Return deleted, renamed, duplicate and excluded entries alongside valid hits. Repeat with known gaps in coverage. | Preserve provider order for verified hits only. Report verification cost and coverage separately. Service errors never appear as an empty search. |
| Exclusive routing | Submit `fs 2+2`, then `term`. Deliver the file page late and add a new matching app. Repeat with a disabled prefix, a timeout and an empty file result. | One filename request when authorized, zero calculator calls. No secondary search on failure. The local list and highlight stay fixed; the new app appears on the next search. Revocation still removes affected rows immediately. |
| Rapid navigation | Move every 15 ms across 64 KiB text previews while another provider responds late, then stop. | Selection tracks input locally. Only the final stable selection triggers a lazy fetch. Measure from that selection, including dwell. |

### Platform qualification

Run shared Rust and SDK tests on macOS and Linux. Exercise the same host-operation contracts with fake adapters for success, missing support, revoked consent and service loss.

Before declaring Linux desktop support, test GNOME Wayland, KDE Plasma Wayland and an X11 session separately. Record distribution, architecture, desktop/compositor and portal versions. Publish each capability as supported, limited, unsupported or untested, including manual alternatives. A successful headless build alone does not qualify a desktop.
