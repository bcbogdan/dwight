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
- **Requests:** `search`, `command.invoke`, `action.execute`, `preview.fetch`, `plugins.list`. `ui.open` and `ui.focus` are explicit, policy-checked requests. Return `ui_unavailable` when an eligible GUI cannot be reached.
- **Ranking diagnostics:** A local CLI with negotiated `search.explain` support may send `search` with `explain: true`. Return [ranking details](SEARCH.md#explaining-a-ranking) only for permitted local catalog matches. Reject unsupported requests with `unsupported_feature` and unauthorized requests with `permission_denied`. Ordinary search responses omit diagnostics.

## Session state and streaming

| Owner | State and responsibilities |
|---|---|
| `dwightd` | Session and navigation stack, committed query per view, resolved layout, ranked items and stable IDs, preview content, plugin work, policy and execution |
| `dwight-ui` | Draft input, IME composition, caret, focus, highlighted item, scroll position, rendering and animation. Moving the highlight never waits for RPC. |

The **revision** identifies which query a response belongs to. The **sequence** orders updates within that revision. In this example, typing the final `m` makes the results for `ter` obsolete. A missing update for `term` requires a fresh snapshot.

![The palette discards a late patch for revision 7. When sequence 2 arrives before sequence 1 for revision 8, it pauses actions and requests a replacement snapshot.](images/search-stream.svg)

1. **Open and navigate.** `session.open` returns a `session_id` and a full active-view snapshot. `session.push`, `session.pop` and `session.set_layout` return a fresh snapshot with a new `view_id` for each activation, including a return to a previous view. Preserve the prior query on the stack. `session.close` or disconnect releases the session and cancels outstanding reads.

2. **Query.** If the user types before `session.open` returns, keep the draft locally. When the matching session opens, preserve the draft and send its latest committed text once. Ignore a late open after dismissal and close the abandoned session. For each subsequent committed edit, increment `revision` within the active view and send `session.query` with the full text. The daemon rejects older revisions. The initial response is a snapshot at `sequence: 0`, possibly empty and loading. Only apply responses for the latest `(session_id, view_id, revision)`.

3. **Update.** The daemon merges complete plugin snapshots into the active view. Each `view.patch` carries the same three identifiers, the next consecutive `sequence` and ordered operations: upsert or remove by stable item key, replace display order, or update loading, widget and error state. Keys include plugin, command and item ID. Apply each patch atomically. Ignore duplicates; on a gap, suspend actions and request `session.snapshot`. The replacement snapshot includes the last applied sequence; resume with the next sequence.

4. **Preview.** After a 25 ms dwell on a lazy preview, send `preview.fetch` with the active identifiers and item key. Each `preview.chunk` also carries the originating request ID, a zero-based chunk index and a final flag. Accept only the current selection's request in order. Discard incomplete content on a gap and refetch if still selected. Inline previews render immediately.

5. **Cancel and recover.** Send `$/cancelRequest` with the original JSON-RPC ID for unfinished requests. A newer revision supersedes all work for the previous one, including updates after its initial response. Cancellation is best effort; both ends discard stale output. Keep at most one pending replacement query per view while a sequential plugin is busy. Cap queued outbound data at 16 MiB per connection; coalesce pending patches into a `view.snapshot`, cancel obsolete previews and disconnect peers that cannot drain replies. On reconnect, initialize again, open a fresh session and resubmit only the current safe read. Never replay actions automatically.

## Action validation and errors

`action.execute` includes the session, view, revision, stable item key, item generation and action ID. Increment the generation when the item's action targets or values change, never for a position change alone. Resolve the exact displayed item again and reject stale, changed or undeclared actions before dispatch.

Use JSON-RPC errors with a numeric `code`, display-safe `message` and `data` containing `kind` and `retryable` (e.g. `cancelled`, `stale_view`, `permission_denied`, `confirmation_required`, `timeout`, `plugin_unavailable`). If the connection drops during a mutation, report `outcome_unknown` and let the user verify it.

## Action effects and navigation

- Serialize navigation commits per session. A successful interactive action returns data and an `effect_id` when effects were accepted. Deliver the effects once via `session.effects` with that ID, a consecutive session-wide `event_seq`, source view and revision, ordered effects and, for navigation or refresh, the resulting full snapshot. Send this event before patches for the new view. The client never independently applies the raw plugin outcome.

- Validate the whole effect list before committing. Allow at most one `PushView`, `PopView`, `SetLayout`, `Refresh` or `CloseOverlay`, placed last. A toast may precede it. A refresh issues a new activation. Reject invalid destinations and never apply navigation or close to a superseded source view. Report any already-completed OS operation separately.

- Ignore duplicate events. On a gap, fetch `session.snapshot`, including the current `event_seq`, and restore authoritative state without replaying transient effects. When the client initiates a transition, buffer edits made after dispatch. On success, apply those edits to the destination's initial text and send one full `session.query` with the new `view_id`; on failure, apply them to the original view. For `CloseOverlay`, discard the buffer. Cancel pending activation on any transition.
