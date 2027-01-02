# Plugins

[Dwight docs](README.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Proposed

How plugins register commands, answer queries and request effects through the Rust SDK, whether they are linked into Dwight or run as separate executables. See the [plugin list](README.md#plugins) for what each built-in does.

[Communication](#how-plugins-communicate-with-the-core) · [Deployment](#public-api-and-deployment) · [Registration](#command-registration) · [Handlers](#commands-views-and-host-operations) · [View model](#view-model) · [Host operations](#typed-host-operations) · [Native transport](#native-transport-and-example) · [Host requirements](#host-requirements)

New to the SDK? Start with [command registration](#command-registration), then follow [Hello](plugin-hello.md) through a query and a choice.

## How plugins communicate with the core

A plugin owns its feature state, watchers and private indexes. It hands the core data: command declarations, rows and declared actions. The core decides which plugin receives a query, keeps the exact action behind each displayed result and authorizes it on use.

| Exchange | Linked built-in | Native plugin |
|---|---|---|
| Where it runs | Compiled into the resident app | Supervised child process, unsandboxed |
| [Register commands](#command-registration) | The app supplies declarations, sources and handlers at startup. | The host reads `plugin.toml` without starting the executable. |
| Update the [search catalog](search.md#how-the-core-index-works) | Approved sources such as [App Launcher](plugin-app-launcher.md) publish atomic replacements independently of typing. | Only static command metadata enters the catalog. |
| Request work | The core calls Rust handlers directly. The plugin consumes typed `dwight-os` adapters; policy is enforced at [real trust boundaries](core.md#real-trust-boundaries). | Start or reuse an approved child on explicit use. Begin with one active [stdio request](#native-transport-and-example) and an independent cancellation reader. |
| Return results | One or more [whole results](#view-model) per request | One reply per request |

Published and queried rows carry declared actions. For `Copy("172.8")`, the [core authorizes the binding](core.md#dispatch), calls the clipboard adapter and reports the result directly. Scoped `Open` and internal `LaunchApp` follow the same path. Use `run` for actual plugin work and add native `host.call` when a handler needs a host result to finish.

### Example: Calculator

Typing `120 +` asks [Calculator](plugin-calculator.md) for a view with guidance. Completing `120 + 18%` produces `141.6`. Pressing `Enter` requests Copy for that exact result. Running `dwight calc "120 + 18%"` from a terminal asks for the value directly.

![The palette queries Calculator. The host copies a bound answer on selection. Pure CLI calculation calls the evaluator directly.](images/plugin-dispatch.svg)

1. **Query.** The palette sends each committed edit to its [local session](core.md#sessions-and-snapshots). The core checks access and calls Calculator's `query` directly. Only the current `Message` or `Answer` appears.
2. **Copy.** `activate` identifies the displayed action. The core checks the [binding](core.md#dispatch), `clipboard:write` and the originating desktop, then writes `141.6`. Only acknowledgement dismisses the current palette. A failed write leaves the answer visible.
3. **Calculate from a terminal.** The CLI calls the pure evaluator directly. Resident-dependent CLI requests and MCP use [fixed control methods](protocol.md#connection-and-initialization). Both paths return data or an error.

[App Launcher](plugin-app-launcher.md#what-owns-the-app-list) publishes rows for local matching instead. [File Search](plugin-file-search.md#system-search-providers) calls platform-specific tools and returns verified rows in provider order. All of them use the same [view model](#view-model).

### Other components

| Component | How plugins relate to it |
|---|---|
| UI | Plugins never draw or handle keys. They return [rows, an answer or a message](#view-model) and optional layout hints. The [UI](ui.md) presents them, chooses a [layout](ui.md#layout-resolution) and keeps field input and chat drafts separate from search. |
| `dwight-os` | Linked plugins consume its typed adapters. Native plugins request public effects through the host. Window handles and other native locators stay with the adapters. See [Typed host operations](#typed-host-operations). |
| CLI and MCP | Plugins have no direct link to either. External callers reach [fixed control methods](protocol.md#connection-and-initialization) only. Registering a command never exposes it. [Desktop-only commands](protocol.md#desktop-only-commands) and their private data stay out of CLI and MCP entirely. |

Users can disable each built-in individually. Disabling a plugin withdraws its rows and actions and leaves other plugins available. Its [prefixes stay reserved](search.md#routing-a-query). Custom plugins share the same view model and need their own grants for public operations.

## Public API and deployment

`dwight-sdk` initially owns the Rust `Plugin` trait, shared request, result, action and error types, declarative builders and the native entry point `dwight_sdk::serve(plugin).await`. Only data and stable IDs cross a process boundary. Rune, callbacks, OS handles and Rust ABI types stay local.

### Planned deployment

`dwight-ui` links first-party built-in modules (`app-launcher`, `file-search`, etc.). `dwight-core` owns one command registry and its local search catalog and calls linked handlers directly. The resident supervises approved third-party native executables over [stdio](#native-transport-and-example). The [control API](protocol.md) is separate.

### SDK consumers

| Consumer | Required capabilities |
|---|---|
| [App Launcher](plugin-app-launcher.md) | Publish stable rows; bind launch and Reveal to the selected installation. |
| [File Search](plugin-file-search.md) | Query the [system search provider](plugin-file-search.md#system-search-providers) on explicit use. Publish results as they arrive. Supply supported filters, hierarchy, pages and previews. |
| [Calculator](plugin-calculator.md) (deferred) | Supply guidance or an answer with Copy. |
| [Hello](plugin-hello.md) (deferred) | Compare linked handlers with supervised native execution. |

## Command registration

**Register each command once.** In `@builtin/app-launcher:open:launch`, `@builtin/app-launcher` identifies the plugin, `open` the command and `launch` its action. The installation is an item. Use [canonical IDs](cli.md#command-and-action-ids) for grants and stored references.

The registration groups name, title, optional aliases and keywords, prefix and minimum input, actions, permissions and optional layout hints. Attach the actual source and handlers at registration:

| Supplied by command | What Dwight does |
|---|---|
| Discoverable metadata | Match permitted titles, aliases and keywords locally, including from native manifests without starting a child. Selection must open a view or collect input. |
| Linked source | Accept validated replacements via `PublishCatalog`. Rank permitted rows locally. A publisher alone needs no query handler, and its title is not searchable because selecting it would do nothing. |
| Prefix or dedicated view | Require `query`. Keep its row order or show its answer or message directly. Provider selection stays with the plugin. |

**Prefixes.** [Search](search.md#routing-a-query) defines routing. A literal `prefix` is one nonempty, case-sensitive token without whitespace followed by one ASCII space. Reject conflicts, including with reserved prefixes. Only the resident can add the fixed [variable prefix](plugin-calculator.md#how-expression-recognition-works) to Calculator. Native declarations accept literals only. Keep disabled or denied prefixes reserved.

**Third-party approval.** Require separate local approval for each third-party command and effective prefix, independent of binary trust, resource grants and MCP exposure.

**Limits.** Check `min_chars` in grapheme clusters on the routed argument before dispatch. The host sets deadlines including queueing and caps result counts. A registration can request a longer deadline within the host's limit, as [content search](plugin-file-search.md#find-a-name-or-search-inside-files) needs. No plugin receives ordinary root typing.

In this [File Search](plugin-file-search.md#command-registration) excerpt all three commands have dedicated views. Only **Search Files** has a shortcut. `default_layout` applies to a dedicated view; `fs ` results in Root Search stay in `compact`. Miller columns are a separate directory destination, so no search command lists them:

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

**Validate before discovery.** Reject duplicate IDs within their scopes, external claims to `@builtin/` or `@core/`, missing required handlers, unknown capabilities, unsupported effects and external publishers. [Retire registrations](core.md#command-registration) on disable. Re-enabling creates a fresh registration. A plugin is not registered while one of its publishers lacks a read grant it needs.

**Actions and grants.** Declare each action's ID, title and effect or plugin work, including any destructive behavior and required confirmation description. Derive required capabilities from unambiguous declarations (`Copy` requires `clipboard:write`); state additional read, resource and action requirements explicitly. Show the complete requirements at approval. Declarations grant nothing. Reject undeclared actions, uncovered arguments and attempts to weaken host checks. Use [scoped capabilities](core.md#permissions): `network:rates` only covers rates; reserve `network` for general access and `shell:exec` for explicit process execution.

## Commands, views and host operations

The host supplies a request-local `Context` with command, deadline, cancellation and permitted resources. It derives caller identity, scope and grants independently of plugin input. Reads have no mutation authority.

| Handler | When needed | Result |
|---|---|---|
| `query(ctx, query)` | Routed text or a dedicated view, with a result limit, validated filters and an optional page cursor | One read-only [result](#view-model). A linked handler may publish further whole results for the same request. |
| `run(ctx, action)` | Plugin logic, e.g. composing Hello's greeting or applying a reviewed file plan | Typed outcome or error for the exact bound action, item or view and validated inputs |
| `preview(ctx, token)` | Lazy preview | Bounded read for the selected item and version |

Simple effects need no `run`. The core resolves the private binding and calls the authorized adapter directly. [Fixed control methods](protocol.md#connection-and-initialization) validate their own inputs and outputs. Registration alone never exposes a command to [MCP](mcp.md#authorization-and-confirmation). Defer generic invocation, schemas and a headless dispatcher until an independently declared command needs them.

### View model

Publish exactly one of:

- **`Rows`**: ordered items, possibly empty. Catalog publication and query replies share `Row`: stable ID, title, optional subtitle and icon, keywords, cosmetic badges and ordered declared actions.
- **`Answer`**: one selectable result with expression, displayed value and its actions. Calculator binds `Copy` to the exact formatted text. Offer an action only when available and granted; a valid answer stays visible even when Copy is denied.
- **`Message`**: guidance or a diagnostic, e.g. “Enter a number to add” for `12 +`. No item, action or focus target.

Report whether the result is loading, partial, complete or failed, with a typed reason. The core adds that [phase](core.md#snapshot-contents) to the snapshot and offers matching recovery controls, such as Retry or Rescan, from a fixed host set. They are separate from `Message`, and plugins cannot define or label them.

**Progressive results.** Only linked handlers can publish more than once per request. The core assigns rising sequences, adds late matches until the user interacts, then [keeps the displayed order](core.md#running-a-query). For filename search, [initial feedback](plugin-file-search.md#performance) and the [picker limits](plugin-file-search.md#macos-picker) apply independently. Extend progressive delivery to native plugins when one needs it.

**View-wide actions.** Later, `Rows` can group items and offer registered view-wide actions even when empty, such as [File Manager](plugin-file-manager.md) Parent or [Chat](plugin-ai-chat.md) Send. These actions use the same [private binding lifetime checks](core.md#action-validation-and-errors) as row actions. `Message` is never actionable.

**Validation.** Validate a contribution as a unit. Require unique item IDs and distinct action references owned by the command. Limit action text, opaque targets and versions to 64 KiB each in UTF-8. A catalog source publishes at most 5,000 rows and 4 MiB of text, with at most 64 KiB in one field. For larger data bind a versioned reference that can be resolved exactly or rejected. Publish the snapshot and [private immutable bindings](core.md#actions) together. The UI selects with one opaque `SelectionHandle` per offered action. Resolve primary and secondary slots before filtering; leave denied shortcuts empty.

**Layouts, pages and filters.** The UI [chooses a layout](ui.md#layout-resolution) and keeps text and selection on a local switch, without a query. Opening a folder in Miller columns is navigation and loads its parent and child rows. File `Rows` can supply a next cursor when supported. Validate filters and bind cursors to query, sort, provider result set and caller scope. A page appends to the current request and never retires rows already shown. Restart paging on invalidation.

**Previews.** Read at most 64 KiB of a text preview, from the start or around a match, and mark truncation. Bound other media before decoding; default to metadata above 16 MiB. Key memory caches by scope, item, version and renderer settings; evict on change, revocation or session end.

Later keep form drafts and dragging local. Revalidate committed fields and resolve submitted values outside search. Add patches, media chunks or ordered chat deltas when a consumer demonstrates the need.

### Typed host operations

Linked modules receive `dwight-os` adapters as injected traits, so tests can supply fakes. `dwight-sdk` owns the traits and their value types; `dwight-os` implements them.

**Calling an adapter.** Each operation returns a boxed future. Neither the call nor polling it may block: the adapter does slow work on its own bounded worker and may reply from any thread. Dropping a future abandons work that has not started, and never undoes a committed change. The SDK depends on no async runtime. Native paths stay inside the adapter and never appear in public types, debug output or errors. An installation version crosses the boundary only as a digest.

Keep feature state, watchers, private indexes and caches in the module. Prefer a [per-plugin data directory](configuration.md#settings-and-local-data) for persistence until shared storage needs atomic operations. Publishers follow the [scan, dirty check and replace steps](core.md#app-catalog).

Bind each operation to a live request or a scoped, cancellable job with a deadline. At the [trust boundaries](core.md#real-trust-boundaries), enforce declarations, availability, resource scope, grants, consent and external [peer checks](protocol.md#local-peer-identity), including for cached results. Resolve [confirmation](core.md#action-validation-and-errors) before any destructive handler runs. A plugin cannot grant approval or prompt mid-handler.

| Effect or service | Authority and result |
|---|---|
| `Copy(text)` | `clipboard:write`; wait for clipboard acknowledgement. |
| `Open(target)` | `os:open` plus grants for the resolved, scoped target. Recheck it at use. |
| Paste | `os:paste` and necessary clipboard grants; verify the original destination. |
| Internal `ListApps`, `WatchApps` | `os:apps:read`; scoped records and cancellable change notifications. Listing returns every installation the user can access, or fails. A missing root is empty, and a subfolder the user has no permission to open is skipped. An unreadable root or any other I/O error is a failure. Only the adapter sees paths, so it filters out churn inside bundles and reports `Changed` or `Overflow`; the plugin debounces. |
| Internal `PublishCatalog` | Registered linked source and current read grants; atomically replace [that source's rows](core.md#app-catalog) under host visibility and size limits. |
| Internal `PublishStatus` | The same source and grants; replace running badges by item and version without touching the catalog, matching data or bindings (skips UI snapshot updates while hidden). |
| Internal `LaunchApp(app_id, version)` | `os:apps:launch`; verify the exact installation on disk just before [commit](core.md#commit-at-most-once), without a lock. Acknowledge [OS submission](plugin-app-launcher.md#launch-handoff) separately from completion and focus. |
| Internal `RevealApp` | `os:open` plus grants for the verified installation; report submission to the file manager, which may not confirm the selection. |
| Internal `ListNames(roots, exclusions, kinds, limits)` | `fs:index`; stream file and folder names under approved roots. |
| Internal `SearchContents(roots, exclusions, term, limits)` | `fs:read`; stream matching paths and lines under approved roots. |

`dwight-os` implements `ListNames` and `SearchContents`. It builds the fixed helper arguments, launches the bundled binary under [host policy](plugin-file-search.md#macos-helper-policy), enforces limits and terminates and reaps the process on cancellation. File Search owns the rest of the `fd`, Nucleo and ripgrep integration: choosing the mode, parsing records, matching, paging and the picker. It receives no `shell:exec` grant.

Scope app discovery, publication, launch, Reveal and each file operation separately. Native plugins may offer public effects; they cannot access internal services or publish catalogs. Never index arbitrary replies, previews or entered text.

**Restricted publishers.** [Snippets](plugin-snippets.md) and [Quicklinks](plugin-quicklinks.md) can publish opted-in entries for desktop matching only. The host limits `PublishCatalog` for them to IDs, titles and keywords. Opting out or disabling the plugin immediately withdraws the entries and invalidates their actions. Keep templates, bodies and field values private.

Add narrowly scoped services with their consumers, including [file selection and reviewed mutations](plugin-file-manager.md#shared-file-services), [window placement](plugin-window-management.md) and other desktop utilities. Define argument checks, capabilities and results before exposing an operation.

## Native transport and example

Use JSON-RPC 2.0 over stdio. Prefix UTF-8 frames with a four-byte big-endian length. Reject lengths above 8 MiB before allocation. Reserve stdout for frames and stderr for diagnostics.

1. After [trust and launch checks](#host-requirements), `plugin.initialize` supplies only that plugin's validated settings and data directory. Use a fixed contract. Grant checks remain live.
2. Send one active request per child: `plugin.query`, `plugin.run` or later `plugin.preview`. Use unique request IDs, serialize writes and keep the cancellation reader responsive independently of handler execution. Retain at most one latest replacement query at the host. A queued request's deadline still runs.
3. Forward `$/cancelRequest` by ID for obsolete reads or uncommitted work. Signal cancellation, drop obsolete queued work and settle once. Ignore late reads. Stop waiting at the deadline. Send new work only after the handler exits or the supervisor restarts an unresponsive child after bounded grace. Acknowledged cancellation does not count as a crash. An [independent native mutation commits at dispatch](core.md#commit-at-most-once). Never replay it.
4. Use [typed errors](core.md#action-validation-and-errors). Ignore unknown optional fields. Reject unsupported required behavior or actions with `unsupported_feature` before applying them.

A query and a preview share the one active request, so a preview that ignores cancellation can make the next keystroke's query time out. Cancel the preview before queueing that query. Measure this case with [Hello](plugin-hello.md) before fixing the protocol, and add a second read slot only if it misses the deadline. Defer other multiplexing and feature negotiation until real concurrency or differing feature sets require them.

### Copying text from a native plugin

A native query returns a row with a declared `Copy(text)` action. The resident keeps the binding, checks the selection and grant, then writes through the originating desktop. The host reports failure directly. Add a reverse call only if a handler needs a host result to finish.

![The plugin returns a bound Copy action. On selection, the core authorizes the write and waits for desktop acknowledgement.](images/plugin-host-call.svg)

## Host requirements

- **Discovery:** Load `plugin.toml` from the [local plugin directory](configuration.md#settings-and-local-data). Select a compatible `[targets]` build by Rust target triple, including Linux libc ABI. Keep command IDs and protocol consistent across builds. Missing builds affect only that plugin.
- **Trust:** Native code runs unsandboxed with the user's OS privileges and may exercise the app's OS consent. Warn on approval. Keep hosting disabled until [attribution and launch integrity](roadmap.md#qualification-by-capability) are qualified. Bind approval to plugin ID, executable and manifest contents. Changes require reapproval except executable rebuilds in explicit local development mode. Manifest changes always require approval. On expiry stop the process and revoke grants.
- **Launch:** Only the resident's supervisor starts children. Execute the exact approved bytes with the reviewed manifest; fail closed if either can be substituted. Use a minimal environment, `data/<plugin-id>/` as working directory and only protocol and diagnostic descriptors. Never inherit a control connection or app credentials. Independent connections face the same [peer checks and limits](protocol.md#local-peer-identity). Development builds use separate development data.
- **Isolation:** Bound restarts, deadlines and idle lifetime. A failed child leaves other providers available. Linked I/O and async handlers cooperate with cancellation on [bounded workers](core.md#keeping-work-off-the-input-path). Only local catalog matching and pure bounded arithmetic run inline.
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

## Glossary

**Plugin**:
A built-in or custom extension that owns commands and their feature data. App Launcher is a plugin; Root Search belongs to the core.

**Linked plugin**:
A built-in that runs inside the resident app. A **native plugin** runs as a supervised executable.

**Command**:
A named task offered by a plugin, such as Calculate.

**Catalog command**:
A task discoverable by name, such as **Search Folders**. [System Commands](plugin-system-commands.md#glossary) is the plugin for desktop controls.

**Search provider**:
A source of matches or answers.

**Plugin trust**:
Local approval to run a particular native plugin. It is separate from permission to receive searches or use Dwight's services, and native code retains the user's operating system privileges.

**Trigger approval**:
Local permission for one third-party command to receive text after a specific prefix.

Also used here:

- [Host and resident app](architecture.md#glossary)
- [Item, row, answer, action, action binding, snapshot, dispatch, commit, capability and confirmation](core.md#glossary)
- [Trigger prefix, variable prefix and local search catalog](search.md#glossary)
- [Layout, preview and Reveal](ui.md#glossary)
- [Desktop-only command](protocol.md#glossary)

## Performance

The SDK sets no numeric target of its own. [Hello](plugin-hello.md#performance) owns the native round-trip targets, and each [plugin](performance.md#where-targets-live) owns the targets for its workloads. The [query scheduler](search.md#scheduling-a-command) owns default deadlines and result limits.

- Ordinary root typing makes zero plugin queries and starts zero children, whatever the number of registered commands.
- A native child must accept cancellation while its handler is busy. Measure a stalled preview followed by another keystroke against the next query's deadline.
- Report process startup, direct Rust calls and native round trips separately, using the shared [benchmark protocol](performance.md#benchmark-protocol).

## Testing

Run [Hello](plugin-hello.md#testing) in process and over stdio and compare both paths with its expected values. Cases for Calculator and native plugins apply when those consumers are implemented.

### Registration and contributions

| Scenario | Expected result |
|---|---|
| Register a duplicate command ID, an external plugin claiming `@builtin/` or `@core/`, a prefix without a `query` handler, an unknown capability or an unsupported effect | Reject the registration before discovery. |
| Declare an empty prefix, one containing whitespace, one already reserved, or a variable prefix in a native manifest | Reject the declaration. |
| Disable a plugin or deny its prefix, then type that prefix | The prefix stays reserved. No other route runs. |
| Disable and re-enable a plugin, then deliver a reply from before the change | The old registration stays retired. Only the fresh one can publish. |
| Search for a native command's title | The command appears from its manifest. No child starts. |
| Search for the title of a command that only publishes rows | Its title does not appear. Its published rows do. |
| Return rows with a duplicate item ID, an undeclared action or action text above 64 KiB | Reject the whole contribution. |
| Return a row whose primary action is denied | The primary shortcut stays empty. The secondary action does not move into it. |
| Opt a snippet out of Root Search, or disable its plugin | Its entry disappears immediately and its actions become invalid. |

### Queries and effects

| Scenario | Expected result |
|---|---|
| Type `search file`, `fs a`, then `fs abc` | `search file` matches command titles locally. `fs a` shows guidance. Only `fs abc` invokes the filename handler. Check [cancellation, revocation and stale pages](plugin-file-search.md#testing). |
| Run `dwight calc "32% of 540" --json`, including over SSH | The CLI calls the shared pure evaluator directly and prints `{"value":172.8}` with no clipboard access. Test the [arithmetic vectors](plugin-calculator.md#arithmetic). |
| Press `Enter` on the same answer in the palette | Select the answer's existing `Copy("172.8")` binding. Dismiss only after acknowledgement. Denial leaves the answer visible. |
| Type `term` and press `Enter` on Terminal | App Launcher's published row matches locally. `Enter` uses its exact ID and version. A failure before submission keeps the palette open; a later one appears in the menu bar. CLI launch resolves its own installation and uses the same checks. Test [refresh and launch races](plugin-app-launcher.md#testing). |

### Native plugins

| Scenario | Expected result |
|---|---|
| Approve an executable but withhold prefix consent, then change its manifest | No automatic dispatch without both approvals. Manifest changes require reapproval. Revocation invalidates outstanding grants and tokens. |
| Lose contact after dispatching an independent native mutation | Dispatch commits the operation. Report `outcome_unknown` without replay. |
| Cancel a slow native request with the handler blocked | The reader accepts cancellation independently. Enforce one active request per child, deadlines and restart limits. Discard late results. |
| Substitute the approved executable or manifest before launch | Fail closed. Nothing starts. |
| Install a plugin with no build for the current target | Only that plugin is unavailable. |
| Send a frame with a length above 8 MiB | Reject it before allocating the buffer. |
