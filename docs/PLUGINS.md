# Rust plugin SDK

[Dwight docs](README.md) · Experimental v1 · Proposed v2

Start with the [Hello plugin and its tests](../README.md#try-the-sdk). The experimental SDK and native plugin protocol **v1** work today. The daemon, built-ins and **v2** contract are planned. The [client protocol](PROTOCOL.md) has its own version.

Follow [Hello's v1 request and reply](plugins/HELLO.md) or see [how the twelve built-ins use the proposed handlers](plugins/README.md#how-a-built-in-communicates-with-dwight).

[Handlers](#commands-views-and-host-operations) · [View model](#view-model) · [Host operations](#typed-host-operations) · [Native transport](#native-transport-and-example) · [Host requirements](#host-requirements) · [Manifest](#example-v2-manifest)

## Public API and deployment

Dwight owns the plugin API. Authors depend on `dwight-sdk`, implement its async `Plugin` trait, and build views through `dwight_sdk::ui`. They can use native Rust libraries and OS APIs. The renderer can change independently of the plugin API.

| Crate | Responsibility |
|---|---|
| [`dwight-sdk`](../crates/dwight-sdk/src/lib.rs) | Plugin trait, request and outcome types, UI imports and `serve` entrypoint |
| [`dwight-ui-sdk`](../crates/dwight-ui-sdk/src/lib.rs) | Typed builders for layouts, rows, previews and actions |
| [`dwight-protocol`](../crates/dwight-protocol/src/lib.rs) | Shared serializable types and versioned native plugin calls |

### Planned deployment

Built-in crates link into `dwightd` and emit the same declarative `View` and action model. Third-party plugins use the lean, stable public `dwight-sdk` and general host operations (`CopyText`, `Paste`, `Open` and scoped plugin storage), whereas tightly coupled stateful first-party modules (the 100k-path File Search index, AI Chat conversation/streaming engine, Clipboard History buffer, Window Management and System Mixer) may call internal daemon and bridge services directly instead of expanding the public SDK surface. Custom plugins ship as native Rust executables per OS and architecture. Their `main` calls `dwight_sdk::serve(plugin).await`. The process boundary carries data and stable IDs; callbacks, renderer handles and Rust ABI types stay inside their owning processes.

Distribute native plugin builds by Rust target triple, including the Linux libc ABI where applicable, mapped under `[targets]` in `plugin.toml`. Keep the same plugin ID, command IDs and protocol across builds. The installer selects a compatible artifact before launch; if none exists, mark only that plugin unavailable. A matching build still needs local trust approval and protocol negotiation. Optional desktop features are discovered [per session](ARCHITECTURE.md#operation-availability).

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

**Proposed SDK (v2):** Commands declare `kind = "view"`, `"invoke"` or `"both"`. `Context` adds a request-scoped host handle, deadline and cancellation token. The daemon supplies the registered command, validated arguments, caller's working directory when allowed, `available_operations` for the current session and effective grants. A plugin cannot supply its own caller identity or grant set.

| Handler | Input | Result |
|---|---|---|
| `query(ctx, query)` | `text`, `scope` (`root`, `command` or `catalog`), resolved `layout`, `limit`, optional `cursor` and `filters` | Read-only `View` snapshot; required for `view` and `both` |
| `preview(ctx, token)` | Opaque token scoped to the source item and revision | Read-only `Preview`; required for lazy previews |
| `execute(ctx, action)` | Host-resolved target (`item_id` or view-level target for view-wide / empty-view actions), `action_id` and validated control input, if any | `ActionOutcome`; required for actionable rows or view-level actions |
| `invoke(ctx)` | Structured `ctx.args` without a view or item ID | `ActionOutcome`; required for `invoke` and `both` |

`command.invoke { command_id, args }` dispatches directly to `invoke`. Require JSON Schema `input_schema` and `output_schema` for every invokable command. Validate input before dispatch and `ActionOutcome.data` before delivery. A view-only command returns `not_invokable`. No synthetic query, guessed primary action or UI session is needed. A mutating command must bind to a declared headless action via `invoke_action`; resolve and authorize it before dispatch. Plain invocations are read-only by default.

`ActionOutcome` contains JSON `data` and ordered `ViewEffect`s. Only interactive sessions receive [effects](PROTOCOL.md#action-effects-and-navigation); CLI and MCP return the validated data and never open a window implicitly. A failed operation returns a typed error instead of success data or a success toast.

### View model

- **Phase 1:** `View` has optional `hero`, ordered `sections`, `parent` rows for hierarchies and optional `next_cursor`. Each section has a stable ID, optional heading and rows. A flat list maps to one untitled section. The hero is an actionable item with `expression` and `value`. Items have stable IDs, title, optional subtitle and icon, keywords, ordered text/badge accessories, child indicator, optional inline or lazy preview and ordered action references. First and second actions are primary and secondary. Validate IDs across the entire command, including the hero.
- **Phase 3:** Negotiate `filters`, `preview_media` and pagination. A filter has an ID, label, options, presentation hint (e.g. menu or category tabs) and selected value; changing it sends a new `session.query` revision with validated filter values rather than routing read-only filter or tab switches through `execute`. Use opaque cursors bound to query, sort order, directory generation and caller scope. Restart paging on invalidation. Image/PDF previews use bounded, typed chunks with a media type and total size; reject unsupported or oversized media before decoding. Default to metadata above 16 MiB. Cache decoded previews in memory by caller scope, item, content version and renderer settings; evict on change, revocation or session end.
- **Later extensions:** Sliders and widgets require negotiated features, stable control IDs and declared actions. Send committed control changes through `execute`; keep dragging and focus local. Render a labeled row or alternate supported layout when a feature is unavailable. Plugins never send Rune components or callbacks.
- **Forms, live preview and chat:** Negotiate one shared declarative form/live-preview view capability for parameterized inputs (used by both Snippets and Quicklinks) and a multiline composer for AI Chat. The form/preview contract lets plugins declare labeled fields and a generic template/encoding preview specification without plugin-specific code in `dwight-ui`; `dwightd` always re-validates and re-resolves submitted values in `execute`. Render conversations as a `list` of turns with stable IDs. Keep drafts in the UI and pass submitted values through `execute`, outside the search pipeline. The host applies ordered reply deltas to the active assistant turn via incremental `append_text` operations in [`view.patch`](PROTOCOL.md#session-state-and-streaming). Require composer support before offering chat.

### Typed host operations

Both deployment modes use the same async `ctx.host.call(operation)` API for general host operations (`CopyText`, `Paste`, `Open` and scoped plugin storage). In-process calls enter the daemon's policy dispatcher directly. Native plugins use `host.call` over the [stdio channel](#native-transport-and-example). Tightly coupled stateful first-party modules may use internal daemon/bridge services for specialized operations below while enforcing the exact same capability grants, resource scope and confirmation checks. The daemon associates each call with a live parent handler and checks the actual operation, its arguments, capability grants, resource scope and confirmation requirement. Queries and previews have read-only access. Built-ins must use this interface for privileged work; a trusted external binary can [independently access the OS](#host-requirements).

| Operation | Required capability | Success result |
|---|---|---|
| `ListApps` | `os:apps:read` | Scoped catalog of stable app IDs and metadata |
| `LaunchApp { app_id }` | `os:apps:launch` | App ID and focus disposition |
| `Open { target }` | `os:open` plus grants for the resolved target | Opened target and focus disposition |
| `CopyText { text }` | `clipboard:write` | Copy acknowledgement |
| `Paste { text }` | `os:paste` plus clipboard grants when needed | Paste acknowledgement for the UI's verified target |
| `StoreGet`, `StorePut`, `StoreDelete` | Plugin-scoped (no general `fs:write` needed) | Atomic KV/blob reads and writes under `data/<plugin-id>/` |
| `ReadCalendar`, `ReadContacts` | `os:calendar:read` or `os:contacts:read`, respectively | Scoped records (with push-down query/field filtering) |
| `ListClipboardEntries`, `UpdateClipboardEntry` | `clipboard:monitor` and an active Clipboard History view | Filtered metadata/snippet rows or local-change confirmation; no clipboard write |
| `GetWindowTarget`, `PlaceWindow` | `os:windows:read`; placement also requires `os:windows:manage` | Opaque target reference or applied bounds |
| `StartChat`, `CancelChat` | `network:ai` scoped to the chosen provider for generation; cancellation remains available after revocation | Async stream handle (`request_id`) owned by the daemon's chat session (returns immediately without holding `execute` open), or cancellation acknowledgement |

The host handles [confirmations](ARCHITECTURE.md#os-ownership) before dispatching a protected operation. A plugin cannot assert that the user approved it. Return a typed result or error per call; never apply view effects as a substitute for OS work. Additional filesystem and system operations must define their capabilities, argument checks and result types before the corresponding module ships.

### Phase 1 acceptance examples

These examples specify the in-process contract. The MCP adapter that exposes `dwight_calculate` is scheduled for [Phase 4](ROADMAP.md#phase-4-mcp-and-system-integrations).

1. `dwight calc "32% of 540" --json` and `dwight_calculate` map to `@builtin/calculator:calculate` with `{"expression":"32% of 540"}`. `invoke` returns `{"value":172.8}` without touching the clipboard. The GUI's root query renders the same value as a hero. `Enter` invokes its `copy` action, awaits `CopyText`, then dismisses and restores focus. A denied copy keeps the answer visible.
2. Searching `term` selects a catalog item by app ID. `Enter` invokes `@builtin/app-launcher:open:launch`, awaits `LaunchApp` and dismisses without taking focus back from the target. Failure leaves the palette open. The `open` command declares `kind = "both"` and `invoke_action = "launch"`. The action requires `os:apps:launch` and allows headless and pending activation. `dwight run app-launcher:open "Ghostty"` resolves the name to a unique ID or returns an ambiguity error before launching.

## Native transport and example

**Current v1:** JSON-RPC 2.0 over stdio, four-byte big-endian length and up to 8 MiB of UTF-8 JSON per frame. Stdout is protocol-only; diagnostics go to stderr. `plugin.version` returns `1`. `plugin.query`, `plugin.preview` and `plugin.execute` run sequentially. Handler errors share `-32000`. See the [Hello implementation](../examples/hello/src/lib.rs), [entrypoint](../examples/hello/src/main.rs) and [v1 manifest](../examples/hello/plugin.toml). `cargo test -p dwight-plugin-hello` exercises both deployment modes.

**Proposed v2:** Keep the framing and replace `plugin.version` with `plugin.initialize`. To prevent stray dependency `println!` calls from corrupting length-prefixed frames, `serve()` isolates the protocol channel at startup—duplicating FD 1 for protocol writes and redirecting FD 1 → FD 2 (or using a host-inherited dedicated socketpair FD). The plugin protocol evolves independently of client RPC. The v1 example remains a test fixture until ported; the v2 host rejects v1-only manifests with `unsupported_version` and an upgrade instruction. Never silently downgrade or infer support from the package version.

1. **Initialize.** After trust approval, the host offers versions, features, validated plugin settings, plugin data directory and maximum grants. The plugin selects the highest common version and supported feature subset and declares its concurrency limit. Reject incompatible versions or missing required features before dispatch. Grants are ceilings; recheck every operation against current policy.

2. **Multiplex.** Dispatch `plugin.query`, `plugin.preview`, `plugin.execute` and `plugin.invoke` with unique request IDs. Read frames independently of handler execution; serialize frame writes. Replies may arrive out of order. Each `host.call` uses a distinct plugin-originated ID and `parent_request_id`. Resolve replies and cancellations even while handlers await host work. Serial plugins may limit active handlers to one without blocking the reader.

3. **Cancel.** Forward `$/cancelRequest` with the plugin request ID. Signal the handler's cancellation token, drop queued work, reject further child calls and settle once with `cancelled` if no change was committed. Ignore late reads. Prioritize user actions over queued speculative previews. On deadline, stop waiting and allow a bounded grace period before restarting an unresponsive process. Acknowledged cancellation never counts as a crash. Never retry a mutation of unknown outcome.

4. **Evolve.** Use the [typed error envelope](PROTOCOL.md#action-validation-and-errors) for handler failures. Ignore unknown optional fields. Negotiate new variants; fall back to metadata or text for unknown presentation content. Reject unsupported operations, required effects or action types with `unsupported_feature` before applying them. Do not lose a whole result list because one optional accessory is unknown.

### Copying text from a native plugin (v2)

The plugin waits for `host.call` (request 31) inside `plugin.execute` (request 10). Its reader must keep processing frames while the handler waits, even with a concurrency limit of one. If the desktop rejects the clipboard write, both calls report failure.

![The daemon sends action 10 to the plugin, checks its child request 31 and asks the palette to copy. The clipboard acknowledgement completes request 31 before the plugin can finish action 10.](images/plugin-host-call.svg)

## Host requirements

- **Discovery:** Load `plugin.toml` and the platform-specific executable from the [local data directory](CONFIGURATION.md#settings-and-local-data). Reject duplicate IDs, external claims to `@builtin/` or `@core/` IDs, unsupported protocol versions and invalid schemas.
- **Registration:** A command declares a unique name within its plugin, title, kind and capability requirements. View commands declare layouts and may register a [root provider](SEARCH.md#root-search). Only an invokable command with valid schemas and `expose_to_mcp = true` is eligible for [MCP publication](MCP.md#authorization-and-confirmation).
- **Action policy:** Declare each action's ID, title, capabilities, `destructive`, `headless` and `allow_pending_enter` flags and, where required, a confirmation description. Rows reference registered actions by ID. Reject undeclared IDs, unauthorized parameters and capabilities outside the plugin's declared permissions. The host can require stronger checks than the manifest. Pending Enter is restricted to the built-in app launcher’s `launch` and calculator’s `copy` actions and is disabled whenever confirmation is required. Display the host-resolved target and arguments in confirmations.
- **Capabilities:** Use the [capability names in each feature guide](README.md#permissions) for built-in operations. Reserve `shell:exec` for explicit process execution and `network` for general network access. Scoped grants such as `network:rates` and `network:calendar` authorize only their named integrations. Reject unknown capability names during registration. No capability is granted merely by declaring it.
- **Trust:** A native binary runs with the user's OS privileges. Bind approval to the plugin ID, executable and manifest contents. Require reapproval on changes to either file, including root triggers, permissions or MCP declarations. Only executable rebuilds in an explicitly enabled local development session may skip repeat prompts; manifest changes always require approval. Revoke active grants and stop the old process when approval expires. An empty permission list does not sandbox a process.
- **Isolation:** Supervise external processes with deadlines, idle shutdown and bounded restarts. Built-ins share the daemon's process and must cooperate with cancellation.
- **Development:** `dwight plugins new <name>` will scaffold a Cargo project and manifest. `dwight plugins dev` will rebuild and restart the selected binary while the palette stays open.

### Example v2 manifest

This numeric calculator can return data without clipboard permission. Only its interactive copy action requests that permission.

```toml
id = "@builtin/calculator"
protocol_version = 2
permissions = ["clipboard:write"]

[[commands]]
name = "calculate"
title = "Calculate"
kind = "both"
capabilities = []
default_layout = "compact"
supported_layouts = ["compact", "list", "preview"]
expose_to_mcp = true
input_schema = { type = "object", properties = { expression = { type = "string" } }, required = ["expression"], additionalProperties = false }
output_schema = { type = "object", properties = { value = { type = "number" } }, required = ["value"], additionalProperties = false }

[commands.root]
mode = "live"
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
```

For native external v2 plugins distributed across platforms, map target triples to relative executable paths under `[targets]`:

```toml
[targets]
"aarch64-apple-darwin" = "bin/dwight-plugin-example-macos-arm64"
"x86_64-unknown-linux-gnu" = "bin/dwight-plugin-example-linux-x86_64"
"x86_64-pc-windows-msvc" = "bin/dwight-plugin-example-windows-x86_64.exe"
```
