# Model Context Protocol

[Dwight docs](README.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Planned

Launch `dwight-mcp` to expose selected commands to an agent. This doc covers the adapter, default access and how requests are authorized and confirmed. The [configuration](configuration.md#example-configuration) controls which tools, resources and actions agents can use.

## Transport and trust

The adapter speaks MCP over `stdio`. It maps tools and resources to fixed [control methods](protocol.md#methods) over Dwight's control socket in the `mcp` context. For example, `dwight_calculate` calls `calculate` in the resident, even for pure arithmetic. The adapter has no palette session or HTTP listener. It never starts Dwight or evaluates commands itself.

**Separate executable:** Ship `dwight-mcp` as a signed executable separate from the `dwight` CLI. OS-level [`verified` peer checks](protocol.md#local-peer-identity) can then bind the executable and code signature to the `mcp` or `cli` role without trusting a self-reported `initialize`.

| Condition | Result |
|---|---|
| Resident cannot be reached | `service_unavailable` |
| Updated adapter meets an [older running app](protocol.md#connection-rules) | `incompatible_version` |
| Cached rates are missing | `rates_unavailable` |
| Desktop operation without an eligible desktop | `ui_unavailable` |
| [Shared connection or request cap](protocol.md#connection-rules) reached by all agents together | Retryable `busy` over a request cap; extra connections are refused. The palette keeps its reserved capacity. |
| App catalog is still loading | Pass [catalog readiness](protocol.md#catalog-readiness) through so an agent never mistakes unfinished indexing for an empty result |

Even an authorized `dwight_ui_open` can only show the running app.

**HTTP:** Keep optional Streamable HTTP disabled. Any future adapter listener requires loopback binding, bearer authentication, `Origin` validation and a `Host` allowlist. It must use the same resident policy.

**Trust boundary:** One `[mcp]` policy applies to all agents using the adapter. It constrains only agents confined to MCP.

- At `uid_only`, same-user software can impersonate either endpoint or claim the CLI context. [Failed qualified checks](protocol.md#local-peer-identity) are refused without downgrade.
- Even a verified adapter identifies only the program. Anyone with shell access can run it.
- [Native plugins](plugins.md#host-requirements) retain the user's OS privileges.

**OS consent:** Access relying on Dwight's OS grants, including cached results, requires mutually verified peers and a [headless consent grant](configuration.md#headless-consent) for `mcp` and the data class. Keep it disabled until the [qualification checks](roadmap.md#qualification-by-capability) establish peer identity and OS attribution. On Linux these reads stay `unsupported_platform` until [executable verification](protocol.md#local-peer-identity) is qualified. Tool grants and confirmation cannot override these checks.

## Default access

| Surface | Default when MCP is running | Required scope |
|---|---|---|
| `dwight_calculate` | Allowed | Local calculations and cached rates only; no history, copying, paste or network refresh |
| `dwight_apps_list` | Allowed | Installed app names and IDs only |
| `dwight_search` | Allowed | Permitted catalog entries and fields only. No palette triggers, plugin queries, private history or personalized ranking. Use dedicated tools for calculations and files. |
| `dwight_file_search`, `dwight_file_preview` | Off | Separate grants and explicit directory roots; content search also requires preview access |
| `dwight_calendar_agenda` | Off | Per-tool opt-in, limited to selected calendars |
| `dwight://plugins`, `dwight://apps/running`, `dwight://calendar/today` | Off | Per-resource grant plus permission to read the underlying data |
| `dwight_app_launch`, `dwight_clipboard_copy`, `dwight_ui_open`, `dwight_system_command` | Off | Explicit tool and action grants; UI control also requires `allow_ui_control` |
| [Desktop-only commands](protocol.md#desktop-only-commands) | Unavailable initially | Exclude private data, action targets and results from MCP search, resources and follow-up actions. File Search grants never enable File Manager. `dwight_clipboard_copy` confers no read access or GIF Picker access. |
| Third-party commands | Off | Require a supported headless interface, local plugin trust and an explicit grant for the plugin ID and command |

## Authorization and confirmation

![Three MCP examples: reject a missing grant without prompting, confirm a permitted destructive action on the desktop and recheck before commit, or return only names and IDs for an app listing.](images/mcp-policy.svg)

**Enforcement:** The resident validates each method's input and output. It checks MCP grants, enabled plugins, command capabilities, OS permissions, headless consent and resource scope. Explicit denials win. Missing or unknown grants deny access. [Command registration](plugins.md#commands-views-and-host-operations) alone never publishes a tool. Show the native privilege warning when approving a third-party command.

**Filtering:** Apply policy before discovery, catalog matching, dispatch and delivery, including cache hits. Use the same scope for tool listings, returned fields, counts, previews, resources and follow-up actions. Resolve paths, including symlinks, before checking allowed roots. Recheck on each use. On revocation, invalidate affected cached results and preview tokens.

**Destructive operations:** Power changes, trash and shell execution need an explicit grant and fresh [in-app confirmation](core.md#action-validation-and-errors) of the exact target and arguments. The prompt [guards against accidental approval](core.md#confirmation). Dwight holds the request open meanwhile. Neither agent nor adapter receives a confirmation ID or can answer the prompt.

| Event | Result |
|---|---|
| No confirmation surface | `confirmation_required` |
| The user declines | `cancelled` |
| No approval by the [confirmation deadline](core.md#action-validation-and-errors) or the request deadline, whichever is earlier | `timeout`. Nothing ran. |
| The call is cancelled or the adapter closes | Withdraw the prompt and cancel uncommitted work |
| The user approves | Recheck authorization and the exact target at [commit](core.md#commit-at-most-once). The operation gets its own [adapter deadline](core.md#desktop-adapters), still within the request deadline. |
| The operation expires before execution | `timeout` |
| Execution is uncertain | `outcome_unknown`. Never replay a mutation. |

**Privacy:** Exclude raw queries, paths, preview bodies, clipboard contents and calendar data from default logs. MCP neither reads nor updates ranking or calculator history. Keep [history controls](configuration.md#settings-and-local-data) local.

## Glossary

**Adapter**:
The `dwight-mcp` process. It translates MCP tools and resources into control methods. The resident enforces policy. This is unrelated to the core's [desktop adapters](core.md#desktop-adapters).

**Tool grant**:
An entry in `allowed_tools` that lets agents call one named tool. It cannot authorize an action, widen a file or calendar scope, or confer OS access.

Also used here:

- [Caller scope, caller context and desktop-only command](protocol.md#glossary): the caller context is `mcp`.
- [Capability, confirmation, OS consent, commit and unknown outcome](core.md#glossary).
- [Headless consent](configuration.md#glossary): approved separately for `mcp`.
- [Plugin trust](plugins.md#glossary): required before granting a third-party command.

## Performance

There is no MCP-specific numeric target. The control round trip underneath each call meets the [protocol target](protocol.md#performance). Report adapter startup, MCP encoding, resident work and time waiting for confirmation separately.

Agent traffic must leave the palette responsive:

- Global [connection, request and memory caps](protocol.md#connection-rules) cover all agents together.
- MCP work never uses the [capacity reserved for the desktop](core.md#keeping-work-off-the-input-path).
- With agents at the caps, opening and typing still meet the [desktop targets](ui.md#performance).

## Testing

| Action | Expected result |
|---|---|
| Call `dwight_app_launch` without its tool grant | Return `permission_denied`. No prompt appears and nothing runs. |
| Grant `dwight_app_launch` without the matching action grant | Return `permission_denied`. A tool grant cannot authorize the action. |
| Grant a power action while `system:power` is still in `denied_capabilities` | Deny it without prompting. Explicit denials win. |
| Call `dwight_apps_list` with defaults | Return installed names and IDs only, without running status or paths. |
| Call `dwight_search` with `fs readme` | Match the literal text against permitted catalog entries. No plugin query or personalized order. |
| Request a granted destructive action and approve it | The app prompts with the exact target and arguments. Recheck access and target, then commit once. |
| Press a key to approve inside the prompt's [initial guard](core.md#confirmation) | Ignore it. Cancel keeps focus. |
| Decline the prompt, then repeat with no confirmation surface | `cancelled`, then `confirmation_required`. Nothing runs. |
| Close the adapter while its prompt is visible | The prompt closes, a late approval is ignored and nothing runs. |
| Leave a prompt unanswered past the confirmation deadline or an earlier request deadline | `timeout`. Nothing runs. |
| Grant `dwight_file_search` for one root, then request contents | Filename search works in that root. Content search stays denied without preview access. |
| Request a path inside an allowed root that is a symlink to a file outside it | Resolve the symlink first and deny access. |
| Revoke a root after returning results and a preview token | Cached results and the token stop working. No names or counts leak. |
| Request calendar data with a tool grant but no headless consent for `mcp` | Return `permission_denied`, including for cached events. |
| Request the same data on Linux with `uid_only` peers | Return `unsupported_platform`. |
| List tools and search after enabling Clipboard History | No command, count or content from a [desktop-only plugin](protocol.md#desktop-only-commands) appears. |
| Register a third-party command without granting it to MCP | No tool is published. |
| Stop Dwight, then call `dwight_calculate` with pure arithmetic | Return `service_unavailable`. The adapter does not evaluate it or start Dwight. |
| Connect an updated adapter to an older running app | Return `incompatible_version`. |
| Call `dwight_search` during the first app scan | Report unfinished indexing instead of an empty completed result. |
| Saturate the request cap from several agents, then type in the palette | Extra calls return retryable `busy`. The palette stays responsive. |
| Inspect default logs after file, calendar and clipboard calls | No raw query, path, preview body, clipboard content or calendar data. |
| Launch an app and calculate through MCP | Ranking and calculator history stay unchanged. |

Cover the MCP checks in [qualification by capability](roadmap.md#qualification-by-capability) before enabling the adapter. Shared connection and identity cases are in the [protocol tests](protocol.md#testing).
