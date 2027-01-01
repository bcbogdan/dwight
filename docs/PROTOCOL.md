<a name="client-protocol-v1"></a>

# Control API v1 and local palette operations

[Dwight docs](README.md) · [Glossary](domain.md) · [Core data model](CORE-DATA-MODEL.md) · Planned

[Palette sessions](#session-state-and-streaming) and [desktop adapters](#desktop-adapters) use typed Rust calls and events inside the app. Phase 1a has no socket: `dwight ui open` uses native activation to open Root Search. Phase 1b introduces the control API for the CLI. The stdio MCP adapter joins in Phase 4. The [native plugin protocol](PLUGINS.md#native-transport-and-example) has its own channel and version.

## Connection and initialization

- **Endpoint:** Use `dwight/control.sock` under the macOS per-user temporary directory or Linux `$XDG_RUNTIME_DIR`. For the `/tmp/dwight-$UID/control.sock` fallback, open or create the private directory without following symlinks. Require user ownership, `0700` directory mode and a `0600` socket. Reject symlinks and unsafe paths. Future Windows target: `\\.\pipe\dwight-<user-SID>-control` with a local-only, user-only ACL.
- **Lifetime:** A missing resident returns `service_unavailable`. Only explicit CLI `dwight ui open` may [launch the app](ARCHITECTURE.md#startup-and-recovery) via single-instance activation. Pure CLI calculations bypass IPC. MCP always uses the resident for tools and resources.
- **Framing:** JSON-RPC 2.0, one UTF-8 message per frame with a four-byte big-endian length. Reject frames above 8 MiB before allocation. Bound concurrent work and queued bytes per connection, page large results and disconnect stalled readers. Keep control I/O off the input thread.
- **Handshake:** Establish [peer identity](#local-peer-identity) before accepting work. `initialize` fixes the connection context (`cli` or `mcp`), highest common version and agreed features. Reject role changes. On `unsupported_version` report supported versions and close; never replace the running app.
- **Requests:** Allow scoped `search`, `plugins.list` and `command.invoke` with validated arguments. `ui.open` requests explicit activation of the running app. Add `resource.read` for granted MCP resources. Require declared invocations for file previews and mutations. Return bounded data, never palette sessions, action bindings or view events. Reject unknown or unnegotiated operations with `unsupported_feature`.
- **Scope:** Apply caller policy before discovery, provider dispatch and delivery. A denied operation returns `permission_denied`. From Phase 1b a CLI negotiating `search.explain` may request `search` with `explain: true` for [permitted catalog matches](SEARCH.md#explaining-a-ranking). Omit diagnostics otherwise.
- **Cancellation:** `$/cancelRequest` names an outstanding request on that connection. Disconnect withdraws uncommitted work. Never automatically repeat a mutation after losing its reply.

**Activation boundary:** Treat `ui.open` as a request to show a permitted destination. Validate the command, layout and arguments against caller scope even on cold launch. Never accept a session ID, action, approval or simulated input. The app creates its own local session and requires user interaction to run an action. Return activation status only.

## Local peer identity

Both ends check the connected peer. A user mismatch closes the connection.

| Level | Evidence | Limit |
|---|---|---|
| `uid_only` | Kernel peer credentials (`SO_PEERCRED` on Linux, `LOCAL_PEERCRED` on macOS) | Same OS user. Another program can claim either caller context or impersonate the resident by binding the endpoint. |
| `verified` | Platform evidence binding the connected process to the expected executable, role and signing identity | Identifies the program. A script or agent can still launch it. Verification grants no authority by itself. |

Use the strongest qualified check in both directions. Never trust a reported role, path or PID as proof. Linux currently assumes `uid_only`; test race-free signing checks on macOS [before enabling the socket in 1b](ROADMAP.md#checks-before-enabling-later-integrations). Refuse a failed qualified check without downgrade. Qualify Windows separately.

External access relying on Dwight's OS consent, including cached data, requires `verified` peers, OS permission, caller grants and [headless consent](CONFIGURATION.md#headless-consent). Return `unsupported_platform` when verification is unavailable and `permission_denied` for missing grants. Neither a prompt nor an MCP tool grant can confer OS access. In-app actions use the app's own authorization and OS checks.

Keep development [settings, endpoint and data](CONFIGURATION.md#settings-and-local-data) separate. Start development builds explicitly. Reject release/development mismatches; use test adapters for consent and confirmation until stable development identities can be verified. No setting lowers release requirements.

## Session state and streaming

These labels describe **in-process operations and events only**. The core owns navigation, committed queries, layouts, results, previews, bindings and work cancellation. Rune owns draft text, IME composition, caret, highlight, scroll, focus and rendering.

1. **Open and navigate.** `session.open` creates a `session_id` and active-view snapshot. `session.push`, `session.pop` and `session.set_layout` preserve stacked queries and assign a fresh `view_id` on every activation, even on return. `session.close` cancels reads and uncommitted actions. Discard a late open after dismissal.
2. **Query.** Keep typing while opening. Submit the latest committed draft once when ready. Each committed edit increments `revision`; `session.query` carries the full text. In Root Search [choose one route](SEARCH.md#routing-a-query) and accept only its expected job for the current `(session_id, view_id, revision)`. Cancel obsolete reads and uncommitted actions. Keep at most one replacement query per busy sequential handler.
3. **Publish.** The session owner serializes merges, checking grants and source generations. Phase 1a publishes complete [snapshots](CORE-DATA-MODEL.md#sessions-and-snapshots). From Phase 3 apply `view.patch` changes atomically by stable key (plugin, command, item ID), including ordering, loading state and, from Phase 5, ordered `append_text` deltas. Coalesce redraws by replacing the pending `view.snapshot` with the latest complete local snapshot. `session.snapshot` reads that state directly. Never roll back the displayed revision or drop text while coalescing.
4. **Preview.** Render inline content immediately. After a 25 ms dwell, `preview.fetch` starts a cancellable read tied to the active identifiers, item key, generation and request ID. Discard stale or incomplete content on selection or version change.
5. **Activate.** Phase 1a requires a fresh keypress if Enter precedes results. Phase 1b permits [pending Enter](PALETTE.md#fast-typing-and-activation) only for eligible local results after `local_complete`.

![The session owner rejects obsolete work and publishes the latest local snapshot.](images/search-stream.svg)

<a name="desktop-bridge-reverse-rpc"></a>

## Desktop adapters

The [policy dispatcher](PLUGINS.md#typed-host-operations) calls injected adapters in the resident process. Phase 1a uses a static allowlist for app discovery, launch and calculator `CopyText` (`ui.copy_text`). Add paste, native data reads, window operations and `ui.confirm` with their first consumers. External callers cannot register adapters or invoke adapter methods directly.

Check the originating desktop and target again at dispatch. Without an eligible desktop return `ui_unavailable`; never redirect to another login. Run blocking work off the input thread and schedule only short main-thread OS calls there. Never hold a session lock while awaiting an adapter.

Use the earlier of the parent deadline and 2 s including queueing, except for [confirmation](#action-validation-and-errors). For [app launch](plugins/APP-LAUNCHER.md#launch-handoff) this deadline covers submission only. Never wait for startup or focus to acknowledge dispatch. Copy still needs a successful clipboard write. Cancel expired reads and prompts. Never start expired work. Return `timeout` for reads or definite nonexecution and `outcome_unknown` for uncertain mutations.

## Action validation and errors

**Local bindings.** On publication retain the declared action and [plugin-supplied](PLUGINS.md#view-model) opaque `target`, exact `value` and `version` where present. Local `action.execute` selects this immutable binding by session, view, revision, action ID and either `(item_key, item_generation)` or `view_generation` for view-wide and empty-view actions. The palette supplies only identifiers and validated control input. Drop obsolete bindings on replacement or departure.

The [core data model](CORE-DATA-MODEL.md) describes the Phase 1a binding lifecycle. Later, keep [file plans](plugins/FILE-MANAGER.md#review-and-apply-changes) and [GIF media](plugins/GIF-PICKER.md#media-and-session-contract) in session memory. Bind a versioned reference and resolve it again before dispatch. Neither handle crosses the control socket.

Advance the relevant generation when an action, target, value, version or input contract changes. Preserve it for cosmetic changes such as moving a row. Streaming changes Copy Response's value while Stop remains bound to the same stream. Without binding fields, advance on any content change except position.

Reject missing or superseded bindings with `stale_view`. Pass stored values unchanged to `execute`; if the handler cannot honor the exact target and version, return `stale_view`. External `command.invoke` resolves its own declared action from validated arguments without selecting a palette row.

**Concurrency and commit.** Allow concurrent reads and one `action.execute` per session. Suppress repeat activation and return `busy` for another mutation. A `cancels_stream` action always has access to cancellation only. Starting a stream settles when its handle returns.

- **Before commit:** Recheck grants, availability, deadline and any revision and binding immediately before the first state change. For local operations, queued work stays cancellable: the adapter or service takes a [single-use permit](CORE-DATA-MODEL.md#commit-exactly-once) immediately before the OS call or write. For an independently mutating native handler, commit at dispatch to the child. Cancellation, dismissal, supersession, revocation or external disconnect before commit prevents execution.
- **After commit:** Never assume cancellation or replay work. Reauthorize subsequent operations. Retain [learning signals](SEARCH.md#learning-from-selections) only for eligible confirmed successes. If the result becomes uncertain, report `outcome_unknown` and let the user verify it.

**Confirmation.** Phase 1a excludes confirmable actions. Later, resolve the exact operation, target and arguments from the [declaration](PLUGINS.md#host-requirements) and binding or invocation before calling the handler. Deny unresolved or uncovered operations. Bind approval to the requester and request contents, revalidate before dispatch and consume it once. Never prompt mid-handler.

- **Desktop and MCP:** The app displays its own `ui.confirm` prompt and holds the request open. Neither agent nor adapter receives a confirmation ID. Allow four outstanding app prompts including one visible.
- **Interactive CLI only:** `command.invoke` with `interactive_terminal: true` may receive `confirmation_challenge` with a single-use `confirmation_id`, summary and expiry. On approval resubmit the unchanged invocation with that ID and a fresh RPC ID on the same connection. Allow one challenge per connection. The flag proves neither identity nor approval. Unattended calls fail with `confirmation_required`.
- **Expiry:** Use the earlier of 60 s or the original deadline. Resubmission never extends it. Return `confirmation_required` without an eligible confirmation surface, `cancelled` on decline or withdrawal, and `timeout` on expiry. Close prompts and invalidate approval on cancellation, requester loss, binding replacement, revocation or expiry. Ignore late approvals.

Local failures are typed. On the wire use a numeric JSON-RPC `code`, display-safe `message` and `data` with `kind` and `retryable`. Canonical kinds:

`unsupported_version`, `unsupported_feature`, `unsupported_layout`, `unsupported_platform`, `permission_denied`, `ui_unavailable`, `service_unavailable`, `confirmation_challenge`, `confirmation_required`, `not_invokable`, `busy`, `cancelled`, `stale_view`, `timeout`, `plugin_unavailable`, `outcome_unknown`, `rates_unavailable`, `invalid_expression`, `division_by_zero`, `numeric_limit`, `app_not_found`, `ambiguous_app`, `launch_failed`.

## Action effects and navigation

The session owner serializes transitions. Validate all effects against the current source view and revision, then apply `session.effects` once with any destination snapshot. Allow a toast followed by at most one final `PushView`, `PopView`, `SetLayout`, `Refresh` or `CloseOverlay`. Refresh creates a new activation. Reject invalid destinations and discard stale effects. Report completed OS work separately.

Cancel pending activation on transition. Buffer edits while navigation is pending. Apply them to the destination on success or the original view on failure and submit one `session.query`. On dismissal discard the buffer.
