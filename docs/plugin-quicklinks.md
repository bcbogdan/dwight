# Quicklinks

[Dwight docs](README.md) · [Plugin SDK](plugins.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Planned · `@builtin/quicklinks`

Quicklinks saves HTTPS addresses, with optional fields to fill in, and shows the exact destination before you open or copy it. This doc covers saving a link, the template rules and the review step. For plain-text templates, see [Snippets](plugin-snippets.md).

**Find a Dwight issue about `a&b`.** Select `issues`, enter `a&b` in the query field and check the destination:
`https://github.com/bcbogdan/dwight/issues?q=a%26b`.
Press `Enter` to open it in your default browser, or choose **Copy URL** to share the search.

| At a glance | |
|---|---|
| Layout | Normally `list`, then labeled fields with the full resolved URL |
| View action | Create |
| Actions on a reviewed URL | Open (`Enter`), Copy URL |
| Capabilities | `os:open` and a permitted destination for Open; `clipboard:write` for Copy URL |
| Storage | Definitions in `data/@builtin/quicklinks/`. Prompt values and resolved URLs are never saved or logged. |
| Root Search | Opt-in, per link: title and keyword only |
| Access | A [desktop-only command](protocol.md#desktop-only-commands) |

## What belongs where

A saved link is a reusable HTTPS template. Each use produces a temporary destination. Only the definition and its search preference survive dismissal.

| Owner | Responsibility |
|---|---|
| Rust built-in | Keep definitions in the plugin's [local data directory](configuration.md#settings-and-local-data). Match titles and keywords, validate templates and resolve submitted values. |
| `dwight-core` | Own the desktop session, visible catalog, private action bindings and access to host operations. |
| `dwight-ui` | Render the list, fields and destination. Keep drafts, IME composition, focus and selection local. Perform approved clipboard writes on this desktop. |

This built-in implements the proposed [`Plugin` handlers](plugins.md#commands-views-and-host-operations). `dwight-ui` links the plugin and registers it with `dwight-core`.

Check support for text fields and live previews when opening the view. Without field support, omit editing and parameterized links; a fixed link can still work if the full destination can be shown.

## Save a destination

1. **Open Quicklinks.** Enter the dedicated view from Root Search. The UI [chooses the layout](ui.md#layout-resolution), normally `list`. Read-only `query` returns ordered `Rows` with stable keys for saved links. Offer **Create** as a view-level action even when the list is empty.
2. **Enter a title, optional keyword and template.** For example, save **Dwight issues**, `issues` and `https://github.com/bcbogdan/dwight/issues?q={query}`. Choose whether the title and keyword may appear in desktop Root Search.
3. **Save.** The UI submits committed fields through `Session::activate`. After [validating the action](core.md#action-validation-and-errors), the core passes the input to the plugin's `run` for template validation and atomic storage in `data/@builtin/quicklinks/`. Show errors beside the offending field. On validation or storage failure, preserve the last saved definition and let the user correct the draft.
4. **Find it again.** Refresh the dedicated list after a successful save. At startup and after saves, replace the plugin's contribution via [`PublishCatalog`](search.md#how-the-core-index-works). The host accepts only opted-in IDs, titles and keywords for desktop matching. Opting out or disabling the plugin immediately withdraws the match and its bindings. Cancelling the editor discards the draft without changing the catalog.

### Template rules

| Position | Rule | Example |
|---|---|---|
| Scheme and authority | Require a fixed HTTPS origin. Reject credentials, other schemes (including script URLs), shell commands and placeholders in the host or port. | Reject `https://{site}/issues` |
| Path segment | Encode the supplied text within its segment. A slash cannot create another segment, and `.` or `..` as a full substituted segment must be explicitly rejected or percent-encoded so URL re-parsing cannot normalize path traversal. | `/teams/{team}` with `a/b` → `/teams/a%2Fb`; reject or encode `..` |
| Query value | Encode the value independently of the query delimiters. | `?q={query}&state=open` with `a&b` → `?q=a%26b&state=open` |
| Other positions | Reject placeholders in query names and fragments, and reject malformed fields on save. | Reject `?{key}=open` |

After substitution, parse the complete URL again. Require the saved scheme, host and port and reject embedded credentials.

Use the same validated serialization for review, Open and Copy URL. Never pass a template through a shell.

## Find, fill and review

![A parameterized link encodes each value locally and checks the HTTPS origin. A changed origin blocks the link. A valid destination can be opened, copied or discarded.](images/plugin-links.svg)

1. **Search for `issues`.** In the dedicated view, `Session::query` filters saved links. In [Root Search](search.md#root-search), match only opted-in titles and keywords. The keyword selects the link; it does not turn the rest of a search into a parameter. Require a [fresh press](ui.md#fast-typing-and-activation) once the match appears.
2. **Select the row.** Resolve the definition by stable key. A fixed URL goes straight to review without a field prompt. For a template, show the saved host and labeled fields. Keep Open disabled while any required field is empty.
3. **Fill the fields.** The [focused control](ui.md#keyboard-shortcuts) owns typing, including plain Vim keys. The IME handles composition first. Resolve committed values locally, outside search. Never send the values to search providers, search history or ranking history.
4. **Check the destination.** Show the host and [full, untruncated URL](../design/dwight-ui-design.md#62-feature-states) before enabling Open or Copy URL. Changing an input invalidates the old result immediately. Discard a late resolution for an earlier submission.
5. **Cancel.** `Escape` closes the innermost prompt and restores prior focus. Drop the temporary values and destination on cancellation or dismissal. Saving, typing, reviewing and cancelling make no request to the destination, including for an icon or page title.

**Preview:** Use the same [labeled fields and local previews](plugins.md#view-model) as Snippets to show the resolved URL on every field edit. The field submission format and command/action IDs remain open. No new search prefix or filesystem grant is assumed.

## Open or copy

The plugin resolves the saved template and committed fields before review. Publish the validated URL and private [effect bindings](plugins.md#typed-host-operations) together. `Session::activate` selects one by identity. Recheck the definition version and exact scoped destination before any required confirmation and again with grants at commit. A changed definition or URL requires fresh review.

| Choice | Operation and result |
|---|---|
| **Open** (`Enter` on review) | `Open(target)` requires `os:open` and any grants for the resolved target. Hand the URL to the default browser. Report handoff acceptance separately from focus or page load. Never repeat an accepted open to gain focus. |
| **Copy URL** (Action Panel) | `Copy(text)` requires `clipboard:write`. Await acknowledgement from the originating [desktop adapter](architecture.md#os-ownership). No browser handoff occurs. |

`dwight-core` routes browser handoff through the OS adapter, delegating any window-dependent step to the originating UI. Use [per-session availability](core.md#operation-availability), including separate Wayland and X11 checks on Linux.

If Open is unsupported, offer authorized Copy URL explicitly. A denial, missing adapter or rejected handoff leaves the destination available for review while the view remains open. Show the error without retrying.

Apply accepted [session effects](core.md#action-effects-and-navigation) once; on dismissal after Open, leave focus with the new target. If the browser handoff times out after dispatch, report `outcome_unknown` and never replay the action.

Never log resolved URLs. Exclude the command, saved metadata, prompts, previews and actions from [CLI](cli.md) and [MCP](mcp.md#default-access) discovery, search and invocation, even for opted-in links.

## Glossary

**Quicklink**:
A saved title, optional keyword and reusable HTTPS address template. The keyword `issues` finds the link; the user supplies the issue search term separately.

**Fixed link**:
A Quicklink whose full address is known in advance. It goes straight to review without prompting for values.

**Fixed origin**:
The scheme, host and port that stay the same on every use. A field can supply a path segment or query value, but it cannot change `github.com` to another host.

**Parameter**:
A value supplied for this use of the link. In `?q={query}`, entering `a&b` produces `?q=a%26b` so the entire term remains one value.

**Resolved URL**:
The complete address after filling in and checking the template. The same address appears in review, Open and Copy URL; only Open hands it to the browser.

Also used here:

- [Placeholder and field](plugin-snippets.md#glossary): a Quicklinks placeholder, such as `{query}`, is allowed only in a path segment or query value.
- [Keyword, Root Search and ranking history](search.md#glossary).
- [Action binding, commit, submission, capability and unknown outcome](core.md#glossary): a binding here holds the exact reviewed URL. Submission is the browser handoff, not page load.
- [Desktop-only command](protocol.md#glossary).

## Performance

These are proposed, unmeasured targets for warm runs. Follow the [benchmark protocol](performance.md#benchmark-protocol). Use fixed grants and an in-memory catalog.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Open the example with `a&b` | Core receives Open action → validated destination ready for dispatch | < 2 ms |
| Review the same result | Commit the final field edit locally → first presented frame with the full encoded URL | Meets the [presentation target](ui.md#performance) |
| Search `issues` among 500 catalog entries including the opted-in link | `dwight-core` receives query → local ranked results ready for display | Meets the [local ranking target](search.md#performance) |
| Same Root Search on a warm desktop | Final character committed → first presented frame with the current match | Meets the [presentation target](ui.md#performance) |

Time browser handoff and clipboard acknowledgement separately from review.

Delay the browser adapter by 500 ms and keep navigating: input must remain responsive and only one Open may reach the adapter.

## Testing

Use the [shared acceptance tests](core.md#testing) with a recording browser and clipboard adapter.

- **Encode a value.** Submit `a&b`. The preview shows `q=a%26b` on the saved host. Review and Copy URL yield exactly the opening example. Only explicit Open produces a browser call.
- **Validate on save.** Save a fixed HTTPS link, then try a credential-bearing URL and a script URL. The fixed link needs no prompt; neither invalid definition becomes searchable.
- **Obsolete action.** Edit a value after review or replace the definition before dispatch. The obsolete action cannot open or copy either destination.
- **Revoked grant.** Revoke `os:open` before dispatch. No browser call occurs. With `clipboard:write`, an explicit Copy URL still succeeds.
- **Privacy.** Cancel a filled prompt and reopen it. Fields are empty, the clipboard is unchanged and neither logs nor ranking history contain the submitted value. CLI and MCP searches for `issues` return no Quicklinks entry.
