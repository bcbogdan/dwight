# Control API and local palette operations

[Dwight docs](README.md) · [Glossary](domain.md) · [Core data model](CORE-DATA-MODEL.md) · Planned

[Palette sessions](#session-state-and-streaming) and [desktop adapters](#desktop-adapters) use typed Rust calls and events inside the app. The planned CLI launches the app through native activation and uses the control API for everything else that needs the resident. The stdio MCP adapter always uses the control API. The [native plugin protocol](PLUGINS.md#native-transport-and-example) uses a separate channel.

## Connection and initialization

- **Endpoint:** Use `dwight/control.sock` under the macOS per-user temporary directory resolved via `confstr(_CS_DARWIN_USER_TEMP_DIR)` (not `$TMPDIR` alone, so SSH sessions match LaunchServices' `/var/folders/...` directory instead of falling back to `/tmp`) or Linux `$XDG_RUNTIME_DIR`. Enforce macOS's 104-byte `sockaddr_un.sun_path` limit; if the `confstr` path would exceed `sun_path`, fall back to `/tmp/dwight-$UID/control.sock` (or `/tmp/dwight-dev-$UID/control.sock` for development builds). Open or create the private directory with `O_NOFOLLOW` (without following symlinks), requiring user ownership, `0700` directory mode and a `0600` socket. Reject symlinks and unsafe paths. Future Windows target: `\\.\pipe\dwight-<user-SID>-control` with a local-only, user-only ACL.
- **Lifetime:** A missing resident returns `service_unavailable`. Only explicit CLI `dwight ui open` may [launch the app](ARCHITECTURE.md#startup-and-recovery) via single-instance activation. Pure CLI calculations bypass IPC. MCP always uses the resident for tools and resources.
- **Framing:** JSON-RPC 2.0, one UTF-8 message per frame with a four-byte big-endian length. Reject frames above 8 MiB before allocation. Keep control I/O off the input thread.
- **Limits:** Cap concurrent requests and buffered bytes per connection and across all connections, and cap the number of connections. Count partly received frames. Proposed totals: 16 connections, 16 requests and 32 MiB. Return retryable `busy` over a request cap and refuse extra connections. Page large results and disconnect stalled readers. External work never uses [capacity reserved for the desktop](ARCHITECTURE.md#keeping-work-off-the-input-path).
- **Identity:** Establish [peer identity](#local-peer-identity) before accepting work. `initialize` fixes the caller context (`cli` or, later, `mcp`) for the connection. Reject role changes.
- **Version:** `initialize` also sends one integer, `protocol_version`. On a mismatch return `incompatible_version` with the resident's integer and close the connection. This catches an updated client talking to an older running app. No feature negotiation.
- **Scope:** Validate arguments and returned fields for each fixed method. Apply caller policy before discovery, matching, dispatch and delivery, including caches and counts. Return `permission_denied` for denied operations and `unsupported_feature` for unsupported ones. Never expose palette sessions, private bindings or view events.
- **Cancellation:** `$/cancelRequest` names an outstanding request on that connection. Disconnect withdraws uncommitted work. Never automatically repeat a mutation after losing its reply.

| Method | Contract |
|---|---|
| `search` | Bounded matches from the permitted local catalog, with its [readiness](#catalog-readiness). Treat shortcuts as text. No plugin queries or diagnostics. |
| `explain` | CLI only. Return [score contributions](SEARCH.md#explaining-a-ranking) and readiness from the same permitted scoring pass. |
| `launch` | Accept exactly one nonempty `name` or `app_id`. Resolve one permitted [installation](plugins/APP-LAUNCHER.md#terminal-and-mcp), bind its version and authorize launch. Return submission status and app ID only. |
| `calculate` | Use the resident for cached rates (`rates_unavailable` if missing). Pure CLI input always calls the shared evaluator directly, including over SSH. MCP always uses the resident. |
| `plugins.list` | Return only discoverable plugins and permitted metadata. |
| `ui.open` | Show a permitted destination in the running app. Return activation status only. |

CLI never trains history; MCP neither reads nor trains it. Add dedicated file reads and granted MCP `resource.read` with their consumers. Each mutation resolves its own declared action and exact target. No generic plugin dispatch.

### Catalog readiness

`search` and `explain` include `catalog`: `ready`, `indexing` or `failed`, covering permitted sources only. An empty list means no match only when `ready`. A failed refresh that keeps an earlier snapshot is still `ready`.

Until the first app load succeeds, `launch` cannot tell a missing app from an unseen one. Return retryable `not_ready` while indexing and `plugin_unavailable` after a failed first load. Reserve `app_not_found` for a ready catalog.

### Opening a destination

Argument-free `dwight ui open` uses native activation. For an explicit destination:

1. If Dwight is running, connect and call `ui.open`.
2. Otherwise launch it without arguments, wait a bounded time for the control socket, then complete the same peer and version checks and call `ui.open`. Return `service_unavailable` if the socket never becomes ready.

Never pass a destination through native activation or the app's command line. Check the destination, layout hint and arguments against caller scope. Reject desktop-only destinations, session IDs, selection handles, actions, approvals and simulated input. The app creates a local session and requires user interaction to act. Return `busy` instead of replacing a palette the user has typed in or a visible confirmation.

## Local peer identity

Both ends check the connected peer. A user mismatch closes the connection.

| Level | Evidence | Limit |
|---|---|---|
| `uid_only` | Kernel peer credentials (`SO_PEERCRED` on Linux, `LOCAL_PEERCRED` on macOS) | Same OS user. Another program can claim either caller context or impersonate the resident by binding the endpoint. |
| `verified` | Platform evidence binding the connected process to the expected executable, role and signing identity | Identifies the program. A script or agent can still launch it. Verification grants no authority by itself. |

Use the strongest qualified check in both directions. Never trust a reported role, path or PID as proof. On Linux, `SO_PEERCRED` (`uid_only`) keeps OS-consent headless reads `unsupported_platform` until race-free executable verification (such as `SO_PEERPIDFD` plus verified binary identity) is qualified; on macOS, test race-free signing checks [before enabling the socket](ROADMAP.md#qualification-by-capability). Refuse a failed qualified check without downgrade. Qualify Windows separately.

External access relying on Dwight's OS consent, including cached data, requires `verified` peers, OS permission, caller grants and [headless consent](CONFIGURATION.md#headless-consent). Return `unsupported_platform` when verification is unavailable and `permission_denied` for missing grants. Neither a prompt nor an MCP tool grant can confer OS access. In-app actions use the app's own authorization and OS checks.

Keep development [settings, endpoint and data](CONFIGURATION.md#settings-and-local-data) separate. Start development builds explicitly. Reject release/development mismatches; use test adapters for consent and confirmation until stable development identities can be verified. No setting lowers release requirements.

<a name="session-state-and-streaming"></a>

## Local palette session

The [core data model](CORE-DATA-MODEL.md#sessions-and-snapshots) defines every session call, phase and identity.

1. **Open.** `open_session` synchronously constructs a concrete Rust `Session` from ready memory. Accept typing immediately. Load missing data asynchronously. The UI owns draft text, IME, caret, highlight, scrolling, focus and layout.
2. **Query.** Call `query(ViewRequest { destination, text, filters })` once per committed edit or filter change. [Root Search](SEARCH.md#routing-a-query) chooses one route for nonempty text. Give every attempt a fresh `RequestStamp`, even for unchanged text. Retire obsolete attempts and cancel uncommitted work. Accept only the expected attempt with live registration, policy and deadline, and only rows that are still live and authorized.
3. **Publish.** Publish a whole immutable snapshot and its private bindings atomically, with a phase, exactly one of `Rows`, `Answer` or `Message`, and any recovery controls. Filename search can publish several under one stamp with rising sequences. Once the user interacts, keep the displayed rows and order.
4. **Notify.** Wake the UI to read the latest snapshot; wakeups and redraws may coalesce. Deliver every action settlement once through a separate queue. Defer patches and streamed chunks until a consumer needs them.
5. **Activate.** `activate` takes one opaque `SelectionHandle` from the last displayed frame. On async routes and unseen frames, [early Enter](PALETTE.md#fast-typing-and-activation) needs a fresh press once results appear. Closing or dropping the session cancels reads and uncommitted actions.
6. **Page and preview.** `load_more` appends under the current stamp. After 25 ms on a selection, `preview` starts a cancellable lazy read tied to that item and version. Each has its own read identity, so neither retires rows, bindings or the other read. Discard obsolete or incomplete content.

![The session owner rejects obsolete work and publishes the latest local snapshot.](images/search-stream.svg)

<a name="desktop-bridge-reverse-rpc"></a>

## Desktop adapters

First-party built-in modules and the [core](PLUGINS.md#typed-host-operations) call injected `dwight-os` adapters in the resident process, concentrating capability and policy enforcement at real trust boundaries (OS/TCC permissions, user-configured roots and exclusions, external CLI/MCP callers over `control.sock`, destructive confirmations and future unsandboxed third-party native plugins). Add Paste and window operations with their consumers. External callers cannot register or call adapters.

Check the originating desktop and target again at dispatch. Without an eligible desktop return `ui_unavailable`; never redirect to another login. Run blocking work, including target checks, off the input thread and schedule only short main-thread OS calls there. Never hold a session lock during a filesystem check, an OS call or while awaiting an adapter.

An adapter gets 2 s including queueing, or an external caller's earlier deadline. The clock starts at dispatch, after any [confirmation](#action-validation-and-errors). For [app launch](plugins/APP-LAUNCHER.md#launch-handoff) this covers submission only. Never wait for startup or focus to acknowledge dispatch. Copy still needs a successful clipboard write. Cancel expired reads. Never start expired work. Return `timeout` for reads or definite nonexecution and `outcome_unknown` for uncertain mutations.

File listings and content searches are reads with [their own limits](plugins/FILE-SEARCH.md#macos-picker), not adapter mutations. Cancellation terminates and reaps their helper processes.

## Action validation and errors

**Local bindings.** The [core](CORE-DATA-MODEL.md#actions) privately retains `Copy(text)`, scoped `Open(target)`, internal `LaunchApp(app_id, version)` or a plugin-defined `run` binding behind each `SelectionHandle`. Cosmetic updates preserve it. Opaque per-offer `SelectionHandle`s are never reused across withdrawals, so withdrawal or a change in meaning invalidates old handles naturally without extra value-revival tracking, returning `stale_view` even if identical values reappear. In Root Search, a replacement catalog item requires a fresh search and selection. Keep [file plans](plugins/FILE-MANAGER.md#review-and-apply-changes) and [GIF media](plugins/GIF-PICKER.md#media-and-session-contract) local and revalidate their versions at use.

**Concurrency and commit.** Suppress repeats and allow one unsettled action per session (`busy` for another). Cancellation remains available while busy. Track accepted work by `OperationId` beyond dismissal. Follow [Commit at most once](CORE-DATA-MODEL.md#commit-at-most-once): keep simple non-destructive effects (`Copy`, `LaunchApp`, `Open`) on the lean commit path (live `SelectionHandle`, off-lock target check, brief zero-I/O `Open -> Committed` transition), while reserving full two-phase reviewed plans, confirmation and per-entry `CommitPermit` machinery for genuinely destructive or multi-step mutations (File Manager batches, Trash, Rename, Force Quit, Power). Independent native mutations commit at dispatch. Earlier edits, dismissal, replacement, cancellation, revocation or disconnect prevent execution. Never replay committed work. Learn only on eligible `Opened` with a current [HistoryEpoch](CORE-DATA-MODEL.md#learn-save-and-clear).

**Confirmation.** Resolve the exact operation, target and arguments from the [declaration](PLUGINS.md#root-search-strategies) and binding or validated request. Deny unresolved or uncovered operations. Bind approval to the requester and request contents, revalidate before dispatch and consume it once. Never prompt mid-handler.

- **Desktop and MCP:** The app displays its own prompt and holds the request open. Neither agent nor adapter receives a confirmation ID. Allow four outstanding app prompts including one visible.
- **CLI:** No current method needs confirmation. Refuse any CLI request that does with `confirmation_required`, even on an interactive terminal, and never open an app prompt for it. Design terminal approval with the first method that needs it.
- **Expiry:** Allow 60 s from the request, or an external caller's earlier deadline. Approval starts the separate [adapter deadline](#desktop-adapters) and cannot extend an external deadline. Return `confirmation_required` without an eligible confirmation surface, `cancelled` on decline or withdrawal, and `timeout` on expiry. Close prompts and invalidate approval on cancellation, requester loss, binding replacement, revocation or expiry. Ignore late approvals.

Local failures are typed. On the wire use a numeric JSON-RPC `code`, display-safe `message` and `data` with `kind` and `retryable`. Canonical kinds:

`unsupported_feature`, `unsupported_layout`, `unsupported_platform`, `incompatible_version`, `permission_denied`, `ui_unavailable`, `service_unavailable`, `not_ready`, `confirmation_required`, `busy`, `cancelled`, `stale_view`, `timeout`, `plugin_unavailable`, `outcome_unknown`, `rates_unavailable`, `invalid_expression`, `division_by_zero`, `numeric_limit`, `app_not_found`, `ambiguous_app`, `launch_failed`.

## Action effects and navigation

Navigate immediately to validated local state. Preserve stacked queries, cancel obsolete work and load destination data asynchronously. Each edit belongs to the active destination. Returning to a view repeats its query with fresh identities. A [layout switch](PALETTE.md#layout-resolution) preserves text and selection and requests no rows. Browsing a folder in Miller columns is navigation, not a layout switch.

Apply a toast, navigation or dismissal only once and only to the still-current origin. In Root Search, Calculator Copy closes on clipboard acknowledgement and app launch closes on OS submission. A failure before submission keeps the current palette open. Later failures and unknown outcomes appear in the [menu bar](CORE-DATA-MODEL.md#outcomes-after-dismissal) once the view has closed. Late replies cannot close a newer view.
