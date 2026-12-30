# Snippets

[Plugin specs](README.md) · Planned · `@builtin/snippets` · [Product summary](../DESKTOP.md#snippets)

**Follow up after a support call.** Save **Follow-up** with the keyword `follow` and the body `Hi {name}, thanks for the update!`.
In your next reply, find `follow`, enter `Sam`, check the preview and press `Enter` to copy `Hi Sam, thanks for the update!`.

## What gets saved?

A **definition** is a name, plain-text body and optional unique keyword. A **use** is one expansion of that definition. Editing the definition changes future replies. Filling in a field changes only the current reply. A keyword helps you find a snippet in Dwight; typing it in another app never triggers expansion.

This [Phase 5](../ROADMAP.md#phase-5-utilities-and-platform-expansion) feature initially requires the desktop client.

| Owner | Responsibility |
|---|---|
| Rust built-in | Implement `Plugin` in `dwightd`. Own definitions in the module’s [local data directory](../CONFIGURATION.md#settings-and-local-data), validate templates, match metadata and produce the final plain text. Keep bodies out of `config.toml`. |
| `dwightd` | Own navigation, committed search, result keys and generations, action validation and policy. Call [proposed SDK v2 handlers](../PLUGINS.md#commands-views-and-host-operations) in process. There is no native plugin subprocess. |
| `dwight-ui` | Own editor drafts, field values, IME composition, live preview, selection and focus. Capture the original window on palette open and perform authorized clipboard work for this desktop. |

The UI connects over [client RPC v1](../PROTOCOL.md#connection-and-initialization). Negotiate [text fields](../PLUGINS.md#view-model) during `initialize` before offering flows that need them.
Explain missing support and withhold affected actions. Never use a search box to collect private values. The experimental SDK v1 example does not implement these controls.

## Create and maintain definitions

Open **Snippets** on the desktop. Offer **Create** as a view-level action (`view_generation` target in `action.execute`) so it remains available even when the collection is empty. For a selected definition, open the Action Panel with `Mod+.`. Keep destructive actions last and give them no default shortcut.

| User step | What happens internally |
|---|---|
| **Create** → enter a name, body and optional keyword | The UI keeps an unsaved draft. On Save, send submitted controls through `action.execute` to `execute`. Validate the name, template and keyword against the current collection before writing. |
| Save `Hi {name` or reuse `follow` | Show the error below the body or keyword field, announce it and preserve the draft. No partial definition or search entry is published. Several snippets can omit a keyword. |
| **Edit** → change the saved reply | Recheck the exact selected definition. On success retain its identity, invalidate stale actions and refresh matches. Remove obsolete names and keywords from desktop Root Search. |
| **Duplicate** → customize the copy | Start a separate draft. Proposed default: leave the keyword empty to avoid a collision. Saving creates a distinct item. Cancelling leaves the original intact. |
| **Delete** → remove a saved reply | Resolve the specific definition again. Honor any host-required [confirmation](../../design/dwight-ui-design.md#45-action-panel-and-confirmation), focusing Cancel first. After successful deletion, remove its matches and invalidate open prompts for that definition. |

`Escape` cancels the innermost editor or dialog once composition ends. A failed save keeps the last valid definition searchable and shows a correctable error. Publish changes only after storage succeeds. The daemon validates any [refresh or navigation effect](../PROTOCOL.md#action-effects-and-navigation) and delivers it once through `session.effects`.

**Storage contract:** Persist definitions through the host-scoped KV/blob storage operations (`StoreGet`/`StorePut`/`StoreDelete`) backed by `data/<plugin-id>/` with atomic writes, requiring no general `fs:write` grant. Save conflict handling remains to be detailed before implementation.

## Find and fill a reply

![Fill each field once and review the expansion. Cancel discards input. Before Copy or Paste, recheck the saved definition and grants.](../images/plugin-snippets.svg)

1. **Search by name or keyword.** `session.open` starts the palette session. Entering Snippets activates a dedicated view. Each committed edit sends the full search text via `session.query` with a new revision. `dwightd` calls read-only `query` with `scope = "command"` and returns matching rows keyed by definition. Never match body text.
2. **Optionally make a snippet findable from [Root Search](../SEARCH.md#root-search).** Only opted-in names and keywords appear there, only on the desktop. Selecting a match explicitly opens the snippet. Never include a body, field or expanded preview in the root result. Withdrawing opt-in removes that match while keeping the definition in Snippets.
3. **Select the definition.** Open a [breadcrumb and labeled fields](../../design/dwight-ui-design.md#62-later-phases) with a live preview. A fixed body goes straight to the finished preview. For `Hi {name}. Is {name} correct?`, show one `name` field. Substituting `Sam` updates both occurrences.
4. **Type the values.** Edit locally, including literal `hjkl` under every Vim setting. The IME gets first use of `Enter` and `Escape`. Show errors directly below the relevant control. Field edits never issue `session.query`, update ranking or touch the clipboard.
5. **Review or cancel.** Expand plain text only. Never evaluate code or treat input as another template. After composition, `Escape` cancels the prompt and restores previous focus and selection where possible. Drop the values and expanded preview on cancellation, completion or dismissal. Reopening starts with empty fields.

**Shared form and live-preview contract:** Use the negotiated declarative [form/live-preview view capability](../PLUGINS.md#view-model) shared with Quicklinks—declaring labeled fields and a generic template preview specification without hardcoding snippet-specific logic in `dwight-ui`. Keep draft values in the UI for immediate feedback; `dwightd` always re-validates and expands the saved definition in `execute` on submission. The exact control payload, placeholder grammar beyond `{name}`, escaping, empty-value rules and Root Search metadata publication mechanism are still open.

## Copy or paste the finished text

1. **Choose the destination action.** With the finished preview active, `Enter` means Copy. Offer Paste through Actions only when the original target can be verified. Neither action accepts [pending Enter](../PALETTE.md#fast-typing-and-activation). Never turn a missing action into another action.
2. **Validate the submission.** `action.execute` binds submitted controls to the session, view, revision, item key, generation and registered action. The daemon [checks them again](../PROTOCOL.md#action-validation-and-errors) and calls `execute`. The plugin validates values and expands the saved definition. If it changed after preview, require a fresh review before any write.
3. **Wait for the desktop.** The plugin uses `ctx.host.call`. The daemon checks grants and current availability, then routes the operation to the originating [desktop bridge](../ARCHITECTURE.md#os-ownership). Only an acknowledgement permits success feedback or dismissal.

| Action | Required behavior |
|---|---|
| Copy | `CopyText { text }` requires `clipboard:write`. A denied write keeps the finished preview available and explains the missing permission. |
| Paste | `Paste { text }` requires `os:paste`. [Restore and verify the saved window](../PALETTE.md#focus-recovery-and-accessibility) before sending input. Temporary clipboard use also requires `clipboard:read` and `clipboard:write`. Preserve supported formats and restore only if Dwight’s write is still current. |

On target loss or refusal, offer an explicit authorized Copy. Never send input to a different window. Follow the [shared paste flow](EMOJI-PICKER.md#paste-or-copy) and [probe Paste independently](../ARCHITECTURE.md#operation-availability) on macOS, Wayland and X11; a compositor may prevent target recovery. Windows is a future target.

## Privacy and recovery

- Keep bodies, field values and expanded text out of logs, ranking history and other clients. Exclude the command and all definitions, including opted-in metadata, from [CLI](../CLI.md) and [MCP](../MCP.md#default-access) discovery, search, resources and invocation.
- Ignore stale results and cancel superseded reads. On a patch gap, suspend actions until `session.snapshot` restores current state. An unavailable store is a read error with Retry, never an empty collection.
- On disconnect, invalidate the old prompt and start a fresh session. Retry only safe reads. Report `outcome_unknown` for an interrupted mutation whose result is uncertain. Let the user inspect the saved definition, clipboard or destination; never automatically repeat a save, deletion, copy or paste.

## Performance

Proposed targets using the [shared budgets](../PERFORMANCE.md#latency-and-resource-targets) and [benchmark protocol](../PERFORMANCE.md#benchmark-protocol).
Use at least 100 warm runs per case with 500 local definitions, each with a 1 KiB body and distinct keyword.
Ten names contain `follow`; opt in those ten for the root case. Keep the remaining root catalog fixed at 490 unrelated app and command entries.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Find `follow` in Snippets, metadata already loaded | Daemon receives decoded `session.query` → matching rows ready for serialization, excluding transport and drawing | < 5 ms |
| Find the opted-in replies in Root Search | UI commits `follow` to GPU submission of the first frame with current matches | < 12 ms |
| Same Root Search edit | Input commit to actual presentation of that frame | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| Fill `name` in a 1 KiB reply containing 20 occurrences | UI commits `Sam` to first presented preview with all substitutions | < 35 ms at 60 Hz; < 25 ms at 120 Hz |

Delay the desktop Copy acknowledgement by 500 ms. The UI must remain responsive and show no early success. Record storage completion and OS acknowledgement separately from search and preview timing. Mark presentation unmeasured when only submission is observable.

## Acceptance cases

Extend the [shared desktop checks](../PERFORMANCE.md#acceptance-tests):

- Save a fixed reply and a parameterized one. Restart, search by keyword and verify the fixed reply needs no prompt. Duplicate it and reject a conflicting keyword without changing the original.
- Enter `hjkl` via an IME in Modal mode. Only the field changes. Cancel, reopen and verify empty fields, an unchanged clipboard and zero search requests carrying draft text.
- Change a definition from another graphical session during review. Reject the old submission before any host write. A new review uses the edited body.
- Remove root opt-in. The match disappears from Root Search and remains in Snippets. Check CLI search, ranking diagnostics, MCP resources and logs for leaks.
- Lose Paste support with the preview open. Copy remains available when authorized. Disconnect after dispatching Copy and verify that reconnect sends no second write.
