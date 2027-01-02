# Control protocol

[Dwight docs](README.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Planned

The control protocol is Dwight's one external API. The [CLI](cli.md) and the [MCP adapter](mcp.md) use it to reach the running app over a local socket. This doc covers the endpoint, framing, limits, methods, peer checks and wire errors.

Two other channels are separate:

| Channel | Used by | Documented in |
|---|---|---|
| Control protocol | CLI and MCP adapter, over `control.sock` | This doc |
| In-app Rust session | The palette, through typed calls and events inside the resident app | [Core](core.md#sessions-and-snapshots) |
| Native plugin protocol | The host and a supervised plugin child, over stdio | [Plugin SDK](plugins.md#native-transport-and-example) |

External callers never get a palette session, selection handle, private binding, view event or [desktop adapter](core.md#desktop-adapters).

## Connection and initialization

### Endpoint

| Platform | Release socket | Development socket |
|---|---|---|
| macOS | `dwight/control.sock` under the per-user temporary directory | `dwight-dev/control.sock` under the same directory |
| Linux | `$XDG_RUNTIME_DIR/dwight/control.sock` | `$XDG_RUNTIME_DIR/dwight-dev/control.sock` |
| Fallback on macOS and Linux | `/tmp/dwight-$UID/control.sock` | `/tmp/dwight-dev-$UID/control.sock` |
| Windows (future) | `\\.\pipe\dwight-<user-SID>-control` with a local-only, user-only ACL | Not yet specified |

- **macOS directory:** Resolve it with `confstr(_CS_DARWIN_USER_TEMP_DIR)`. Do not rely on `$TMPDIR` alone: an SSH session may lack it and would look in `/tmp` while LaunchServices uses `/var/folders/...`.
- **Fallback:** Use the `/tmp` path only when the preferred path would exceed `sockaddr_un.sun_path`. Enforce the 104-byte limit on macOS.
- **Private directory:** Open or create it with `O_NOFOLLOW`. Require ownership by the current user, mode `0700` on the directory and `0600` on the socket. Reject symlinks and unsafe paths. The same checks apply to fallback and development directories.
- **Locks:** Keep development locks in the development runtime directory, beside its socket.
- **Stale socket:** Only the instance-lock holder serves the endpoint or [removes a stale socket](architecture.md#startup-and-recovery).

### Connection rules

- **Lifetime:** A missing or unreachable resident returns `service_unavailable`. Only an explicit CLI `dwight ui open` may [launch the app](architecture.md#startup-and-recovery), through single-instance activation. Pure CLI calculations bypass the socket. MCP always uses the resident for tools and resources.
- **Framing:** JSON-RPC 2.0, one UTF-8 message per frame, prefixed by a four-byte big-endian length. Reject frames above 8 MiB before allocating memory for them. Keep control I/O off the input thread.
- **Limits:** Cap concurrent requests and buffered bytes, both per connection and across all connections. Also cap the number of connections. Count partly received frames. Proposed totals are 16 connections, 16 requests and 32 MiB. Return retryable `busy` over a request cap and refuse extra connections. Page large results and disconnect stalled readers. External work never uses [capacity reserved for the desktop](core.md#keeping-work-off-the-input-path).
- **Identity:** Establish [peer identity](#local-peer-identity) before accepting work. `initialize` fixes the caller context (`cli` or, later, `mcp`) for the connection. Reject role changes.
- **Version:** `initialize` also sends one integer, `protocol_version`. On a mismatch, return `incompatible_version` with the resident's integer and close the connection. This catches an updated client talking to an older running app. Add feature negotiation only when feature sets differ.
- **Scope:** Validate arguments and returned fields for each fixed method. Apply caller policy before discovery, matching, dispatch and delivery, including caches and counts. Return `permission_denied` for denied operations and `unsupported_feature` for unsupported ones.
- **Cancellation:** `$/cancelRequest` names an outstanding request on that connection. Disconnecting withdraws uncommitted work. An external request deadline also caps [confirmation](core.md#action-validation-and-errors) and [adapter work](core.md#desktop-adapters). Never automatically repeat a mutation after losing its reply.

### Methods

| Method | Contract |
|---|---|
| `search` | Return bounded matches from the permitted local catalog, with its [readiness](#catalog-readiness). Treat palette shortcuts as text. No plugin queries or diagnostics. |
| `explain` | CLI only. Return [score contributions](search.md#explaining-a-ranking) and readiness from the same permitted scoring pass. |
| `launch` | Accept exactly one nonempty `name` or `app_id`. Resolve one permitted [installation](plugin-app-launcher.md#terminal-and-mcp), bind its version and authorize launch. Return submission status and app ID only. |
| `calculate` | Use the resident for cached rates (`rates_unavailable` if missing). Pure CLI input always calls the shared evaluator directly, including over SSH. MCP always uses the resident. |
| `plugins.list` | Return only discoverable plugins and permitted metadata. |
| `ui.open` | [Show a permitted destination](#opening-a-destination) in the running app. Return activation status only. |

Methods resolve their own targets and return data, never palette effects. Each mutation resolves its own declared action and exact target. There is no generic plugin dispatch; revisit it, with its schemas, only when an independently declared command needs it. Add dedicated file reads and granted MCP `resource.read` with their consumers.

CLI requests never train [ranking history](core.md#ranking-history). MCP neither reads nor trains it.

### Catalog readiness

`search` and `explain` include `catalog`, which covers permitted sources only:

| `catalog` | Meaning of an empty list |
|---|---|
| `ready` | No match. A failed refresh that keeps an earlier snapshot is still `ready`. |
| `indexing` | Unknown. The first load is unfinished. |
| `failed` | Unknown. The first load failed. |

Until the first app load succeeds, `launch` cannot tell a missing app from an unseen one. Return retryable `not_ready` while indexing and `plugin_unavailable` after a failed first load. Reserve `app_not_found` for a ready catalog.

### Opening a destination

Argument-free `dwight ui open` uses native activation. For an explicit destination:

1. If Dwight is running, connect and call `ui.open`.
2. Otherwise launch it without arguments and wait a bounded time for the control socket. Complete the same peer and version checks, then call `ui.open`. Return `service_unavailable` if the socket never becomes ready.

Never pass a destination through native activation or the app's command line. Check the destination, layout hint and arguments against caller scope. Reject [desktop-only destinations](#desktop-only-commands), session IDs, selection handles, actions, approvals and simulated input.

The app creates a local session and requires user interaction to act. Return `busy` instead of replacing a palette the user has typed in or a visible confirmation.

## Local peer identity

Both ends check the connected peer. A user mismatch closes the connection.

| Level | Evidence | Limit |
|---|---|---|
| `uid_only` | Kernel peer credentials (`SO_PEERCRED` on Linux, `LOCAL_PEERCRED` on macOS) | Same OS user. Another program can claim either caller context or impersonate the resident by binding the endpoint. |
| `verified` | Platform evidence binding the connected process to the expected executable, role and signing identity | Identifies the program. A script or agent can still launch it. Verification grants no authority by itself. |

Use the strongest qualified check in both directions. Refuse a failed qualified check without downgrade. Never trust a reported role, path or PID as proof.

- **macOS:** Test race-free signing checks [before enabling the socket](roadmap.md#qualification-by-capability).
- **Linux:** `SO_PEERCRED` is `uid_only`. Headless reads that need OS consent stay `unsupported_platform` until race-free executable verification (such as `SO_PEERPIDFD` plus verified binary identity) is qualified.
- **Windows:** Qualify separately.

**Protected data:** External access relying on Dwight's OS consent, including cached data, requires `verified` peers, OS permission, caller grants and [headless consent](configuration.md#headless-consent). Return `unsupported_platform` when verification is unavailable and `permission_denied` for missing grants. Neither a prompt nor an MCP tool grant can confer OS access. In-app actions use the app's own authorization and OS checks.

**Development builds:** Keep the endpoint, [settings and data](configuration.md#settings-and-local-data) separate from release builds. Start development builds explicitly. Reject release/development mismatches. Use test adapters for consent and confirmation until stable development identities can be verified. No setting lowers release requirements.

## Desktop-only commands

These plugins initially require the desktop palette:

- [File Manager](plugin-file-manager.md)
- [GIF Picker](plugin-gif-picker.md)
- [Clipboard History](plugin-clipboard-history.md)
- [Window Management](plugin-window-management.md)
- [Snippets](plugin-snippets.md)
- [Quicklinks](plugin-quicklinks.md)
- [AI Chat](plugin-ai-chat.md)

Exclude their commands and private data from CLI and MCP discovery, search, invocation and `ui.open`. Snippets and Quicklinks can publish [opted-in catalog entries](search.md#how-the-core-index-works), but only for matching in the desktop palette.

## Errors on the wire

Return failures as JSON-RPC errors:

| Field | Content |
|---|---|
| `code` | Numeric JSON-RPC code |
| `message` | Display-safe text |
| `data.kind` | One canonical kind, such as `service_unavailable` |
| `data.retryable` | Whether the caller may safely try again |

The core owns the [list of kinds and their meaning](core.md#action-validation-and-errors). `busy` and `not_ready` are retryable because nothing ran. Never replay a mutation that ended in `outcome_unknown`.

## Glossary

**Caller scope**:
The commands, actions, resources and fields available to a requester. An MCP agent may see app names and IDs without access to running status or launch.

**Desktop-only command**:
A command reserved for the local palette. Its private data and actions are also outside CLI and MCP discovery and execution.

**Caller context**:
The client role, `cli` or `mcp`, fixed by `initialize` for one connection. It selects which caller policy applies and proves nothing about [who is connected](#local-peer-identity).

Also used here:

- [Resident app](architecture.md#glossary): the process that serves the socket.
- [Commit, submission, confirmation, OS consent, capability and unknown outcome](core.md#glossary).
- [Headless consent](configuration.md#glossary): extra approval for external access to OS-protected data.
- [Local search catalog and ranking history](search.md#glossary).

## Performance

This target is a proposal and has not been measured. Follow the shared [benchmark protocol](performance.md#benchmark-protocol).

| Workload | Measurement | Proposed P95 |
|---|---|---|
| External control RPC: benchmark-only echo with 1 KiB of JSON each way | Round trip on an established control connection, including framing, encoding and decoding | < 2 ms |

Report connection setup, peer checks, method work and process startup separately. The CLI doc covers [whole-process timing](cli.md#performance).

Control traffic must not slow the palette. With the listener saturated, opening and typing still meet the [desktop targets](ui.md#performance).

## Testing

**Connection**

| Action | Expected result |
|---|---|
| Connect a mismatched client, search during catalog startup and saturate the listener across connections | Reject incompatible versions. Distinguish loading from a completed miss. Bound global work and keep desktop input responsive. |
| Send a different `protocol_version` in `initialize` | Return `incompatible_version` with the resident's integer, then close the connection. |
| Declare a frame longer than 8 MiB | Reject it from the length prefix, before allocation. |
| Send partial frames on several connections until their total reaches the buffer cap | Partial frames count toward the cap. Total buffered memory stays bounded. |
| Exceed the request cap, then the connection cap | Extra requests return retryable `busy`. Extra connections are refused. |
| Stop reading a large paged result | The stalled connection is closed. Other callers continue. |
| Initialize as `cli`, then claim `mcp` on the same connection | Reject the role change. |
| Cancel an outstanding read with `$/cancelRequest` | Only that request on that connection is cancelled. |
| Call any method with no resident running | The client reports `service_unavailable` and does not start Dwight. |

**Endpoint**

| Action | Expected result |
|---|---|
| Resolve the macOS socket from a GUI launch and from an SSH session without `$TMPDIR` | Both use the same `confstr` directory. |
| Make the `confstr` path exceed 104 bytes | Release and development builds use their own `/tmp` fallback with the same ownership, mode and symlink checks. |
| Replace the runtime directory with a symlink | Reject it. Create no socket behind the link. |
| Use a runtime directory owned by another user or with a mode other than `0700` | Reject the path. |
| Connect a development client to a release app, then reverse the roles | Reject both connections. |

**Identity and access**

| Action | Expected result |
|---|---|
| Fail a qualified peer check on either end; separately revoke headless consent mid-lookup | Reject failed checks without downgrade. Protected results and counts require verified peers, caller and OS grants and current consent, including cache hits. |
| Connect as a different OS user | Close the connection before accepting work. |
| Request protected data when only `uid_only` is available | Return `unsupported_platform`, including for cached data. |
| Request a palette session, activation of a selection or arbitrary command over the control socket | Reject methods outside the fixed controls. No external caller can impersonate the UI. |
| Request a desktop-only command through `ui.open` or attach an action to an activation request | Reject the request before showing the view or dispatching work. Apply the same checks to CLI startup arguments. |
| Search for a Snippets or Quicklinks entry opted in to the desktop catalog | No external result or count reveals it. |

**Methods and recovery**

| Action | Expected result |
|---|---|
| Search while the first app scan runs, after it fails and after a later refresh fails | `catalog` reports `indexing`, `failed`, then `ready` with the earlier snapshot. |
| Launch an unknown app in the same three states | `not_ready` (retryable), `plugin_unavailable`, then `app_not_found`. |
| Call `launch` with both `name` and `app_id`, or neither | Reject the arguments. Nothing launches. |
| Call `ui.open` while the user has typed in the palette or a confirmation is visible | Return `busy`. The view stays unchanged. |
| Request a targeted open with Dwight stopped and hold back the socket | Dwight launches without arguments. The caller gets `service_unavailable` after the bounded wait. |
| Lose the UI during confirmation or the connection after a mutation | Fail closed before approval; report an unknown outcome after uncertain execution. Never replay a mutation. |

Complete the CLI and MCP [qualification checks](roadmap.md#qualification-by-capability) before enabling the socket.
