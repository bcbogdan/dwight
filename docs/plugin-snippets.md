# Snippets

[Dwight docs](README.md) · [Plugin SDK](plugins.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Planned · `@builtin/snippets`

Snippets turns saved plain-text templates into finished text you can review, then copy or paste. This doc covers saving a definition, filling its fields and using the result. For templates that produce URLs, see [Quicklinks](plugin-quicklinks.md).

**Follow up after a support call.** Save **Follow-up** with the keyword `follow` and the body `Hi {name}, thanks for the update!`.
In your next reply, find `follow`, enter `Sam`, check the preview and press `Enter` to copy `Hi Sam, thanks for the update!`.

| At a glance | |
|---|---|
| View | Ordered rows of definitions, then labeled fields with a live preview |
| Definition actions | Create, Edit, Duplicate, Delete |
| Actions on finished text | Copy (`Enter`), Paste |
| Capabilities | `clipboard:write` for Copy; `os:paste` for Paste, plus `clipboard:read` and `clipboard:write` when it uses the clipboard temporarily |
| Storage | Definitions in `data/@builtin/snippets/`. Field values and expansions are never saved. |
| Root Search | Opt-in, per snippet: name and keyword only |
| Access | A [desktop-only command](protocol.md#desktop-only-commands) |

## What gets saved?

A **definition** is a name, plain-text body and optional unique keyword. A **use** is one expansion of that definition. Editing the definition changes future replies. Filling in a field changes only the current reply. A keyword helps you find a snippet in Dwight; typing it in another app never triggers expansion.

This feature initially requires the desktop client.

| Owner | Responsibility |
|---|---|
| Linked Rust plugin | Own definitions in the module’s [local data directory](configuration.md#settings-and-local-data), validate templates, match metadata and produce the final plain text. Keep bodies out of `config.toml`. |
| `dwight-core` | Own the Rust session, request stamps, private action bindings and policy. Call [SDK handlers](plugins.md#commands-views-and-host-operations) in process. |
| `dwight-ui` | Own editor drafts, field values, IME composition, live preview, selection and focus. Record the original window identity without blocking when available. Perform authorized clipboard work for this desktop. |

The palette calls the embedded core directly. Check support for [text fields](plugins.md#view-model) before offering flows that need them. Explain missing support and withhold affected actions. Never use a search box to collect private values.

## Create and maintain definitions

Open **Snippets** on the desktop. Offer **Create** as a view-level action so it remains available even when the collection is empty. For a selected definition, open the Action Panel with `Mod+.`. Keep destructive actions last and give them no default shortcut.

| User step | What happens internally |
|---|---|
| **Create** → enter a name, body and optional keyword | The UI keeps an unsaved draft. On Save, submit committed fields via `Session::activate`. The plugin's `run` validates the name, template and keyword against the current collection before writing. |
| Save `Hi {name` or reuse `follow` | Show the error below the body or keyword field, announce it and preserve the draft. No partial definition or search entry is published. Several snippets can omit a keyword. |
| **Edit** → change the saved reply | Recheck the exact selected definition. On success retain its identity, invalidate stale actions and refresh matches. Remove obsolete names and keywords from desktop Root Search. |
| **Duplicate** → customize the copy | Start a separate draft. Proposed default: leave the keyword empty to avoid a collision. Saving creates a distinct item. Cancelling leaves the original intact. |
| **Delete** → remove a saved reply | Resolve the specific definition again. Honor any host-required [confirmation](../design/dwight-ui-design.md#45-action-panel-and-confirmation), focusing Cancel first. After successful deletion, remove its matches and invalidate open prompts for that definition. |

`Escape` cancels the innermost editor or dialog once composition ends. A failed save keeps the last valid definition searchable and shows a correctable error. Publish changes only after storage succeeds. Apply [refresh or navigation](core.md#action-effects-and-navigation) once to the current view.

**Storage contract:** The plugin writes definitions atomically in `data/@builtin/snippets/` without a general `fs:write` grant. Recheck the collection version at commit. Save conflict handling remains to be detailed before implementation.

## Find and fill a reply

![Fill each field once and review the expansion. Cancel discards input. Before Copy or Paste, recheck the saved definition and grants.](images/plugin-snippets.svg)

1. **Search by name or keyword.** Enter Snippets locally. Each committed edit calls `Session::query` with the full search text. The plugin returns ordered `Rows` keyed by definition. Never match body text.
2. **Optionally make a snippet findable from [Root Search](search.md#root-search).** At startup and after saves, replace the plugin's contribution via [`PublishCatalog`](search.md#how-the-core-index-works). The host accepts only opted-in IDs, titles and keywords for desktop matching. Selecting a match explicitly opens the snippet. Never include a body, field or expanded preview in the root result. Opting out or disabling the plugin immediately withdraws the match and its bindings. Opting out keeps the definition in Snippets.
3. **Select the definition.** Open a [breadcrumb and labeled fields](../design/dwight-ui-design.md#62-feature-states) with a live preview. A fixed body goes straight to the finished preview. For `Hi {name}. Is {name} correct?`, show one `name` field. Substituting `Sam` updates both occurrences.
4. **Type the values.** Edit locally, including literal `hjkl` under every Vim setting. The IME gets first use of `Enter` and `Escape`. Show errors directly below the relevant control. Field edits never issue search queries, update ranking or touch the clipboard.
5. **Review or cancel.** Expand plain text only. Never evaluate code or treat input as another template. After composition, `Escape` cancels the prompt and restores previous focus and selection where possible. Drop the values and expanded preview on cancellation, completion or dismissal. Reopening starts with empty fields.

**Shared form and live-preview contract:** Share [labeled fields and local previews](plugins.md#view-model) with Quicklinks. Use the same plugin expansion rules for preview and submission. The control payload, placeholder grammar beyond `{name}`, escaping and empty-value rules remain open.

## Copy or paste the finished text

1. **Prepare the review.** The plugin resolves the current definition and committed fields outside search. Publish the exact finished preview and its private bindings together. An edit invalidates them immediately. If the template or expansion changed, [require fresh review](core.md#action-validation-and-errors) before any write.
2. **Choose the destination action.** With the finished preview active, [press `Enter`](ui.md#fast-typing-and-activation) for Copy. Offer Paste through Actions only when the original target can be verified. `Session::activate` selects the reviewed action by identity. Never queue a press or substitute another action.
3. **Wait for the desktop.** The core rechecks the binding, grants and availability at commit and routes the operation to the originating [desktop adapter](architecture.md#os-ownership). Only an acknowledgement permits success feedback or dismissal of the current view.

| Action | Required behavior |
|---|---|
| Copy | Bind `Copy(text)` directly to the finished expansion. Require `clipboard:write`. A denied write keeps the finished preview available and explains the missing permission. |
| Paste | Require `os:paste` for the same expansion. [Restore and verify the saved window](ui.md#focus-recovery-and-accessibility) before sending input. Temporary clipboard use also requires `clipboard:read` and `clipboard:write`. Preserve supported formats and restore only if Dwight’s write is still current. |

On target loss or refusal, offer an explicit authorized Copy. Never send input to a different window. Follow the [shared paste flow](plugin-emoji-picker.md#paste-or-copy) and [probe Paste independently](core.md#operation-availability) on macOS, Wayland and X11; a compositor may prevent target recovery. Windows is a future target.

## Privacy and recovery

- Keep bodies, field values and expanded text out of logs, ranking history and other clients. Exclude the command and all definitions, including opted-in metadata, from [CLI](cli.md) and [MCP](mcp.md#default-access) discovery, search, resources and invocation.
- Ignore stale results and cancel superseded reads. An unavailable store is a read error with Retry, never an empty collection.
- On dismissal, discard the prompt. Retry only safe reads. Report `outcome_unknown` for an interrupted mutation whose result is uncertain. Let the user inspect the saved definition, clipboard or destination; never automatically repeat a save, deletion, copy or paste.

## Glossary

**Snippet definition**:
A saved name, plain-text body and optional unique keyword. Editing the definition changes future uses.

**Snippet body**:
The reusable text of the definition. Only opted-in names and keywords can appear in desktop Root Search; the body stays private.

**Placeholder**:
A named gap in the body, such as `{name}` in `Hi {name}!`. A body with no placeholders is ready to use without a prompt.

**Field**:
The input for one distinct placeholder name during one use. In `Hi {name}. Is {name} correct?`, a single field supplies both occurrences.

**Expansion**:
The finished plain text for one use, such as `Hi Sam!`. Filling a field changes the expansion while leaving the saved definition intact.

Also used here:

- [Keyword, Root Search and ranking history](search.md#glossary): a snippet's keyword, such as `follow`, is unique within Snippets.
- [Action binding, commit, confirmation, capability and unknown outcome](core.md#glossary): a binding here holds the exact reviewed expansion.
- [Preview and paste target](ui.md#glossary), and [desktop-only command](protocol.md#glossary).

## Performance

These are proposed, unmeasured targets. Follow the [benchmark protocol](performance.md#benchmark-protocol).
Use 500 local definitions, each with a 1 KiB body and distinct keyword.
Ten names contain `follow`; opt in those ten for the root case. Keep the remaining root catalog fixed at 490 unrelated app and command entries.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Find `follow` in Snippets, metadata already loaded | Core receives `Session::query` → matching rows ready for display, excluding drawing | < 5 ms |
| Find the opted-in replies in Root Search | UI commits `follow` to GPU submission of the first frame with current matches | Meets the [GPU submission target](ui.md#performance) |
| Same Root Search edit | Input commit to actual presentation of that frame | Meets the [presentation target](ui.md#performance) |
| Fill `name` in a 1 KiB reply containing 20 occurrences | UI commits `Sam` to first presented preview with all substitutions | Meets the [presentation target](ui.md#performance) |

Delay the desktop Copy acknowledgement by 500 ms. The UI must remain responsive and show no early success.

Record storage completion and OS acknowledgement separately from search and preview timing. Mark presentation unmeasured when only submission is observable.

## Testing

Extend the [shared desktop checks](core.md#testing):

- **Save and duplicate.** Save a fixed reply and a parameterized one. Restart, search by keyword and verify the fixed reply needs no prompt. Duplicate it and reject a conflicting keyword without changing the original.
- **Cancel a prompt.** Enter `hjkl` via an IME in Modal mode. Only the field changes. Cancel, then reuse the snippet. Fields are empty, the clipboard is unchanged and no search request carried draft text.
- **Stale definition.** Change a definition from another graphical session during review. Reject the old submission before any host write. A new review uses the edited body.
- **Opt out of Root Search.** Remove root opt-in. The match disappears from Root Search and remains in Snippets. Check CLI search, ranking diagnostics, MCP resources and logs for leaks.
- **Lost support.** Lose Paste support with the preview open. Copy remains available when authorized. Withhold acknowledgement after dispatching Copy and verify that no second write occurs.
