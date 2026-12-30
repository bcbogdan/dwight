# Quicklinks

[Plugin specs](README.md) · Planned · `@builtin/quicklinks` · [Product summary](../DESKTOP.md#quicklinks)

**Find a Dwight issue about `a&b`.** Select `issues`, enter `a&b` in the query field and check the destination:
`https://github.com/bcbogdan/dwight/issues?q=a%26b`.
Press `Enter` to open it in your default browser, or choose **Copy URL** to share the search.

## What belongs where

A saved link is a reusable HTTPS template. Each use produces a temporary destination.
Only the definition and its search preference survive dismissal.

| Owner | Responsibility |
|---|---|
| Rust built-in | Keep definitions in the plugin's [local data directory](../CONFIGURATION.md#settings-and-local-data). Match titles and keywords, validate templates and resolve submitted values. |
| `dwightd` | Own the desktop session, visible catalog, current item generations, action validation and access to host operations. |
| `dwight-ui` | Render the list, fields and destination. Keep drafts, IME composition, focus and selection local. Perform approved clipboard writes on this desktop. |

This [Phase 5](../ROADMAP.md#phase-5-utilities-and-platform-expansion) built-in implements the proposed [SDK v2 `Plugin` handlers](../PLUGINS.md#commands-views-and-host-operations) inside `dwightd`.
The daemon calls Rust directly. The experimental SDK v1 and its native stdio example do not implement this flow.
The palette uses planned [client RPC v1](../PROTOCOL.md#connection-and-initialization) and negotiates text fields during `initialize`.
Without field support, omit editing and parameterized links; a fixed link can still work if the full destination can be shown.

## Save a destination

1. **Open Quicklinks.** Enter the dedicated view from Root Search. `dwightd` [resolves the layout](../PALETTE.md#layout-resolution) and calls read-only `query` with `scope = "command"`. The UI receives a snapshot with stable rows for saved links and a view-level **Create** action (`view_generation` target in `action.execute`) that works even when the list is empty.
2. **Enter a title, optional keyword and template.** For example, save **Dwight issues**, `issues` and `https://github.com/bcbogdan/dwight/issues?q={query}`. Choose whether the title and keyword may appear in desktop Root Search.
3. **Save.** The UI submits committed fields through `action.execute`. After [validating the action](../PROTOCOL.md#action-validation-and-errors), the daemon passes the input to `execute`. Show errors beside the offending field. On validation or storage failure, preserve the last saved definition and let the user correct the draft.
4. **Find it again.** After a successful save, refresh the dedicated list and eligible desktop matches. Removing the opt-in removes those matches. Cancelling the editor discards the draft without changing the catalog.

### Template rules

| Position | Rule | Example |
|---|---|---|
| Scheme and authority | Require a fixed HTTPS origin. Reject credentials, other schemes, shell commands and placeholders in the host or port. | Reject `https://{site}/issues` |
| Path segment | Encode the supplied text within its segment. A slash cannot create another segment, and `.` or `..` as a full substituted segment must be explicitly rejected or percent-encoded so URL re-parsing cannot normalize path traversal. | `/teams/{team}` with `a/b` → `/teams/a%2Fb`; reject or encode `..` |
| Query value | Encode the value independently of the query delimiters. | `?q={query}&state=open` with `a&b` → `?q=a%26b&state=open` |
| Other positions | Reject placeholders in query names and fragments, and reject malformed fields on save. | Reject `?{key}=open` |

After substitution, parse the complete URL again. Require the saved scheme, host and port and reject embedded credentials.
Use the same validated serialization for review, Open and Copy URL. Never pass a template through a shell.

## Find, fill and review

![A parameterized link encodes each value locally and checks the HTTPS origin. A changed origin blocks the link. A valid destination can be opened, copied or discarded.](../images/plugin-links.svg)

1. **Search for `issues`.** In the dedicated view, `session.query` filters saved links. In [Root Search](../SEARCH.md#root-search), match only opted-in titles and keywords. The keyword selects the link; it does not turn the rest of a search into a parameter. [Pending Enter](../PALETTE.md#fast-typing-and-activation) cannot run Quicklinks.
2. **Select the row.** Resolve the definition by stable key. A fixed URL goes straight to review without a field prompt. For a template, show the saved host and labeled fields. Keep Open disabled while any required field is empty.
3. **Fill the fields.** The [focused control](../PALETTE.md#keyboard-shortcuts) owns typing, including plain Vim keys. The IME handles composition first. Send submitted values through `execute`, outside `session.query`. Never send the values to search providers or ranking history.
4. **Check the destination.** Show the host and [full, untruncated URL](../../design/dwight-ui-design.md#62-later-phases) before enabling Open or Copy URL. Changing an input invalidates the old result immediately. Discard a late resolution for an earlier submission.
5. **Cancel.** `Escape` closes the innermost prompt and restores prior focus. Drop the temporary values and destination on cancellation or dismissal. Saving, typing, reviewing and cancelling make no request to the destination, including for an icon or page title.

**Shared form and live-preview integration:** Use `list` for the dedicated view and persist definitions through host-scoped KV/blob storage (`StoreGet`/`StorePut`/`StoreDelete`) backed by `data/<plugin-id>/` with atomic writes (no general `fs:write` needed). Publish opted-in metadata through `query` with `scope = "catalog"` so `dwightd` can match it locally without sharing root queries.
Use the shared declarative [form/live-preview view capability](../PLUGINS.md#view-model) (the same generic template/encoding preview contract used by Snippets, with no plugin-specific code in `dwight-ui`) so the user sees the live resolved URL immediately without a two-step submit-then-open loop; `dwightd` re-validates and re-resolves the URL in `execute` before Open or Copy URL.
The v2 field submission format and command/action IDs remain open. No new search prefix or filesystem grant is assumed.

## Open or copy

`action.execute` identifies the session, view, revision, item key, generation and declared action.
`dwightd` checks that the selected destination is still current. A changed definition or resolved value requires a new generation and fresh review.
The built-in uses [`ctx.host.call`](../PLUGINS.md#typed-host-operations) for the chosen operation. The host checks current grants, target and any required confirmation at dispatch.

| Choice | Operation and result |
|---|---|
| **Open** (`Enter` on review) | `Open { target }` requires `os:open` and any grants for the resolved target. Hand the URL to the default browser. Report handoff acceptance separately from focus or page load. Never repeat an accepted open to gain focus. |
| **Copy URL** (Action Panel) | `CopyText { text }` requires `clipboard:write`. Await acknowledgement from the originating `dwight-ui` over the [desktop bridge](../ARCHITECTURE.md#os-ownership). No browser handoff occurs. |

`dwightd` routes browser handoff through the OS adapter, delegating any window-dependent step to the originating UI.
Use [per-session availability](../ARCHITECTURE.md#operation-availability), including separate Wayland and X11 checks on Linux.
If Open is unsupported, offer authorized Copy URL explicitly. A denial, missing bridge or rejected handoff leaves the destination available for review when connected.
Show the error without retrying. Apply accepted [session effects](../PROTOCOL.md#action-effects-and-navigation) once; on dismissal after Open, leave focus with the new target.
If disconnected mid-operation, report `outcome_unknown` when execution is uncertain. Reconnect with a fresh session and never replay the action.

Never log resolved URLs. Exclude the command, saved metadata, prompts, previews and actions from [CLI](../CLI.md) and [MCP](../MCP.md#default-access) discovery, search and invocation, even for opted-in links.

## Performance

Proposed targets for warm runs using the [shared budgets](../PERFORMANCE.md#latency-and-resource-targets) and [benchmark protocol](../PERFORMANCE.md#benchmark-protocol). Use 100 or more samples per case, fixed grants and an in-memory catalog.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Search `issues` among 500 catalog entries including the opted-in link | `dwightd` receives decoded query → local ranked results ready for serialization | < 5 ms |
| Same Root Search on a warm desktop | Final character committed → first presented frame with the current match | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| Resolve the example with `a&b` | Daemon receives decoded field submission → validated destination ready for serialization | < 2 ms |
| Review the same result | Submit fields in the UI → first presented frame with the full encoded URL | < 35 ms at 60 Hz; < 25 ms at 120 Hz |

Time browser handoff and clipboard acknowledgement separately from review. Delay the browser adapter by 500 ms and keep navigating: input must remain responsive and only one Open may reach the adapter.

## Acceptance cases

Use the [shared acceptance tests](../PERFORMANCE.md#acceptance-tests) with a recording browser and clipboard adapter.

- Submit `a&b`. Review and Copy URL yield exactly the opening example. Only explicit Open produces a browser call.
- Save a fixed HTTPS link, then try a credential-bearing URL and a script URL. The fixed link needs no prompt; neither invalid definition becomes searchable.
- Edit a value after review or replace the definition before dispatch. The obsolete action cannot open or copy either destination.
- Revoke `os:open` before dispatch. No browser call occurs. With `clipboard:write`, an explicit Copy URL still succeeds.
- Cancel a filled prompt and reopen it. Fields are empty, the clipboard is unchanged and neither logs nor ranking history contain the submitted value. CLI and MCP searches for `issues` return no Quicklinks entry.
