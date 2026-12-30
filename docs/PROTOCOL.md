# Client protocol v1

[Dwight docs](README.md) · Planned

A client connects to `dwightd`, negotiates a version and sends requests. Interactive clients also open sessions to receive results as they arrive. See [startup and recovery](ARCHITECTURE.md#startup-and-recovery) for process lifetime and [OS ownership](ARCHITECTURE.md#os-ownership) for desktop requests.

## Connection and initialization

- **IPC Transport:**
  - macOS: Prefer the OS-provided per-user temporary directory. Linux: prefer `$XDG_RUNTIME_DIR`. Create `dwight/dwightd.sock` beneath it. For the `/tmp/dwight-$UID/dwightd.sock` fallback, create or open the private directory without following symlinks. Verify user ownership and `0700` directory mode, reject symlinks at the socket path and use `0600` for the socket. Fail closed on unsafe paths.
  - Windows: Use `\\.\pipe\dwight-<user-SID>-daemon` with a local-only, user-only ACL.
- **Access:** Restrict IPC to the signed-in user. Fix the client context for the connection during initialization. Individual calls cannot override it. See the [limits of same-user identity](MCP.md#transport-and-trust).
- **Framing:** Client protocol v1 uses JSON-RPC 2.0, one UTF-8 message per frame, prefixed by a four-byte big-endian byte count. Reject frames above 8 MiB before allocating the body. Page large result sets and chunk large previews. The [native plugin protocol](PLUGINS.md#native-transport-and-example) is versioned independently.
- **Handshake:** `initialize` is the first request. The client offers supported versions and features; the daemon returns the highest common version and agreed features. Only send negotiated event types. On incompatible versions, return `unsupported_version` with supported versions and close. Show an update/restart instruction; never replace a running daemon automatically to satisfy a mismatched client.
- **Requests:** `search`, `command.invoke`, `action.execute`, `preview.fetch`, `plugins.list`. `ui.open` and `ui.focus` are explicit, policy-checked requests. Return `ui_unavailable` when no eligible GUI bridge exists, or `ambiguous_ui_session` when multiple bridges match without disambiguating session affinity.
- **Ranking diagnostics:** A local CLI with negotiated `search.explain` support may send `search` with `explain: true`. Return [ranking details](SEARCH.md#explaining-a-ranking) only for permitted local catalog matches. Reject unsupported requests with `unsupported_feature` and unauthorized requests with `permission_denied`. Ordinary search responses omit diagnostics.

## Session state and streaming

| Owner | State and responsibilities |
|---|---|
| `dwightd` | Session and navigation stack, committed query per view, resolved layout, ranked items and stable IDs, preview content, plugin work, policy and execution |
| `dwight-ui` | Draft input, IME composition, caret, focus, highlighted item, scroll position, rendering and animation. Moving the highlight never waits for RPC. |

The **revision** identifies which query a response belongs to. The **sequence** orders updates within that revision. In this example, typing the final `m` makes the results for `ter` obsolete. A missing update for `term` requires a fresh snapshot.

![The palette discards a late patch for revision 7. When sequence 2 arrives before sequence 1 for revision 8, it pauses actions and requests a replacement snapshot.](images/search-stream.svg)

1. **Open and navigate.** `session.open` returns a `session_id` and a full active-view snapshot. `session.push`, `session.pop` and `session.set_layout` return a fresh snapshot with a new `view_id` and the next session-wide `event_seq` for each activation, including a return to a previous view, sharing the same `event_seq` ordering as `session.effects` so transitions cannot reorder. Preserve the prior query on the stack. `session.close` or disconnect releases the session and cancels outstanding reads.

2. **Query.** If the user types before `session.open` returns, keep the draft locally. When the matching session opens, preserve the draft and send its latest committed text once. Ignore a late open after dismissal and close the abandoned session. For each subsequent committed edit, increment `revision` within the active view and send `session.query` with the full text. The daemon rejects older revisions. The initial response is a snapshot at `sequence: 0`, possibly empty and loading. Only apply responses for the latest `(session_id, view_id, revision)`.

3. **Update.** The daemon merges complete plugin snapshots into the active view. Each `view.patch` carries the same three identifiers, the next consecutive `sequence` and ordered operations: upsert or remove by stable item key, `append_text` keyed by item ID (for O(N) incremental streaming updates such as AI Chat turns), replace display order, or update loading, widget and error state. Keys include plugin, command and item ID. Apply each patch atomically. Ignore duplicates; on a gap, suspend actions and request `session.snapshot` (the client recovery request, distinct from the daemon's coalesced `view.snapshot` push event). The replacement snapshot includes `last_applied_sequence`; during gap recovery, ignore in-flight patches with `sequence <= snapshot.last_applied_sequence` and resume with the next sequence.

4. **Preview.** After a 25 ms dwell on a lazy preview, send `preview.fetch` with the active identifiers and item key. Each `preview.chunk` also carries the originating request ID, a zero-based chunk index and a final flag. Accept only the current selection's request in order. Discard incomplete content on a gap and refetch if still selected. Inline previews render immediately.

5. **Cancel and recover.** Send `$/cancelRequest` with the original JSON-RPC ID for unfinished requests. A newer revision supersedes all work for the previous one, including updates after its initial response. Cancellation is best effort; both ends discard stale output. Keep at most one pending replacement query per view while a sequential plugin is busy. Cap queued outbound data at 16 MiB per connection; coalesce pending patches into a `view.snapshot`, cancel obsolete previews and disconnect peers that cannot drain replies. On reconnect, initialize again, open a fresh session and resubmit only the current safe read. Never replay actions automatically.

## Desktop bridge (reverse RPC)

The `dwight-ui` connection is bidirectional JSON-RPC 2.0 over the same framed socket: the UI sends client requests and `dwightd` sends reverse RPC bridge calls back to that UI.

- **Disjoint request IDs:** Partition JSON-RPC request IDs by sender prefix (e.g., `c:<n>` for client-originated requests and `d:<n>` for daemon-originated bridge calls). `$/cancelRequest` is sender-scoped to the matching ID namespace so neither side can accidentally cancel the other's calls.
- **Bridge registration and peer verification:** During `initialize`, `dwight-ui` advertises its desktop-bridge role, active window backend, supported bridge operations and graphical-session identity (e.g., `XDG_SESSION_ID`, `WAYLAND_DISPLAY` or `DISPLAY` on Linux; Aqua session on macOS). Before accepting a desktop-bridge registration, `dwightd` verifies peer credentials where available (`LOCAL_PEERCRED` and code signature on macOS; `SO_PEERCRED` on Linux) so a stray same-user process cannot impersonate `dwight-ui` as a confirmation surface when the UI is not running.
- **Daemon→UI bridge calls:** `ui.copy_text`, `ui.paste`, `ui.read_calendar`, `ui.read_contacts`, `ui.clipboard_query`, `ui.clipboard_update`, `ui.window_target`, `ui.window_place`, `ui.confirm`, `ui.open` and `ui.focus`.
- **Graphical-session affinity:** Interactive UI requests bind implicitly to the originating bridge. Headless CLI and MCP requests supply graphical-session context when available so `dwightd` routes desktop calls to the matching bridge. Return `ui_unavailable` when no eligible bridge exists and `ambiguous_ui_session` when multiple bridges match with no disambiguating affinity. Never silently route desktop work to an arbitrary session.

## Action validation and errors

`action.execute` includes the session, view, revision, action ID and a target union: either an item target `(item_key, item_generation)` or a view-level target `(view_generation)` for view-wide and empty-view actions (such as `Send`, `Stop`, `New Chat`, `Create`, `Clear All` and `Pause Capture`). Increment `item_generation` when an item's action targets or values change, and `view_generation` when view-level action targets or state change, never for a position change alone. Resolve the exact displayed target again and reject stale, changed or undeclared actions before dispatch.

**Confirmation wire protocol:** Protected or destructive mutations require a single-use `confirmation_id` minted by `dwightd` and bound to the caller, operation, resolved target and arguments.
- **Interactive desktop / CLI:** When confirmation is required, `action.execute` or `command.invoke` returns a `confirmation_required` challenge containing the `confirmation_id` and host-resolved summary (or the interactive CLI prompts locally in its terminal). Re-submitting with that `confirmation_id` revalidates the bound target, grants and generation before executing once.
- **MCP:** `dwightd` blocks on a reverse RPC `ui.confirm` call to an eligible, peer-verified `dwight-ui` bridge, revalidates the bound target and grants upon approval, and returns `confirmation_required` without executing if no confirmation surface is reachable or the user cancels.

Use JSON-RPC errors with a numeric `code`, display-safe `message` and `data` containing `kind` and `retryable`. Canonical `kind` values:

`unsupported_version`, `unsupported_feature`, `unsupported_layout`, `unsupported_platform`, `permission_denied`, `ui_unavailable`, `ambiguous_ui_session`, `service_unavailable`, `confirmation_required`, `not_invokable`, `cancelled`, `stale_view`, `timeout`, `plugin_unavailable`, `outcome_unknown`, `rates_unavailable`.

If the connection drops during a mutation, report `outcome_unknown` and let the user verify it.

## Action effects and navigation

- Serialize navigation commits per session. Client-initiated `session.push`, `session.pop` and `session.set_layout` share the same consecutive session-wide `event_seq` as `session.effects` so transitions cannot reorder. A successful interactive action returns data and an `effect_id` when effects were accepted. Deliver the effects once via `session.effects` with that ID, the next `event_seq`, source view and revision, ordered effects and, for navigation or refresh, the resulting full snapshot. Send this event before patches for the new view. The client never independently applies the raw plugin outcome.

- Validate the whole effect list before committing. Allow at most one `PushView`, `PopView`, `SetLayout`, `Refresh` or `CloseOverlay`, placed last. A toast may precede it. A refresh issues a new activation. Reject invalid destinations and never apply navigation or close to a superseded source view. Report any already-completed OS operation separately.

- Ignore duplicate events. On a gap, fetch `session.snapshot`, including the current `event_seq`, and restore authoritative state without replaying transient effects. When the client initiates a transition, buffer edits made after dispatch. On success, apply those edits to the destination's initial text and send one full `session.query` with the new `view_id`; on failure, apply them to the original view. For `CloseOverlay`, discard the buffer. Cancel pending activation on any transition.
