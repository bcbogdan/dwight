# Contacts

[Plugin specs](README.md) · Planned · `@builtin/contacts` · [Product summary](../UTILITIES.md#contacts)

Two people named Alex appear in your address book. Find Alex at the right company, check which number is labeled Work and copy that number without starting a call.

## Where contact data lives

The native address book owns people, their fields and any edits. Dwight shows a searchable list and a card for the highlighted person. Permission to read a card, permission to receive live Root Search text and permission to copy a value are separate decisions.

- `plugins/contacts` is a planned [Phase 5](../ROADMAP.md#phase-5-utilities-and-platform-expansion) Rust built-in linked into `dwightd`. The daemon calls its proposed [SDK v2 `Plugin` handlers](../PLUGINS.md#commands-views-and-host-operations) directly. The current experimental SDK v1 has no request-scoped host handle.
- `dwightd` owns caller scope, navigation, committed queries, layout, ranked rows, previews and execution. Contacts turns scoped records into declarative `View` snapshots and action references. A stable item key distinguishes people who share a name.
- `dwight-ui` owns draft input, focus, highlight, scroll and Rune rendering. It also owns native consent, address book access and clipboard writes for its desktop. The UI and other clients use [client RPC v1](../PROTOCOL.md#connection-and-initialization), versioned separately from the SDK.

## Allow address book access

![A dedicated search needs read access. Live Root Search additionally requires opt-in. The MCP tool needs explicit grants and can match and return only permitted fields.](../images/plugin-contacts.svg)

1. **Enable Contacts and open it explicitly.** The [sample configuration](../CONFIGURATION.md#example-configuration) shows how to disable the built-in. When enabled, its title and aliases can be discovered from the command catalog without reading a single contact.
2. **Grant the read.** `query` uses `ctx.host.call` with `ReadContacts`. `dwightd` checks `os:contacts:read`, caller scope and current operation availability. It routes the approved request over the connected UI's bidirectional RPC channel. Only an explicit user flow may ask for initial OS consent.
3. **Return to search.** The authorized bridge reads native records using push-down query and field filtering (or feeds a revocable daemon-side cache invalidated immediately on address-book change or consent revocation) so a 10,000-contact address book is never transferred whole over IPC on every keystroke, returning only permitted data. Use Contacts on macOS; probe services individually on Linux and Windows. [Support and availability](../ARCHITECTURE.md#operation-availability) vary by desktop. No background permission prompt or fallback to another login session.

If consent is denied, show how to revisit settings. A denied read is an error, never an empty address book. Granting read access alone leaves unprefixed Root Search text private.

## Find the right person

1. **Open Contacts and type `Alex`.** `session.push` activates the command. Each committed edit sends `session.query` with the full text and a new revision. The daemon calls read-only `query` with `scope = "command"` and the resolved layout. Ignore drafts still under IME composition.
2. **Compare matches.** The default `preview` layout pairs the list with a card. Show the available avatar or initials, organization, labeled phone numbers, emails, addresses and quick actions. Omit unavailable fields. Never fetch a remote avatar under the contacts grant.
3. **Move with `Ctrl+J` / `Ctrl+K`.** The UI changes highlight locally. Inline cards render immediately. For lazy cards, wait 25 ms, then send `preview.fetch` with the active item key. The daemon calls `preview` with the scoped token. Cancel the old fetch and accept only ordered chunks for the selected request.
4. **Use a smaller view.** `Mod+L` cycles `preview`, `list` and `compact`. `session.set_layout` requeries with the current text and preserves the selected key when present. If the preview pane [collapses](../PALETTE.md#responsive-sizing), focus results and press `Space` for Quick Preview.

## Find someone directly from Root Search

1. **Opt in to live Contacts results.** Keep [live-query consent](../CONFIGURATION.md#settings-and-local-data) local. Without it, matching command metadata can still open Contacts. Neither enabling the plugin nor publishing an MCP tool authorizes delivery of typed text.
2. **Type `Alex` in Root Search.** Before dispatch, `dwightd` checks consent, read access, caller scope, minimum length and deadline. Empty input and explicit prefixes assigned to other providers send Contacts nothing. For an eligible edit, call `query` with `scope = "root"`, the active root layout and remaining budget.
3. **Select the matching person.** Show inline rows in the default `compact` layout. The [provider defaults](../SEARCH.md#scheduling-live-providers) are two grapheme clusters, ten rows and 50 ms including queueing unless overridden. On unprefixed Root Search, bridge-backed Contacts uses the short typing debounce (100 ms, or a configured override) so typing does not hammer native OS frameworks on every character. `local_complete` waits only for the in-memory app/command catalog and local calculator; Contacts must never delay `local_complete` or run from [queued Enter](../PALETTE.md#fast-typing-and-activation).
4. **Press `Enter` on a current row.** By default, `execute` requests a `PushView` for that contact in `preview`. The daemon validates the destination and delivers a fresh snapshot through `session.effects`. `Mod+[` restores the root query and selection where possible.
5. **Optional shortcut:** Configure `Enter` to copy the primary email instead. Show the actual action in the footer and follow the copy path below. If the primary address is missing or ambiguous, offer explicit field selection. Never silently copy the first address or substitute another action.

## Act on one field

Check the label and value, then use a card action or `Mod+.` to open the [Action Panel](../PALETTE.md#keyboard-shortcuts). For example, when Home and Work both appear, the user must be able to choose **Work**. `Escape` closes the panel without dispatching an action.

`action.execute` carries the session, view, revision, stable item key, generation and declared action ID. `dwightd` resolves the displayed person and value, validates any control input and checks grants before `execute`. If the number changes, advance the generation and reject the stale choice. Reordering the list alone preserves the target.

| Choice | Host work after validation |
|---|---|
| Copy Email / Copy Phone | `CopyText { text }` writes just the chosen value via the originating UI with `clipboard:write`. Await acknowledgement. No paste or clipboard read. |
| Compose Email | `Open { target }` hands a `mailto:` target for the selected address to a registered handler. Dwight does not send the message. |
| Call / Message | Use `Open` for the selected number and supported handler. Offer each operation only when available; never switch between them on failure. |
| Open in Native Contacts App | Use `Open` for the selected native record when the platform supports addressing it. Avoid name-based guesses. |

Every `Open` requires `os:open` and grants for the resolved target. Check [host operations](../PLUGINS.md#typed-host-operations) again at dispatch. On failure keep the card usable. Report an accepted handoff separately from focus; never retry it to obtain focus. Deliver success effects only after acknowledgement via [the daemon](../PROTOCOL.md#action-effects-and-navigation).

**Open contracts:** Define how repeated fields bind to declared actions, how to identify a primary email across services, the matching rules and the configuration key for the shortcut. The bridge's field selectors and supported native targets also need platform-specific definitions.

## Search from a terminal or agent

- **CLI:** `dwight run contacts:search "Alex" --json` uses the CLI shorthand for `@builtin/contacts:search`. The [structured example](../CLI.md#planned-commands) is `dwight run @builtin/contacts:search --args-json '{"query":"Alex","field":"email"}'`. The exact meaning of `field` and the result schema remain open.
- **Dispatch:** `command.invoke` calls `invoke` with validated arguments. Validate `ActionOutcome.data` before delivery. `--json` prints only that data; errors go to stderr with nonzero exit. No card, implicit primary action, clipboard write or UI launch. Native reads still require a running authorized bridge.
- **MCP:** `dwight_contacts_search` is off by default. Require an eligible invokable command (`expose_to_mcp = true`), tool opt-in, read permissions and explicit `[mcp]` `contact_fields`. Empty scope grants nothing. A granted field set is a ceiling regardless of requested arguments.
- **Indirect access:** Apply [MCP policy](../MCP.md#authorization-and-confirmation) before provider dispatch and to matching, rows, counts, previews and follow-up actions. A hidden phone number must not become discoverable through `dwight_search` or a count. A read grant cannot authorize copying or calling.

## Failure and recovery

- Report `unsupported_platform` for missing native support, `ui_unavailable` for a missing bridge, `permission_denied` for missing consent and `service_unavailable` for temporary service loss. Offer retry for safe reads. Preserve unrelated Root Search results on timeout.
- Superseding edits and dismissal cancel outstanding reads. Drop late snapshots and preview chunks. On revocation remove affected rows and cards, invalidate tokens and cancel pending activation. Keep queries, contact details and preview bodies out of default logs and personal ranking history.
- On a [patch sequence gap](../PROTOCOL.md#session-state-and-streaming), pause actions and request `session.snapshot`. After reconnect, initialize a new session and resubmit only the current safe read. If a copy or handoff may have completed, report `outcome_unknown` and let the user verify it.

## Performance

Proposed targets, unmeasured. Follow the [shared benchmark protocol](../PERFORMANCE.md#benchmark-protocol) and [latency targets](../PERFORMANCE.md#latency-and-resource-targets). Run 100 warm iterations per case on a named release build and 60 Hz desktop. Use a deterministic bridge with 10,000 contacts, ten matching `Alex`, two numbers and two emails per match, and initials for avatars.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Dedicated search for `Alex` | Daemon receives `session.query` → matching snapshot ready to serialize, including queueing and an in-process fixture read | < 20 ms |
| Live root matches, authorized bridge with 10 ms simulated round trip | UI commits final `x` → first presented frame with current Contacts rows at 60 Hz | < 75 ms |
| Lazy text card, same bridge delay | Stable selection → first readable presented frame for that person, including 25 ms dwell, RPC and drawing | < 75 ms |

Report real native lookup, OS consent, address book sync and clipboard acknowledgement separately. [Delay the live provider](../PERFORMANCE.md#responsiveness-under-load) beyond its 50 ms default deadline. Local results must still meet P95 < 12 ms to GPU submission and < 35 ms at 60 Hz or < 25 ms at 120 Hz to presentation. Drop late Contacts rows.

## Acceptance cases

Use [controlled adapters](../ARCHITECTURE.md#shared-code-and-native-adapters) alongside the [shared checks](../PERFORMANCE.md#acceptance-tests).

- Grant native read only. Type `Alex` at root and verify zero Contacts queries. Open Contacts explicitly and verify the same text returns both people.
- Delay the first Alex's card, move to the second and copy Work. Only the second card appears; exactly one clipboard request contains the second person's work number.
- Change a primary email after keydown or revoke clipboard access before dispatch. No value is copied and no mail handler opens.
- Grant MCP access to email only. Search by a unique hidden phone number; no result, count or action reveals the match. Revoke access mid-read and verify no late data escapes.
- Stop the bridge and run the CLI search. Verify `ui_unavailable`, nonzero exit, empty stdout and no OS prompt.
