# Rust plugin SDK

[Dwight docs](README.md) · [Glossary](domain.md) · Experimental v1 · Proposed v2

Start with the [Hello plugin and its tests](../README.md#try-the-sdk). The experimental SDK and native plugin protocol **v1** work today. The resident app, built-ins and **v2** contract are planned. The [control API](PROTOCOL.md) has its own version.

Follow [Hello's v1 request and reply](plugins/HELLO.md) or explore [the planned built-in features](plugins/README.md).

[Handlers](#commands-views-and-host-operations) · [View model](#view-model) · [Host operations](#typed-host-operations) · [Native transport](#native-transport-and-example) · [Host requirements](#host-requirements) · [Manifest](#example-v2-manifest)

## Public API and deployment

Dwight owns the plugin API. Authors depend on `dwight-sdk`, implement its async `Plugin` trait, and build views through `dwight_sdk::ui`. They can use native Rust libraries and OS APIs. The renderer can change independently of the plugin API.

| Crate | Responsibility |
|---|---|
| [`dwight-sdk`](../crates/dwight-sdk/src/lib.rs) | Plugin trait, request and outcome types, [declarative UI builders](../crates/dwight-sdk/src/ui.rs) and `serve` entrypoint |
| [`dwight-protocol`](../crates/dwight-protocol/src/lib.rs) | Shared serializable types and versioned native plugin calls |

### Planned deployment

Three kinds of code emit the same declarative `View` and action model:

| Kind | Examples | Privileged work |
|---|---|---|
| Core in `dwight-core` | Root Search, command registry, matching and ranking | Authorizes and routes operations |
| In-process built-in | App Launcher and Calculator implement `Plugin` in 1a | Public host operations, plus [internal services](#typed-host-operations) when needed |
| Custom plugin, a native executable | Hello | Public host operations only |

`dwight-ui` registers linked plugins with the core. [App Launcher](plugins/APP-LAUNCHER.md) publishes items for local matching; [Calculator](plugins/CALCULATOR.md) answers recognized expressions. Both handle their own `execute` calls.

In `@builtin/app-launcher:open:launch`, `@builtin/app-launcher` names the **plugin**, `open` names its **command** and `launch` names an **action**. The selected installation is the **item**. Keep the full action ID stable for grants, CLI shorthand and stored references.

Custom plugins ship as native Rust executables per OS and architecture. The current Hello entry point calls `dwight_sdk::serve(plugin).await`; v2 executables will call `dwight_sdk::v2::serve(plugin).await`. The process boundary carries data and stable IDs; callbacks, renderer handles and Rust ABI types stay inside their owning processes.

Distribute native plugin builds by Rust target triple, including the Linux libc ABI where applicable, mapped under `[targets]` in `plugin.toml`. Keep the same plugin ID, command IDs and protocol across builds. The installer selects a compatible artifact before launch; if none exists, mark only that plugin unavailable. A matching build still needs local trust approval and protocol negotiation. Optional desktop features are discovered [per session](ARCHITECTURE.md#operation-availability).

### SDK version coexistence

Keep `dwight_sdk::ui`, the v1 trait signatures, serialized types and `serve` behavior stable. The existing [Hello tests](../examples/hello/tests/plugin.rs) must compile unchanged. Put new handlers and builders under `dwight_sdk::v2` and `dwight_sdk::v2::ui`, with shared data in `dwight_protocol::v2`. Never add required fields to a v1 request or reinterpret its flat `View`.

| Phase | First required v2 surface |
|---|---|
| 1a | Linked App Launcher and Calculator. `execute` receives a versioned installation or exact Copy value. Calculator `query` returns a hero or no answer; `invoke` evaluates pure input. Support compact rows, primary actions, `CloseOverlay` and typed errors. |
| 1b | Secondary actions, Paste and the resident command dispatcher. The CLI control protocol evolves independently of plugin stdio. |
| 2 | Negotiate native v2 over stdio. Run a second Hello implementation through both v2 paths while keeping the v1 fixtures. |
| 3 | Add negotiated previews, filters and pagination. |

`dwight_protocol::v2` contains data only. Keep the host handle, deadline and cancellation token in a process-local `dwight_sdk::v2::Context`. A pure invocation has no host handle. The native plugin's stdio adapter constructs its local context from request data and the live parent call. Map failures to [typed error kinds](PROTOCOL.md#action-validation-and-errors), preserving `permission_denied`, `timeout` and `outcome_unknown` separately. The v1 boxed error and its wire mapping stay unchanged.

**Compatibility gate:** In one workspace run the v1 fixed-wire test, the original Hello parity test, the linked v2 [Calculator vectors](plugins/CALCULATOR.md#phase-1a-arithmetic) and [App Launcher publication and activation tests](plugins/APP-LAUNCHER.md#acceptance-cases). Phase 1a needs no v2 wire codec or child supervisor.

## Root search strategies

In the proposed v2 contract, a plugin registers each discoverable command by ID, title, aliases and keywords. The core indexes those fields locally. A command may additionally declare how it contributes results to [Root Search](SEARCH.md#root-search).

| Proposed strategy | Manifest value | How Root Search gets matches |
|---|---|---|
| `Catalog` | `"catalog"` | The core matches published items locally. App Launcher publishes installations; Snippets and Quicklinks publish only opted-in metadata. |
| `Triggered` | `"triggered"` | A registered prefix or built-in grammar selects exactly one command. Its `query` provides the entire result set for that revision. |

Every discoverable command has a local catalog entry regardless of strategy. Omit `[commands.root]` when a command only needs selection. A plugin with a private index registers named commands such as **Search Folders** and **Search File Contents**. Choosing a row opens that command's dedicated view. Additional triggers are optional shortcuts to a command. A plugin can publish items through one command and offer private search through another.

Proposed manifest excerpt for [File Search](plugins/FILE-SEARCH.md#command-registration). Only **Search Files** has a prefix:

```toml
[[commands]]
name = "search-files"
title = "Search Files"
keywords = ["filename"]
kind = "view"
capabilities = ["fs:index"]
default_layout = "preview"
supported_layouts = ["preview", "list", "compact", "miller"]

[commands.root]
strategy = "triggered"
prefix = "fs "
min_chars = 2
limit = 20
deadline_ms = 50
ranking = "provider"

[[commands]]
name = "search-file-contents"
title = "Search File Contents"
keywords = ["grep"]
kind = "view"
capabilities = ["fs:read"]
default_layout = "preview"
supported_layouts = ["preview", "list", "compact"]

[[commands]]
name = "search-folders"
title = "Search Folders"
keywords = ["directory"]
kind = "view"
capabilities = ["fs:index"]
default_layout = "preview"
supported_layouts = ["preview", "list", "compact", "miller"]
```

**Registration rules:** Build the [router](SEARCH.md#routing-a-query) from validated registrations. Require a linked publication source for `catalog`. Require a view-capable handler and an exact, case-sensitive token followed by one ASCII space for `triggered`. Reject empty or duplicate tokens, whitespace inside tokens, unknown strategies and legacy `mode` fields. Never interpret a rejected declaration as access to typing.

**Expressions:** The resident app also installs Calculator's pure syntax check alongside `= `. Only the host can supply that grammar. Native plugins cannot register executable matchers, catch-all patterns or arbitrary expressions.

**Consent:** Approve third-party triggers locally per command and prefix, separately from trust, MCP exposure and resource grants. Reserve disabled or denied triggers so their arguments cannot reach a different command. No setting permits forwarding ordinary searches. Keep v1 unchanged.

## Commands, views and host operations

**Current SDK (v1):** `Context` carries the command, working directory and JSON arguments. `query` returns a `View` for `Query { text }`. Optional `preview` and `execute` handlers resolve a token or an `(item_id, action_id)` pair. The example below uses this API.

```rust
use dwight_sdk::ui::{View, action, preview, row, text};

fn greetings() -> View {
    preview([row("es", "Hola")
        .preview(text("Hola, Dwight!"))
        .action(action("choose", "Choose greeting"))])
}
```

**Proposed SDK (v2):** Commands declare `kind = "view"`, `"invoke"` or `"both"`. `Context` adds a request-scoped host handle, deadline and cancellation token. The host supplies the registered command, validated arguments, caller's working directory when allowed, `available_operations` and effective grants. A plugin cannot supply its own caller identity or grant set.

| Handler | Input | Result |
|---|---|---|
| `query(ctx, query)` | `text`, `scope` (`root` or `command`), resolved `layout`, `limit`, optional `cursor` and `filters` | Read-only `View` snapshot; required for `view` and `both` |
| `preview(ctx, token)` | Opaque token scoped to the source item and revision | Read-only `Preview`; required for lazy previews |
| `execute(ctx, action)` | Host-resolved target (`item_id` or view-level target for view-wide / empty-view actions), `action_id`, the [action binding's](PROTOCOL.md#action-validation-and-errors) `target`, `value` and `version` exactly as published, and validated control input, if any | `ActionOutcome`; required for actionable rows or view-level actions |
| `invoke(ctx)` | Structured `ctx.args` without a view or item ID | `ActionOutcome`; required for `invoke` and `both` |

`command.invoke { command_id, args }` dispatches directly to `invoke`. Require JSON Schema `input_schema` and `output_schema` for every invokable command. Validate input before dispatch and `ActionOutcome.data` before delivery. A view-only command returns `not_invokable`. No synthetic query, guessed primary action or UI session is needed. A mutating command must bind to a declared headless action via `invoke_action`; resolve and authorize it before dispatch. Plain invocations are read-only by default.

`ActionOutcome` contains JSON `data` and ordered `ViewEffect`s. Only local palette sessions receive [effects](PROTOCOL.md#action-effects-and-navigation). CLI and MCP receive validated data or a typed error. The control API never exposes `session.query`, `preview.fetch` or `action.execute`.

### View model

- **Phase 1:** `View` has an optional `hero` with `expression` and `value`, plus ordered `sections` with stable IDs, optional headings and rows. A flat list maps to one untitled section. Rows have stable IDs, title, optional subtitle and icon, keywords and ordered action references. The first action is primary. Secondary actions start in 1b. Validate IDs across the entire command, including the hero. The core owns layout.
- **Bindings:** An item or view may carry an opaque `target` and `version`; each action reference may carry an exact `value`. Each is an optional UTF-8 string of at most 64 KiB. The core retains this immutable [action binding](PROTOCOL.md#action-validation-and-errors) and passes it unchanged to `execute`. Never recompute the displayed value. Preserve bindings across cosmetic refreshes. For larger data use a `target` and `version` the plugin can resolve exactly or reject.
- **Shortcut safety:** Resolve primary and secondary slots before filtering unavailable actions. Leave a filtered slot unbound. Never promote an Action Panel choice such as Copy Link or Move to Trash to `Enter` or `Shift+Enter`.
- **Phase 2:** List rows can add ordered text and badge accessories.
- **Phase 3:** Add `parent` rows, child indicators and inline or lazy previews. Negotiate `filters`, `preview_media` and pagination (`next_cursor`). A filter has an ID, label, options, presentation hint (e.g. menu or category tabs) and selected value. A change starts a `session.query` revision with validated filter values. Bind opaque cursors to query, sort order, directory generation and caller scope. Restart paging on invalidation. Image/PDF previews use bounded, typed chunks with a media type and total size; reject unsupported or oversized media before decoding. Default to metadata above 16 MiB. Cache decoded previews in memory by caller scope, item, content version and renderer settings; evict on change, revocation or session end.
- **Later extensions:** Sliders and widgets require negotiated features, stable control IDs and declared actions. Send committed control changes through `execute`; keep dragging and focus local. Render a labeled row or alternate supported layout when a feature is unavailable. Plugins never send Rune components or callbacks.
- **Forms, live preview and chat:** Negotiate shared labeled fields and template/encoding previews for Snippets and Quicklinks. Keep drafts in the UI; validate and resolve submitted fields again in `execute`, outside search. Require a multiline composer for AI Chat. Render a `list` of turns with stable IDs. Apply ordered reply deltas to the active turn via local `append_text` operations in [`view.patch`](PROTOCOL.md#session-state-and-streaming).

### Typed host operations

Every privileged operation Dwight performs for a module enters one **policy dispatcher** in `dwight-core`. Bind plugin calls to a live parent handler and indexing to a scoped, cancellable job with a deadline. Check the operation, arguments, grants, resource scope, approved declaration and, for external requests, [peer identity](PROTOCOL.md#local-peer-identity). Queries and previews have read-only access. Phase 1a uses a static allowlist.

**Public host operations** are the SDK surface. Both deployment modes use the same async `ctx.host.call(operation)` API. In-process calls enter the dispatcher directly. Native plugins use `host.call` over the [stdio channel](#native-transport-and-example). A trusted external binary can [independently access the OS](#host-requirements).

| Operation | Required capability | Success result |
|---|---|---|
| `Open { target }` | `os:open` plus grants for the resolved target | Opened target and focus disposition |
| `CopyText { text }` | `clipboard:write` | Copy acknowledgement |
| `Paste { text }` | `os:paste` plus clipboard grants when needed | Paste acknowledgement for the UI's verified target |
| `StoreGet`, `StorePut`, `StoreDelete` | Plugin-scoped (no general `fs:write` needed) | Atomic KV/blob reads and writes under `data/<plugin-id>/` |

**Internal services** are private to the embedded core and its linked modules. They stay outside `dwight-sdk`, `dwight-protocol` and the native plugin protocol. Custom plugins cannot call or replace them. They pass through the same dispatcher with the same grant, scope and confirmation checks.

| Service | Required capability | Success result |
|---|---|---|
| `ListApps`, `WatchApps` | `os:apps:read` | Scoped installation records and a cancellable change stream for App Launcher |
| `PublishCatalog` | Registered linked source and current read grants | [Atomic replacement](CORE-DATA-MODEL.md#app-catalog) of that command's searchable items |
| `LaunchApp { app_id, version }` | `os:apps:launch` and exact resolved binding | [Submission status and app ID](plugins/APP-LAUNCHER.md#launch-handoff); completion and focus observed separately |
| `RevealApp { app_id, version }` | `os:open` plus grants for the resolved installation | File manager accepted the selection request (1b) |
| `PublishMetadata` | Module-scoped; desktop only | Replaces the module's [internal metadata snapshot](#host-requirements) |
| `ListDirectory`, `ResolveFileSelection`, `ReadFilePreview` | `fs:read` for live reads; `fs:index` permits resolving indexed selections only | [Directory page, versioned selection or preview](plugins/FILE-MANAGER.md#shared-file-services) |
| `PlanFileOperation`, `ApplyFileOperation` | Check source and destination scope, `fs:write` or `fs:trash` and [operation-specific grants](plugins/FILE-MANAGER.md#review-and-apply-changes) | Immutable plan or per-entry report; confirm destructive actions before applying |
| `ReadCalendar` | `os:calendar:read` | Scoped events from approved calendars |
| `ListClipboardEntries`, `ReadClipboardEntry`, `UpdateClipboardEntry` | `clipboard:monitor` and an active Clipboard History view | Filtered rows, one versioned entry or local-change confirmation; no clipboard write |
| `GetWindowTarget`, `PlaceWindow` | `os:windows:read`; placement also requires `os:windows:manage` | Opaque target reference or applied bounds |
| `StartChat`, `CancelChat` | `network:ai` scoped to the chosen provider for generation; cancellation remains available after revocation | Local chat session's stream handle (`request_id`) returned immediately, or cancellation acknowledgement |
| `StartGifSearch`, `ReadGif` | Provider-scoped `network:gif` for explicit online requests; local reads require `fs:read` | [Search request ID or versioned media handle](plugins/GIF-PICKER.md#media-and-session-contract) |
| `CopyGif`, `PasteGif` | Source access and `clipboard:write`; Paste also needs `clipboard:read`, `os:paste` and a verified target | Native GIF write or paste dispatch acknowledgement |

The host resolves [confirmation](PROTOCOL.md#action-validation-and-errors) from the declared action before it calls the handler. A plugin cannot assert that the user approved it, and a protected operation the approved declaration does not cover is denied, never prompted mid-handler. Return a typed result or error per call; never apply view effects as a substitute for OS work. Additional filesystem and system operations must define their capabilities, argument checks and result types before the corresponding module ships.

### Phase 1 acceptance examples

Phase 1a uses linked v2 handlers for Calculator and App Launcher. CLI launch starts in 1b. The MCP adapter that exposes `dwight_calculate` is scheduled for [Phase 4](ROADMAP.md#phase-4-mcp-and-system-integrations).

1. `dwight calc "32% of 540" --json` calls the linked evaluator directly. `dwight_calculate` invokes `@builtin/calculator:calculate` through the resident. Both return `{"value":172.8}` without touching the clipboard. The palette renders a hero whose `copy` action carries `value = "172.8"`. On `Enter`, `execute` awaits the local `CopyText` acknowledgement before dismissal and focus restoration. A denied copy keeps the answer visible.
2. Searching `term` matches App Launcher's published items in the core index. `Enter` calls the plugin's `execute` with the exact ID and version. The dispatcher checks `os:apps:launch` for `LaunchApp`. Dismiss on OS submission. An immediate refusal keeps the palette open. From 1b, [CLI launch](plugins/APP-LAUNCHER.md#terminal-and-mcp) resolves the exact installation before using the same dispatcher.

## Native transport and example

**Current v1:** JSON-RPC 2.0 over stdio, four-byte big-endian length and up to 8 MiB of UTF-8 JSON per frame. Stdout is protocol-only; diagnostics go to stderr. `plugin.version` returns `1`. `plugin.query`, `plugin.preview` and `plugin.execute` run sequentially. Handler errors share `-32000`. See the [Hello implementation](../examples/hello/src/lib.rs), [entrypoint](../examples/hello/src/main.rs) and [v1 manifest](../examples/hello/plugin.toml). `cargo test -p dwight-plugin-hello` exercises both deployment modes.

**Proposed v2:** Keep the framing and replace `plugin.version` with `plugin.initialize`. To prevent stray dependency `println!` calls from corrupting frames, `serve()` duplicates FD 1 for protocol writes and redirects FD 1 → FD 2 (or uses an inherited dedicated socketpair FD). Retain the v1 fixture separately. The v2 host rejects v1-only manifests with `unsupported_version` and an upgrade instruction. Never silently downgrade or infer support from the package version.

1. **Initialize.** After trust approval, the host offers versions, features, validated plugin settings, plugin data directory and maximum grants. The plugin selects the highest common version and supported feature subset and declares its concurrency limit. Reject incompatible versions or missing required features before dispatch. Grants are ceilings; recheck every operation against current policy.

2. **Multiplex.** Dispatch `plugin.query`, `plugin.preview`, `plugin.execute` and `plugin.invoke` with unique request IDs. Read frames independently of handler execution; serialize frame writes. Replies may arrive out of order. Each `host.call` uses a distinct plugin-originated ID and `parent_request_id`. Resolve replies and cancellations even while handlers await host work. Serial plugins may limit active handlers to one without blocking the reader.

3. **Cancel.** For reads and [uncommitted work](PROTOCOL.md#action-validation-and-errors), forward `$/cancelRequest` with the plugin request ID. Signal the handler's cancellation token, drop queued work, reject further child calls and settle once with `cancelled`. Ignore late reads. Prioritize user actions over queued speculative previews. On deadline, stop waiting and allow a bounded grace period before restarting an unresponsive process. Acknowledged cancellation never counts as a crash. Never retry a mutation of unknown outcome.

4. **Evolve.** Use the [typed error envelope](PROTOCOL.md#action-validation-and-errors) for handler failures. Ignore unknown optional fields. Negotiate new variants; fall back to metadata or text for unknown presentation content. Reject unsupported operations, required effects or action types with `unsupported_feature` before applying them. Do not lose a whole result list because one optional accessory is unknown.

### Copying text from a native plugin (v2)

The plugin waits for `host.call` (request 31) inside `plugin.execute` (request 10). Its reader must keep processing frames while the handler waits, even with a concurrency limit of one. If the desktop rejects the clipboard write, both calls report failure.

![The resident host sends action 10 to the child, authorizes request 31 and calls the local clipboard adapter. Its acknowledgement completes request 31 before action 10.](images/plugin-host-call.svg)

## Host requirements

- **Discovery:** Load `plugin.toml` and the platform-specific executable from the [local data directory](CONFIGURATION.md#settings-and-local-data). Reject duplicate IDs, external claims to `@builtin/` or `@core/` IDs, unsupported protocol versions and invalid schemas.
- **Registration:** A command declares a unique name within its plugin, title, kind and capability requirements. View commands declare layouts and may declare a [root search strategy](#root-search-strategies). Only an invokable command with valid schemas and `expose_to_mcp = true` is eligible for [MCP publication](MCP.md#authorization-and-confirmation).
- **Pure calculation:** Only a linked built-in invocation with no capabilities or `invoke_action` may declare `pure = true`. The CLI runs pure inputs directly with no host handle, desktop, stored state or network. From Phase 1b classify rate-dependent inputs before evaluation and route them to the resident (`service_unavailable` if absent, `rates_unavailable` if the cache lacks the rate). MCP always uses the resident.
- **Catalog metadata:** Index static command metadata from manifests. A linked plugin may also register a private catalog source with the core. Publication is independent of `query`; there is no `catalog` query scope. App Launcher supplies actionable rows. Snippets and Quicklinks supply desktop-only metadata for opted-in entries. The host sets each source's scope. Native plugins contribute manifest metadata and explicitly requested results; they cannot publish catalogs over stdio.
- **Action policy:** Declare each action's ID, title, capabilities, `destructive`, `headless`, `allow_pending_enter` and `cancels_stream` flags and, where required, a confirmation description. The host decides [confirmation](PROTOCOL.md#action-validation-and-errors) from this declaration before the handler runs. A `cancels_stream` action may call only cancellation operations and is admitted while another action is in flight. Rows reference registered actions by ID. Reject undeclared IDs, unauthorized parameters and capabilities outside the plugin's declared permissions. The host can require stronger checks than the manifest. Pending Enter is restricted to the built-in app launcher’s `launch` and calculator’s `copy` actions and is disabled whenever confirmation is required. Display the host-resolved target and arguments in confirmations.
- **Capabilities:** Use the [capability names in each feature guide](README.md#permissions) for built-in operations. Reserve `shell:exec` for explicit process execution and `network` for general network access. Scoped grants such as `network:rates` and `network:calendar` authorize only their named integrations. Reject unknown capability names during registration. No capability is granted merely by declaring it.
- **Trust:** A native child runs with the user's OS privileges. Assume it may exercise the app's OS consent, warn on approval and disable native hosting until [Phase 2](ROADMAP.md#phase-2-native-plugin-hosting-and-sdk-validation) verifies attribution and launch integrity. Bind approval to plugin ID, executable and manifest contents. Changes require reapproval, except executable rebuilds in explicit local development mode. Manifest changes always require approval. Stop the old process and revoke grants on expiry. An empty permission list does not sandbox a process.
- **Launch boundary:** Only the resident's `dwight-runtime` launches approved children. Execute the exact approved bytes with a minimal environment, the plugin data directory as working directory and only protocol and diagnostic descriptors inherited. Never pass the control connection or app credentials. A child connecting independently faces the same [peer checks and impersonation limits](PROTOCOL.md#local-peer-identity) as other same-user software. Development builds launch only from development data.
- **Isolation:** Supervise children with deadlines, idle shutdown and bounded restarts. A failed child leaves other providers available. Built-ins share the app process and must cooperate with cancellation on the [bounded compute pool](ARCHITECTURE.md#keeping-work-off-the-input-path). At a deadline the host stops waiting and discards late results.
- **Development:** `dwight plugins new <name>` will scaffold a Cargo project and manifest. `dwight plugins dev` will rebuild and restart the selected binary while the palette stays open.

### Example v2 manifest

This numeric calculator can return data without clipboard permission. Only its interactive copy action requests that permission. The [arithmetic rules](plugins/CALCULATOR.md#phase-1a-arithmetic) apply in addition to the schemas. The example includes later layouts, pending activation and MCP eligibility; enable each only in its delivery phase.

```toml
id = "@builtin/calculator"
protocol_version = 2
permissions = ["clipboard:write"]

[[commands]]
name = "calculate"
title = "Calculate"
kind = "both"
pure = true
capabilities = []
default_layout = "compact"
supported_layouts = ["compact", "list", "preview"]
expose_to_mcp = true
input_schema = { type = "object", properties = { expression = { type = "string", minLength = 1, maxLength = 1024 } }, required = ["expression"], additionalProperties = false }
output_schema = { type = "object", properties = { value = { type = "number" } }, required = ["value"], additionalProperties = false }

[commands.root]
strategy = "triggered"
prefix = "= "
min_chars = 1
limit = 1
deadline_ms = 10
ranking = "answer"

[[commands.actions]]
id = "copy"
title = "Copy Result"
capabilities = ["clipboard:write"]
destructive = false
headless = false
allow_pending_enter = true
cancels_stream = false
```

For native external v2 plugins distributed across platforms, map target triples to relative executable paths under `[targets]`:

```toml
[targets]
"aarch64-apple-darwin" = "bin/dwight-plugin-example-macos-arm64"
"x86_64-unknown-linux-gnu" = "bin/dwight-plugin-example-linux-x86_64"
"x86_64-pc-windows-msvc" = "bin/dwight-plugin-example-windows-x86_64.exe"
```
