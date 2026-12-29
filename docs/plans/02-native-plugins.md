# Phase 2: Run trusted native Rust plugins

**Prerequisite:** Phase 1 establishes the in-process command, permission and host-call behavior. The [Hello plugin](../../examples/hello/src/lib.rs) exercises v1 today. Use it as the reference case when implementing the [v2 transport](../../spec.md#63-native-transport-and-example).

## Admission and lifecycle

1. Discover manifests in the local data directory. Validate command IDs, required features, schemas, requested capabilities, supported layouts and executable location before launch. Reject duplicate or reserved IDs.
2. Explain that native executables run with the user's OS privileges. Bind approval to the plugin ID and both manifest and executable contents. Keep approval outside synced settings. Live search access and MCP exposure require separate grants.
3. Start the child on demand. Negotiate protocol versions, features and concurrency through `plugin.initialize`. Provide validated settings, a plugin-specific data directory and maximum grants. A v1-only plugin receives an upgrade diagnostic.
4. Supervise timeouts, idle shutdown and bounded crash restarts. On a changed manifest, stop the old process and invalidate approvals and outstanding work. Development mode may accept local executable rebuilds only while explicitly active.

## Request handling

Keep the four-byte big-endian prefix and 8 MiB frame limit. Reserve stdout for RPC and stderr for diagnostics. A dedicated reader routes messages by ID while a writer serializes outgoing frames. Never hold the write lock while awaiting a handler.

A plugin awaiting `host.call` must still receive its reply. Associate each child request with the parent handler and recheck its grants. Queries and previews have read-only access. Cancel obsolete reads before starting queued previews. Distinguish cancellation, deadline expiry, malformed messages and process exit. Never retry a mutation whose outcome is unknown.

## Deliverables and tests

- [ ] Port Hello to v2 and render its greetings in `list`. Compare invocation data, action effects and typed errors across direct and stdio execution.
- [ ] Run a slow preview alongside an action awaiting a host reply. Cancel the preview; the action completes once. Repeat with a serial plugin.
- [ ] Reject an unapproved binary, a changed manifest and incompatible protocol versions before dispatching user input.
- [ ] Exercise oversized and partial frames, an unknown optional accessory, a crash loop and idle wake-up. Other providers remain usable.
- [ ] Scaffold a separate project with `dwight plugins new`, rebuild with `dev`, and inspect grants and compatibility with `inspect`. Verify no daemon rebuild is necessary.

Keep the SDK experimental through Phase 3. Preserve a v1 fixture for compatibility diagnostics.
