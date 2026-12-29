# Phase 1: Launch an app or copy a calculation

**Prerequisite:** Phase 0 establishes a viable macOS overlay and focus handoff. Deliver the first daily-use workflow with [session RPC](../../spec.md#22-daemon--transport-specification-dwightd), [root search](../../spec.md#51-root-search--app-launcher) and the [proposed SDK](../../spec.md#62-commands-views-and-host-operations).

## Implementation order

1. **Start and reconnect.** Give the daemon a per-user lock and private socket. Negotiate the client protocol before opening a session. The desktop client owns shortcut registration, the saved focus target and the clipboard. Starting the CLI alone must work without the GUI.
2. **Build the local index.** Load command metadata and the app catalog once. Refresh on catalog changes. Rank with `nucleo` and optional local SQLite history. Reuse the same canonical command IDs in CLI calls, actions and policy checks.
3. **Implement the two built-ins.** Model invocation, permission-checked host calls, sections, hero items and actions in-process first. App launch resolves a unique app ID. The calculator evaluates locally and contributes one exact answer, independent of title matching. Keep network rates outside this first workflow.
4. **Render compact results.** Keep text, selection, scrolling and composition local. Stream ranked results keyed by session, view and revision. Pin explicit selections by item key. Resynchronize a sequence gap before accepting actions. Present primary and secondary actions and a keyboard-accessible Action Panel.
5. **Execute and recover.** Revalidate the selected item generation. Await the host result before dismissing. Never replay a mutation on reconnect. Keep failed copies visible and distinguish denied access, unavailable UI and uncertain execution.

## Acceptance cases

| Input or event | Expected behavior |
|---|---|
| Type `term` and immediately press Enter | Dispatch the eligible local launch once if ready within 100 ms. A later provider cannot change the target. |
| Edit again, lose focus or exceed 100 ms | Cancel pending activation. Destructive and secondary actions always require deliberate input. |
| `32% of 540` in the palette | Show `172.8`; Enter requests a copy and restores the previous window on success. |
| `dwight calc "32% of 540" --json` | Emit `{"value":172.8}` with no clipboard or window operation. |
| Earlier results arrive last | Ignore stale revisions. Recover dropped patches from a snapshot. |
| Daemon disconnects after launch | Report an uncertain outcome. Reconnect and restore only a safe read. |

Compare warm CLI, overlay and search timings against [§8](../../spec.md#8-performance-budgets--non-functional-targets). Record both frame submission and actual presentation. Keep native third-party hosting and SDK stabilization for later phases.
