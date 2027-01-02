# Dwight architecture review

**Design proposal · `b81322f`.** This review combines two independent Opus 5.6 xhigh assessments with GPT-6.3 Astra’s recommendations. The [specification](spec.md), [guides](docs/README.md) and [roadmap](docs/ROADMAP.md) remain authoritative. These proposals await approval and performance testing.

Both reviewers found residual remote-client complexity in the embedded core. The design calls for direct Rust calls, yet the palette would wait for a session, replay input and send selected values through handlers that return them to the host. **Four priorities:** make common actions declarative, benchmark inline local work, shrink the plugin contract and give the UI control of presentation.

## What stays

Keep [one resident app](docs/ARCHITECTURE.md#resident-desktop-and-shared-core), Rune only in `dwight-ui`, a portable core, and one Rust SDK for linked built-ins and supervised native executables. The shared lifetime means quitting interrupts indexed work. [Revisit a service](docs/ARCHITECTURE.md#when-to-extract-a-service) if that work must survive logout or measured contention persists despite bounded workers.

### Minimal palette flow

1. Open a fresh local session. Accept typing immediately. Route each nonempty committed edit once through the [command registry](docs/CORE-DATA-MODEL.md#command-registration).
2. Try [literal prefixes first](docs/SEARCH.md#routing-a-query). Strip the token and space once: `fs 2+2` sends `2+2` only to File Search. Next try the resident’s variable prefix: a leading number, optional spaces and `+`, `-`, `*` or `/`. Calculator receives the whole expression. `12 +` shows “Enter a number to add” with no action. A reserved route stays exclusive even when disabled, denied, incomplete, empty or timed out.
3. Otherwise `12` or `term` searches the permitted local catalog. **Zero fanout**, including after a pause or miss. Linked sources [publish validated replacements atomically](docs/CORE-DATA-MODEL.md#app-catalog), independently of typing. Native discovery uses manifest metadata. Private indexes stay with their plugins.
4. Publish one current result with immutable actions. Enter selects the exact displayed item. Recheck caller permissions and target before acting. A refresh cannot substitute a neighbor.

## Recommended changes

### 1. Bind common effects directly

Replace the [pass-through `execute` round trip](docs/CORE-DATA-MODEL.md#dispatch) with authorized effects on shared rows: `Copy` binds the displayed text, `LaunchApp` binds installation ID and version, and `Open` binds a resolved, scoped target. The host retains the values privately; the UI selects by identity. This removes argument echo checks. Keep declaration, grant, confirmation and adapter checks, including the installation check on disk. Keep `LaunchApp` internal.

Use a plugin-defined `run` only for actual plugin work, such as applying a reviewed plan. Add a native [`host.call`](docs/PLUGINS.md#copying-text-from-a-native-plugin) when a handler must consume a host result **before** it can finish. For simple effects the host can report failure directly. Dismiss only the current palette after clipboard acknowledgement or [OS launch submission](docs/plugins/APP-LAUNCHER.md#launch-handoff).

### 2. Measure the input path before choosing a scheduler

Both reviews prefer inline work if safe. The [current benchmark](docs/PERFORMANCE.md#benchmark-protocol) starts with workers and excludes inline Calculator work. Extend it with two independent comparisons:

- Run synchronous `nucleo-matcher` inline and on a bounded worker with identical filtering, scoring, history and tie-breaking over 500 rows. Higher-level `nucleo` includes scheduling; measure that separately to isolate queueing.
- Compare only the shared, pure [bounded arithmetic evaluator](docs/plugins/CALCULATOR.md#phase-1a-arithmetic) inline versus on a worker. Include guidance, complete answers and worst-case valid and rejected expressions. Keep arbitrary plugin handlers, slow queries, I/O and decoding asynchronous.

On a real Mac at 60 and 120 Hz, replay `term` then Enter at 0/5/10/25 ms with pending activation off, idle and during refresh. Include long Unicode fields, broad matches and larger catalogs. Follow the warm-up and sampling protocol. Record input delay, missed frames, repeat presses, wrong launches and end-to-end presentation.

Prefer inline per workload only if it improves responsiveness without delaying input, missing frames under stress or violating [P95 targets](docs/PERFORMANCE.md#latency-and-resource-targets): ranking under 5 ms, GPU submission under 12 ms, presentation under 35/25 ms at 60/120 Hz. Any lost input, stale activation or ranking mismatch fails. Move expensive cases to workers; never truncate valid input or skip candidates to meet a budget.

### 3. Keep the local session small

Make [opening](docs/ARCHITECTURE.md#opening-the-palette) synchronous and limited to constructing a concrete Rust session over ready memory. Navigate immediately to local state; load data asynchronously. Keep IME, caret and focus responsive even if a source stalls. This removes the need for [remote-style session messages](docs/PROTOCOL.md#session-state-and-streaming), draft replay and [navigation buffering](docs/PROTOCOL.md#action-effects-and-navigation).

Publish whole immutable snapshots with bindings in one step. Include cosmetic badges without a separate channel or binding change. Coalesce redraws only; deliver every action settlement. Introduce patches, preview chunks or text deltas when measured copy cost, media size or streaming requires them. Keep 1a’s fresh press for early Enter. Revisit [pending Enter](docs/PALETTE.md#fast-typing-and-activation) and `local_complete` only if repeated presses remain a measured problem; deferral changes the 1b plan.

### 4. Simplify identity without changing what Enter means

Of the [nine counters](docs/CORE-DATA-MODEL.md#identities), collapse session, view, revision and job tracking where possible into one fresh request stamp per attempt, including replacement at the same edit. Retire old request and registration handles. Keep independently invalidatable source snapshots, binding lifetimes, policy, operations that outlive dismissal and history clears. A request stamp alone cannot guard them.

**Reviewer suggestion:** make accepted Enter final despite later edits, accept a restored row by action equality and simplify commit to a single use. **Recommendation:** simplify the mechanism only. Until explicitly approved, preserve these [commit guarantees](docs/CORE-DATA-MODEL.md#commit-exactly-once):

- Withdrawal ends the selection even if identical values return. A cosmetic change preserves it. Edits, dismissal, replacement or revocation before commit cancel the action.
- Serialize invalidation with final revalidation of the live binding, exact target, grants, desktop and deadline. Consume one permit immediately before the mutation. Independent native mutations commit at dispatch.
- Expiry before execution gives `timeout`; uncertain execution gives `outcome_unknown`. Never replay. A late reply cannot close a newer view.

### 5. Share data and let the UI present it

Use one [row model](docs/PLUGINS.md#view-model) for published and queried items. Return exactly one of ordered rows, an answer with its action, or a non-actionable message. Allow optional supported layout hints. Let the UI [switch layouts](docs/PALETTE.md#layout-resolution) while preserving text and selection. Requery only when data needs change: Miller columns need hierarchy and parent data; changing list density needs none.

### 6. Reduce declarations and host responsibilities

Group identity, discovery fields, prefixes, actions and permissions in one [command registration](docs/PLUGINS.md#root-search-strategies). Infer catalog search from a source and triggered search from a prefix. Rank catalog rows locally, preserve provider order and display answers directly. Use host deadline defaults. Omit redundant strategy, ranking, query `scope` and stream flags until behavior depends on them. Caller scope always applies.

**Reviewer suggestion:** drop `min_chars`, separate trigger consent and repeated capability declarations. **Recommendation:** derive duplicate declarations where unambiguous. Keep minimums before expensive dispatch, local approval per third-party command and prefix, and independent scoped checks before discovery, matching, dispatch and delivery, including caches. Trust alone must never route private text.

Keep feature state, watchers and indexes in plugins. Inject narrow [typed OS services](docs/PLUGINS.md#typed-host-operations) through enforced host policy. Prefer a [per-plugin directory](docs/CONFIGURATION.md#settings-and-local-data) until shared atomic storage semantics justify `Store`; native code remains unsandboxed. For small catalogs, mark dirty during scans and rescan before publishing. Adopt incremental reconciliation if repeated scans delay publication or cost too much under churn.

## Boundaries worth keeping

**CLI and native transport.** Call shared pure arithmetic directly, including over SSH. Start with fixed, validated [control methods](docs/PROTOCOL.md#connection-and-initialization) for resident operations. Add generic `invoke`, schemas and a headless dispatcher when the first independently declared command needs them. Start [native stdio](docs/PLUGINS.md#native-transport-and-example) with one active request and an independently responsive cancellation reader. Add multiplexing for demonstrated concurrency needs and negotiation for differing feature sets. Preserve executable and manifest approval, launch integrity, bounded frames, deadlines, cancellation and restart limits.

**Security.** Reviewers suggested deferring signing checks for unprotected same-user traffic and using app-only confirmation. Same-user credentials allow impersonation; app-only prompts would require desktop access for confirmable SSH calls. Retain the strongest qualified [mutual peer checks](docs/PROTOCOL.md#local-peer-identity) without downgrade, verified peers and [headless consent](docs/CONFIGURATION.md#headless-consent) for protected data, and the [interactive CLI challenge](docs/CLI.md#arguments-output-and-confirmation) bound to one connection and unchanged arguments. Desktop and MCP confirmation stays in the app.

**History.** Reviewers suggested atomically replacing a small file and learning on submission. Submission can precede failure. Keep SQLite pending measurements of startup, rewrite cost, recovery and durable clear at realistic sizes. Learn once on confirmed `Opened` for eligible desktop selections. Preserve [clear and disable semantics](docs/CORE-DATA-MODEL.md#learn-save-and-clear): invalidate outstanding learning immediately; clear also removes persisted data and prevents queued writes restoring it. CLI never trains; MCP neither reads nor trains.

**Workspace.** Consider merging shared protocol data into the SDK until a consumer needs a dependency-light types crate. Postpone [runtime and MCP crates](docs/ARCHITECTURE.md#cargo-workspace) to their consumers. `dwight mcp` could share CLI packaging only if caller identity and policy remain distinguishable.

## Clarifications for a future documentation pass

| Tension in the current plan | Proposed resolution |
|---|---|
| [Changed bindings are invalidated](docs/CORE-DATA-MODEL.md#running-a-query), but the [launch example](docs/CORE-DATA-MODEL.md#example-launch-during-a-refresh) gives the replacement a new generation. | Invalidate immediately. Keep the replacement unselectable until a fresh search; never transfer the pin. |
| [Desktop metadata](docs/SEARCH.md#how-the-core-index-works) duplicates catalog publication. | Fold `PublishMetadata` into `PublishCatalog` with host-enforced desktop-only visibility, opted-in IDs, titles and keywords only, and immediate withdrawal on opt-out. |
| [View commands require `query`](docs/PLUGINS.md#commands-views-and-host-operations), yet [App Launcher](docs/plugins/APP-LAUNCHER.md#catalog-publication) only publishes in 1a. | Require a query handler only for an actual query route or dedicated view. |
| [Startup-only configuration](docs/CONFIGURATION.md#example-configuration) leaves [live disable tests](docs/plugins/APP-LAUNCHER.md#acceptance-cases) without a clear 1a entry point. | Exercise revocation through a test hook in 1a; specify a user-facing path with 1b reload. |
| Routing rules recur in the [spec](spec.md#51-root-search--app-launcher), [architecture](docs/ARCHITECTURE.md#resident-desktop-and-shared-core) and SDK. | Make [Search](docs/SEARCH.md#routing-a-query) canonical; link from summaries and keep registration constraints in the SDK. |

## Suggested staging

- **[0](docs/ROADMAP.md#phase-0-rune-and-platform-feasibility):** Validate signed Mac launch, focus, exact installation and Copy. Compare input paths and record failures.
- **[1a](docs/ROADMAP.md#phase-1a-daily-driver-mvp):** Two linked plugins, compact snapshots, declarative actions, SQLite history, pure CLI calculation and native reopen. Exercise [invalidation and commit races](docs/CORE-DATA-MODEL.md#invariants-to-test).
- **[1b](docs/ROADMAP.md#phase-1b-expanded-launcher--diagnostics):** Qualify peers, add scoped CLI search, explain and launch, reload and secondary actions. Review rapid Enter evidence.
- **[2](docs/ROADMAP.md#phase-2-native-plugin-hosting-and-sdk-validation):** Validate supervised plugins, static discovery, prefix approval and linked/native Hello parity for supported operations.
- **[3+](docs/ROADMAP.md#phase-3-file-navigation-and-previews):** Let files and previews drive hierarchy and paging, MCP drive external authorization, and utilities drive streaming. Reassess deferred SDK features against real consumers before stabilization.
