# Control API and local palette operations

[Dwight docs](README.md) · [Glossary](domain.md) · [Core data model](CORE-DATA-MODEL.md) · Planned

[Palette sessions](#session-state-and-streaming) and [desktop adapters](#desktop-adapters) use typed Rust calls and events inside the app. Phase 1a has no socket: `dwight ui open` uses native activation to open Root Search. Phase 1b introduces the control API for the CLI. The stdio MCP adapter joins in Phase 4. The [native plugin protocol](PLUGINS.md#native-transport-and-example) uses a separate channel.

## Connection and initialization

- **Endpoint:** Use `dwight/control.sock` under the macOS per-user temporary directory or Linux `$XDG_RUNTIME_DIR`. For the `/tmp/dwight-$UID/control.sock` fallback, open or create the private directory without following symlinks. Require user ownership, `0700` directory mode and a `0600` socket. Reject symlinks and unsafe paths. Future Windows target: `\\.\pipe\dwight-<user-SID>-control` with a local-only, user-only ACL.
- **Lifetime:** A missing resident returns `service_unavailable`. Only explicit CLI `dwight ui open` may [launch the app](ARCHITECTURE.md#startup-and-recovery) via single-instance activation. Pure CLI calculations bypass IPC. MCP always uses the resident for tools and resources.
- **Framing:** JSON-RPC 2.0, one UTF-8 message per frame with a four-byte big-endian length. Reject frames above 8 MiB before allocation. Bound concurrent work and queued bytes per connection, page large results and disconnect stalled readers. Keep control I/O off the input thread.
- **Identity:** Establish [peer identity](#local-peer-identity) before accepting work. `initialize` fixes the caller context (`cli` or, later, `mcp`) for the connection. Reject role changes. No feature negotiation.
- **Scope:** Validate arguments and returned fields for each fixed method. Apply caller policy before discovery, matching, dispatch and delivery, including caches and counts. Return `permission_denied` for denied operations and `unsupported_feature` for unsupported ones. Never expose palette sessions, private bindings or view events.
- **Cancellation:** `$/cancelRequest` names an outstanding request on that connection. Disconnect withdraws uncommitted work. Never automatically repeat a mutation after losing its reply.

| Method | Contract |
|---|---|
| `search` | Bounded matches from the permitted local catalog. Treat shortcuts as text. No plugin queries or diagnostics. |
| `explain` | CLI only. Return [score contributions](SEARCH.md#explaining-a-ranking) from the same permitted scoring pass. |
| `launch` | Accept exactly one nonempty `name` or `app_id`. Resolve one permitted [installation](plugins/APP-LAUNCHER.md#terminal-and-mcp), bind its version and authorize launch. Return submission status and app ID only. |
| `calculate` | From 1b, use the resident for cached rates (`rates_unavailable` if missing). Pure CLI input always calls the shared evaluator directly, including over SSH. MCP always uses the resident. |
| `plugins.list` | Return only discoverable plugins and permitted metadata. |
| `ui.open` | Show a permitted destination in the running app. Return activation status only. |

CLI never trains history; MCP neither reads nor trains it. Add dedicated file reads and granted MCP `resource.read` with their consumers. Each mutation resolves its own declared action and exact target. No generic plugin dispatch.

**Activation boundary:** Check the destination, layout hint and arguments against caller scope even on explicit CLI cold launch. Reject desktop-only destinations, session IDs, actions, approvals and simulated input. The app creates a local session and requires user interaction to act.

## Local peer identity

Both ends check the connected peer. A user mismatch closes the connection.

| Level | Evidence | Limit |
|---|---|---|
| `uid_only` | Kernel peer credentials (`SO_PEERCRED` on Linux, `LOCAL_PEERCRED` on macOS) | Same OS user. Another program can claim either caller context or impersonate the resident by binding the endpoint. |
| `verified` | Platform evidence binding the connected process to the expected executable, role and signing identity | Identifies the program. A script or agent can still launch it. Verification grants no authority by itself. |

Use the strongest qualified check in both directions. Never trust a reported role, path or PID as proof. Linux currently assumes `uid_only`; test race-free signing checks on macOS [before enabling the socket in 1b](ROADMAP.md#checks-before-enabling-later-integrations). Refuse a failed qualified check without downgrade. Qualify Windows separately.

External access relying on Dwight's OS consent, including cached data, requires `verified` peers, OS permission, caller grants and [headless consent](CONFIGURATION.md#headless-consent). Return `unsupported_platform` when verification is unavailable and `permission_denied` for missing grants. Neither a prompt nor an MCP tool grant can confer OS access. In-app actions use the app's own authorization and OS checks.

Keep development [settings, endpoint and data](CONFIGURATION.md#settings-and-local-data) separate. Start development builds explicitly. Reject release/development mismatches; use test adapters for consent and confirmation until stable development identities can be verified. No setting lowers release requirements.

<a name="session-state-and-streaming"></a>

## Local palette session

1. **Open.** `open_session` synchronously constructs a concrete Rust `Session` from ready memory. Accept typing immediately. Load missing data asynchronously. The UI owns draft text, IME, caret, highlight, scrolling, focus and layout.
2. **Query.** Call `query` once per committed edit. [Root Search](SEARCH.md#routing-a-query) chooses one route for nonempty text. Give every attempt a fresh `RequestStamp`, even a replacement for unchanged text. Retire obsolete attempts and cancel uncommitted work. Accept only the expected attempt with live registration, relevant source snapshots, policy and deadline.
3. **Publish.** Publish a whole immutable [snapshot](CORE-DATA-MODEL.md#sessions-and-snapshots) and its private bindings atomically. Show exactly one of `Rows`, `Answer` or `Message`. Badges travel with rows. Coalesce redraws only; deliver each action settlement once. Defer patches and streaming until a consumer needs them.
4. **Activate.** `activate` selects the exact displayed action by identity. [Early Enter](PALETTE.md#fast-typing-and-activation) needs a fresh press once results appear. Closing or dropping the session cancels reads and uncommitted actions.
5. **Preview (Phase 3).** After 25 ms on a selection, start a cancellable lazy read tied to that item, version and a fresh request identity. Discard obsolete or incomplete content on selection or version change.

![The session owner rejects obsolete work and publishes the latest local snapshot.](images/search-stream.svg)

<a name="desktop-bridge-reverse-rpc"></a>

## Desktop adapters

The [core](PLUGINS.md#typed-host-operations) calls injected adapters in the resident process. Phase 1a permits scoped app discovery, launch and Calculator Copy. Add Paste, native reads, window operations and confirmation with their consumers. External callers cannot register or call adapters.

Check the originating desktop and target again at dispatch. Without an eligible desktop return `ui_unavailable`; never redirect to another login. Run blocking work off the input thread and schedule only short main-thread OS calls there. Never hold a session lock while awaiting an adapter.

Use the earlier of the parent deadline and 2 s including queueing, except for [confirmation](#action-validation-and-errors). For [app launch](plugins/APP-LAUNCHER.md#launch-handoff) this deadline covers submission only. Never wait for startup or focus to acknowledge dispatch. Copy still needs a successful clipboard write. Cancel expired reads and prompts. Never start expired work. Return `timeout` for reads or definite nonexecution and `outcome_unknown` for uncertain mutations.

## Action validation and errors

**Local bindings.** The [core](CORE-DATA-MODEL.md#actions) privately retains `Copy(text)`, scoped `Open(target)`, internal `LaunchApp(app_id, version)` or a plugin-defined `run` binding. Cosmetic updates preserve it. Withdrawal or a change in meaning invalidates it immediately. Return `stale_view` for the old binding even if identical values reappear. In Root Search, a replacement catalog item requires a fresh search and selection. Keep [file plans](plugins/FILE-MANAGER.md#review-and-apply-changes) and [GIF media](plugins/GIF-PICKER.md#media-and-session-contract) local and revalidate their versions at use.

**Concurrency and commit.** Suppress repeats and allow one unsettled action per session (`busy` for another). Cancellation remains available while busy. Track accepted work by `OperationId` beyond dismissal. Follow [Commit exactly once](CORE-DATA-MODEL.md#commit-exactly-once): serialize invalidation with final checks of the live binding, exact target, grants, desktop, availability and deadline. Consume a single-use `CommitPermit` immediately before mutation. Independent native mutations commit at dispatch. Earlier edits, dismissal, replacement, cancellation, revocation or disconnect prevent execution. Never replay committed work. Learn only on eligible `Opened` with a current [HistoryEpoch](CORE-DATA-MODEL.md#learn-save-and-clear).

**Confirmation.** Phase 1a excludes confirmable actions. Later, resolve the exact operation, target and arguments from the [declaration](PLUGINS.md#root-search-strategies) and binding or validated request. Deny unresolved or uncovered operations. Bind approval to the requester and request contents, revalidate before dispatch and consume it once. Never prompt mid-handler.

- **Desktop and MCP:** The app displays its own prompt and holds the request open. Neither agent nor adapter receives a confirmation ID. Allow four outstanding app prompts including one visible.
- **Interactive CLI only:** A confirmable method with `interactive_terminal: true` may return `confirmation_challenge` with a single-use `confirmation_id`, operation, target, arguments and expiry. Nothing has run. After approval resubmit the same method and unchanged arguments with that ID and a fresh RPC ID on the same connection. Bind the challenge to the requester, connection, method, exact resolved target and arguments. Allow one per connection. The flag proves neither identity nor approval. Unattended calls fail with `confirmation_required`.
- **Expiry:** Use the earlier of 60 s or the original deadline. Resubmission never extends it. Return `confirmation_required` without an eligible confirmation surface, `cancelled` on decline or withdrawal, and `timeout` on expiry. Close prompts and invalidate approval on cancellation, requester loss, binding replacement, revocation or expiry. Ignore late approvals.

Local failures are typed. On the wire use a numeric JSON-RPC `code`, display-safe `message` and `data` with `kind` and `retryable`. Canonical kinds:

`unsupported_feature`, `unsupported_layout`, `unsupported_platform`, `permission_denied`, `ui_unavailable`, `service_unavailable`, `confirmation_challenge`, `confirmation_required`, `busy`, `cancelled`, `stale_view`, `timeout`, `plugin_unavailable`, `outcome_unknown`, `rates_unavailable`, `invalid_expression`, `division_by_zero`, `numeric_limit`, `app_not_found`, `ambiguous_app`, `launch_failed`.

## Action effects and navigation

Navigate immediately to validated local state. Preserve stacked queries, cancel obsolete work and load destination data asynchronously. Each edit belongs to the active destination. A [layout switch](PALETTE.md#layout-resolution) preserves text and selection; request more data only if needed.

Apply a toast, navigation or dismissal only once and only to the still-current origin. In Phase 1a Root Search, Calculator Copy closes on clipboard acknowledgement and app launch closes on OS submission. Failure keeps the current palette open. Report completed work separately. Late replies cannot close a newer view.
