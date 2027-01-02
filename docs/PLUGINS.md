# Rust plugin SDK

[Dwight docs](README.md) · [Glossary](domain.md) · Proposed

Start with [command registration](#root-search-strategies), follow [Hello](plugins/HELLO.md) through a query and a choice, or explore the [planned built-ins](plugins/README.md).

## Public API and deployment

`dwight-sdk` initially owns the Rust `Plugin` trait, shared request, result, action and error types, declarative builders and the native entry point `dwight_sdk::serve(plugin).await`. Only data and stable IDs cross a process boundary. Rune, callbacks, OS handles and Rust ABI types stay local.

### Planned deployment

`dwight-ui` links first-party built-in modules (`app-launcher`, `file-search`, etc.), which consume typed `dwight-os` adapters directly while sharing `dwight-sdk` view, row and action types. `dwight-core` owns one command registry and its local search catalog and calls linked handlers directly. The resident supervises approved third-party native executables over [stdio](#native-transport-and-example). The [control API](PROTOCOL.md) is separate.

### SDK consumers

| Consumer | Required capabilities |
|---|---|
| [App Launcher](plugins/APP-LAUNCHER.md) | Publish stable rows; bind launch and Reveal to the selected installation. |
| [File Search](plugins/FILE-SEARCH.md) | Query the [system search provider](plugins/FILE-SEARCH.md#system-search-providers) on explicit use. Publish results as they arrive. Supply supported filters, hierarchy, pages and previews. |
| [Calculator](plugins/CALCULATOR.md) (deferred) | Supply guidance or an answer with Copy. |
| [Hello](plugins/HELLO.md) (deferred) | Compare linked handlers with supervised native execution. |

<a name="root-search-strategies"></a>

## Command registration

**Register each command once.** In `@builtin/app-launcher:open:launch`, `@builtin/app-launcher` identifies the plugin, `open` the command and `launch` its action. The installation is an item. Use [canonical IDs](CLI.md#command-and-action-ids) for grants and stored references.

The registration groups name, title, optional aliases and keywords, prefix and minimum input, actions, permissions and optional layout hints. Attach the actual source and handlers at registration:

| Supplied by command | What Dwight does |
|---|---|
| Discoverable metadata | Match permitted titles, aliases and keywords locally, including from native manifests without starting a child. Selection must open a view or collect input. |
| Linked source | Accept validated replacements via `PublishCatalog`. Rank permitted rows locally. A publisher alone needs no query handler, and its title is not searchable because selecting it would do nothing. |
| Prefix or dedicated view | Require `query`. Keep its row order or show its answer or message directly. Provider selection stays with the plugin. |

[Search](SEARCH.md#routing-a-query) defines routing. A literal `prefix` is one nonempty, case-sensitive token without whitespace followed by one ASCII space. Reject conflicts, including with reserved prefixes. Only the resident can add the fixed [variable prefix](plugins/CALCULATOR.md#how-expression-recognition-works) to Calculator. Native declarations accept literals only.

Require separate local approval for each third-party command and effective prefix, independent of binary trust, resource grants and MCP exposure. Keep disabled or denied prefixes reserved. Check `min_chars` in grapheme clusters on the routed argument before dispatch. The host sets deadlines including queueing and caps result counts. A registration can request a longer deadline within the host's limit, as [content search](plugins/FILE-SEARCH.md#find-a-name-or-search-inside-files) needs. No plugin receives ordinary root typing.

In this [File Search](plugins/FILE-SEARCH.md#command-registration) excerpt all three commands have dedicated views. Only **Search Files** has a shortcut. `default_layout` applies to a dedicated view; `fs ` results in Root Search stay in `compact`. Miller columns are a separate directory destination, so no search command lists them:

```toml
[[commands]]
name = "search-files"
title = "Search Files"
keywords = ["filename"]
prefix = "fs "
min_chars = 2
limit = 20
capabilities = ["fs:index"]
default_layout = "preview"
supported_layouts = ["preview", "list", "compact"]

[[commands]]
name = "search-file-contents"
title = "Search File Contents"
keywords = ["contents", "text"]
min_chars = 1
limit = 100
deadline_ms = 2000
capabilities = ["fs:read"]
default_layout = "preview"
supported_layouts = ["preview", "list", "compact"]

[[commands]]
name = "search-folders"
title = "Search Folders"
keywords = ["directory"]
capabilities = ["fs:index"]
default_layout = "preview"
supported_layouts = ["preview", "list", "compact"]
```

**Validate before discovery.** Reject duplicate IDs within their scopes, external claims to `@builtin/` or `@core/`, missing required handlers, unknown capabilities and unsupported effects. [Retire registrations](CORE-DATA-MODEL.md#command-registration) on disable. Re-enabling creates a fresh registration.

**Actions and grants.** Declare each action's ID, title and effect or plugin work, including any destructive behavior and required confirmation description. Derive required capabilities from unambiguous declarations (`Copy` requires `clipboard:write`); state additional read, resource and action requirements explicitly. Show the complete requirements at approval. Declarations grant nothing. Reject undeclared actions, uncovered arguments and attempts to weaken host checks. Use [scoped capabilities](README.md#permissions): `network:rates` only covers rates; reserve `network` for general access and `shell:exec` for explicit process execution.

## Commands, views and host operations

The host supplies a request-local `Context` with command, deadline, cancellation and permitted resources. It derives caller identity, scope and grants independently of plugin input. Reads have no mutation authority.

| Handler | When needed | Result |
|---|---|---|
| `query(ctx, query)` | Routed text or a dedicated view, with a result limit, validated filters and an optional page cursor | One read-only [result](#view-model). A linked handler may publish further whole results for the same request. |
| `run(ctx, action)` | Plugin logic, e.g. composing Hello's greeting or applying a reviewed file plan | Typed outcome or error for the exact bound action, item or view and validated inputs |
| `preview(ctx, token)` | Lazy preview | Bounded read for the selected item and version |

Simple effects need no `run`. The core resolves the private binding and calls the authorized adapter directly. [Fixed control methods](PROTOCOL.md#connection-and-initialization) validate their own inputs and outputs. Registration alone never exposes a command to [MCP](MCP.md#authorization-and-confirmation). Defer generic invocation, schemas and a headless dispatcher until an independently declared command needs them.

### View model

Publish exactly one of:

- **`Rows`** — ordered items, possibly empty. Catalog publication and query replies share `Row`: stable ID, title, optional subtitle and icon, keywords, cosmetic badges and ordered declared actions.
- **`Answer`** — one selectable result with expression, displayed value and its actions. Calculator binds `Copy` to the exact formatted text.
- **`Message`** — guidance or a diagnostic, e.g. “Enter a number to add” for `12 +`. No item, action or focus target.

Report whether the result is loading, partial, complete or failed, with a typed reason. The core adds that [phase](CORE-DATA-MODEL.md#snapshot-contents) to the snapshot and offers matching recovery controls, such as Retry or Rescan, from a fixed host set. They are separate from `Message`, and plugins cannot define or label them.

**Progressive results.** Only linked handlers can publish more than once per request. The core assigns rising sequences, adds late matches until the user interacts, then [keeps the displayed order](CORE-DATA-MODEL.md#running-a-query). For filename search the 50 ms budget covers initial feedback. Apply the [picker limits](plugins/FILE-SEARCH.md#macos-picker) independently. Extend progressive delivery to native plugins when one needs it.

Later, `Rows` can group items and offer registered view-wide actions even when empty, such as [File Manager](plugins/FILE-MANAGER.md) Parent or [Chat](plugins/AI-CHAT.md) Send. These actions use the same [private binding lifetime checks](PROTOCOL.md#action-validation-and-errors) as row actions. `Message` is never actionable.

Validate a contribution as a unit. Require unique item IDs and distinct action references owned by the command. Limit action text, opaque targets and versions to 64 KiB each in UTF-8. For larger data bind a versioned reference that can be resolved exactly or rejected. Publish the snapshot and [private immutable bindings](CORE-DATA-MODEL.md#actions) together. The UI selects with one opaque `SelectionHandle` per offered action. Resolve primary and secondary slots before filtering; leave denied shortcuts empty.

The UI [chooses a layout](PALETTE.md#layout-resolution) and keeps text and selection on a local switch, without a query. Opening a folder in Miller columns is navigation and loads its parent and child rows. File `Rows` can supply a next cursor when supported. Validate filters and bind cursors to query, sort, provider result set and caller scope. A page appends to the current request and never retires rows already shown. Restart paging on invalidation. Read at most 64 KiB of a text preview, from the start or around a match, and mark truncation. Bound other media before decoding; default to metadata above 16 MiB. Key memory caches by scope, item, version and renderer settings; evict on change, revocation or session end.

Later keep form drafts and dragging local. Revalidate committed fields and resolve submitted values outside search. Add patches, media chunks or ordered chat deltas when a consumer demonstrates the need.

### Typed host operations

First-party linked built-in modules (`app-launcher`, `file-search`, etc.) consume typed `dwight-os` adapters directly (still injected as traits so tests can supply fake adapters) while sharing `dwight-sdk` view, row and action types. Keep feature state, watchers, private indexes and caches in the module, with its own [data directory](CONFIGURATION.md#settings-and-local-data) for persistence. Start with a dirty flag and rescan before publishing a small catalog if changes arrived during a scan (debouncing and coalescing watcher events first). Introduce incremental reconciliation only if churn warrants it.

Concentrate capability and policy enforcement at real trust boundaries—OS/TCC permissions, user-configured roots and exclusions, external CLI/MCP callers over `control.sock`, destructive confirmations and future unsandboxed third-party native plugins—rather than capability-checking trusted first-party Rust code against itself. Bind operations to a live request or scoped, cancellable job with a deadline. Enforce declarations, availability, resource scope, grants, consent and external [peer checks](PROTOCOL.md#local-peer-identity) at those boundaries, including cached results. Resolve [confirmation](PROTOCOL.md#action-validation-and-errors) before any destructive handler runs. A plugin cannot grant approval or prompt mid-handler.

| Effect or service | Authority and result |
|---|---|
| `Copy(text)` | `clipboard:write`; wait for clipboard acknowledgement. |
| `Open(target)` | `os:open` plus grants for the resolved, scoped target. Recheck it at use. |
| Paste | `os:paste` and necessary clipboard grants; verify the original destination. |
| Internal `ListApps`, `WatchApps` | `os:apps:read`; scoped records and cancellable change notifications. |
| Internal `PublishCatalog` | Registered linked source and current read grants; atomically replace [that source's rows](CORE-DATA-MODEL.md#app-catalog) under host visibility and size limits. |
| Internal `PublishStatus` | The same source and grants; replace running badges by item and version without touching the catalog, matching data or bindings (skips UI snapshot updates while hidden). |
| Internal `LaunchApp(app_id, version)` | `os:apps:launch`; verify the exact installation on disk just before [commit](CORE-DATA-MODEL.md#commit-at-most-once), without a lock. Acknowledge [OS submission](plugins/APP-LAUNCHER.md#launch-handoff) separately from completion and focus. |
| Internal `RevealApp` | `os:open` plus grants for the verified installation; report submission to the file manager, which may not confirm the selection. |
| Internal `ListNames(roots, exclusions, kinds, limits)` | `fs:index`; stream file and folder names under approved roots. |
| Internal `SearchContents(roots, exclusions, term, limits)` | `fs:read`; stream matching paths and lines under approved roots. |

`dwight-os` implements `ListNames` and `SearchContents`. It builds the fixed helper arguments, launches the bundled binary under [host policy](plugins/FILE-SEARCH.md#macos-picker), enforces limits and terminates and reaps the process on cancellation. File Search owns the rest of the `fd`, Nucleo and ripgrep integration: choosing the mode, parsing records, matching, paging and the picker. It receives no `shell:exec` grant.

Scope app discovery, publication, launch, Reveal and each file operation separately. Native plugins may offer public effects; they cannot access internal services or publish catalogs. Never index arbitrary replies, previews or entered text. For Snippets and Quicklinks restrict `PublishCatalog` to desktop-only, opted-in IDs, titles and keywords. Withdraw immediately on opt-out. Keep templates, bodies and field values private.

Add narrowly scoped services with their consumers, including [file selection and reviewed mutations](plugins/FILE-MANAGER.md#shared-file-services), [window placement](plugins/WINDOW-MANAGEMENT.md) and [desktop utilities](DESKTOP.md). Define argument checks, capabilities and results before exposing an operation.

### Acceptance examples

For File Search, `search file` matches command titles locally. `fs a` shows guidance. Only `fs abc` invokes the filename handler in this sequence. Check [cancellation, revocation and stale pages](plugins/FILE-SEARCH.md#acceptance-cases).

1. `dwight calc "32% of 540" --json` calls the shared pure evaluator directly, even over SSH. Expect `{"value":172.8}` with no clipboard access. In the palette, `Enter` selects the answer's existing `Copy("172.8")` binding. Dismiss only after acknowledgement. Denial leaves the answer visible. Test the [arithmetic vectors](plugins/CALCULATOR.md#arithmetic).
2. `term` matches App Launcher's published Terminal row locally. `Enter` uses its exact ID and version. A failure before submission keeps the palette open; a later one appears in the menu bar. CLI launch resolves its own installation and uses the same checks. Test [refresh and launch races](plugins/APP-LAUNCHER.md#acceptance-cases).

## Native transport and example

Use JSON-RPC 2.0 over stdio. Prefix UTF-8 frames with a four-byte big-endian length. Reject lengths above 8 MiB before allocation. Reserve stdout for frames and stderr for diagnostics.

1. After [trust and launch checks](#host-requirements), `plugin.initialize` supplies only that plugin's validated settings and data directory. Use a fixed contract. Grant checks remain live.
2. Send one active request per child: `plugin.query`, `plugin.run` or later `plugin.preview`. Use unique request IDs, serialize writes and keep the cancellation reader responsive independently of handler execution. Retain at most one latest replacement query at the host. A queued request's deadline still runs.
3. Forward `$/cancelRequest` by ID for obsolete reads or uncommitted work. Signal cancellation, drop obsolete queued work and settle once. Ignore late reads. Stop waiting at the deadline. Send new work only after the handler exits or the supervisor restarts an unresponsive child after bounded grace. Acknowledged cancellation does not count as a crash. An [independent native mutation commits at dispatch](CORE-DATA-MODEL.md#commit-at-most-once). Never replay it.
4. Use [typed errors](PROTOCOL.md#action-validation-and-errors). Ignore unknown optional fields. Reject unsupported required behavior or actions with `unsupported_feature` before applying them.

A query and a preview share the one active request, so a preview that ignores cancellation can make the next keystroke's query time out. Cancel the preview before queueing that query. Measure this case with [Hello](plugins/HELLO.md) before fixing the protocol, and add a second read slot only if it misses the deadline. Defer other multiplexing and feature negotiation until real concurrency or differing feature sets require them.

### Copying text from a native plugin

A native query returns a row with a declared `Copy(text)` action. The resident keeps the binding, checks the selection and grant, then writes through the originating desktop. The host reports failure directly. Add a reverse call only if a handler needs a host result to finish.

![The plugin returns a bound Copy action. On selection, the core authorizes the write and waits for desktop acknowledgement.](images/plugin-host-call.svg)

## Host requirements

- **Discovery:** Load `plugin.toml` from the [local plugin directory](CONFIGURATION.md#settings-and-local-data). Select a compatible `[targets]` build by Rust target triple, including Linux libc ABI. Keep command IDs and protocol consistent across builds. Missing builds affect only that plugin.
- **Trust:** Native code runs unsandboxed with the user's OS privileges and may exercise the app's OS consent. Warn on approval. Keep hosting disabled until [attribution and launch integrity](ROADMAP.md#qualification-by-capability) are qualified. Bind approval to plugin ID, executable and manifest contents. Changes require reapproval except executable rebuilds in explicit local development mode. Manifest changes always require approval. On expiry stop the process and revoke grants.
- **Launch:** Only the resident's supervisor starts children. Execute the exact approved bytes with the reviewed manifest; fail closed if either can be substituted. Use a minimal environment, `data/<plugin-id>/` as working directory and only protocol and diagnostic descriptors. Never inherit a control connection or app credentials. Independent connections face the same [peer checks and limits](PROTOCOL.md#local-peer-identity). Development builds use separate development data.
- **Isolation:** Bound restarts, deadlines and idle lifetime. A failed child leaves other providers available. Linked I/O and async handlers cooperate with cancellation on [bounded workers](ARCHITECTURE.md#keeping-work-off-the-input-path). Local catalog matching (within the inline threshold, e.g. ≤ 2,000 rows) and pure bounded arithmetic run synchronous inline by default on `query`, offloading to a bounded worker only above that threshold or if real-Mac stress profiling breaches budget.
- **Development:** `dwight plugins new <name>` scaffolds Cargo and a manifest. `dwight plugins dev` rebuilds and restarts the selected binary while the palette stays open.

### Example manifest

Calculator's literal shortcut and Copy declaration are enough. The resident adds the variable prefix. Clipboard permission applies only to Copy.

```toml
id = "@builtin/calculator"

[[commands]]
name = "calculate"
title = "Calculate"
prefix = "= "
min_chars = 1

[[commands.actions]]
id = "copy"
title = "Copy Result"
effect = "copy"
```

For native plugins, map target triples to relative executable paths:

```toml
[targets]
"aarch64-apple-darwin" = "bin/dwight-plugin-example-macos-arm64"
"x86_64-unknown-linux-gnu" = "bin/dwight-plugin-example-linux-x86_64"
"x86_64-pc-windows-msvc" = "bin/dwight-plugin-example-windows-x86_64.exe"
```
