# Model Context Protocol

[Dwight docs](README.md) · [Glossary](domain.md) · Planned

Launch `dwight-mcp` to expose selected commands to an agent. The [adapter configuration](CONFIGURATION.md#example-configuration) controls which tools, resources and actions the agent can use. Keep `dwight-mcp` as a separate signed executable from `dwight` (CLI) so OS-level `verified` peer verification can bind executable and code signature to the `mcp` vs. `cli` role without trusting self-reported `initialize`.

## Transport and trust

The adapter speaks MCP over `stdio`. It maps tools and resources to fixed [control methods](PROTOCOL.md#connection-and-initialization) over `dwight/control.sock` in the `mcp` context. For example, `dwight_calculate` calls `calculate` in the resident, even for pure arithmetic. The adapter has no palette session or HTTP listener. It never starts Dwight or evaluates commands itself.

Return `service_unavailable` when the resident cannot be reached and `incompatible_version` when an updated adapter meets an [older running app](PROTOCOL.md#connection-and-initialization). With a resident, missing cached rates return `rates_unavailable`; a desktop operation without an eligible desktop returns `ui_unavailable`. Pass [catalog readiness](PROTOCOL.md#catalog-readiness) through so an agent never mistakes unfinished indexing for an empty result. Even an authorized `dwight_ui_open` can only show the running app.

Keep optional Streamable HTTP disabled. Any future adapter listener requires loopback binding, bearer authentication, `Origin` validation and a `Host` allowlist. It must use the same resident policy.

[Connection and request caps](PROTOCOL.md#connection-and-initialization) apply across all agents together. Over the limit, calls return retryable `busy`; the palette keeps its reserved capacity.

**Trust boundary:** One `[mcp]` policy applies to all agents using the adapter. Use the strongest qualified peer checks in both directions. Reject failures without downgrade. At `uid_only`, same-user software can impersonate either endpoint or claim the CLI context. Even a verified adapter identifies only the program; anyone with shell access can run it. Policy constrains agents confined to MCP. [Native plugins](PLUGINS.md#host-requirements) retain the user's OS privileges.

**OS consent:** External access relying on Dwight's OS grants, including cached results, requires mutually [verified peers](PROTOCOL.md#local-peer-identity) and a [headless consent grant](CONFIGURATION.md#headless-consent) for MCP and the data class. On Linux, `SO_PEERCRED` (`uid_only`) keeps OS-consent headless reads `unsupported_platform` until race-free executable verification (such as `SO_PEERPIDFD` plus verified binary identity) is qualified. Keep access disabled until [the relevant qualification checks](ROADMAP.md#qualification-by-capability) establish peer identity and OS attribution. Tool grants and confirmation cannot override these checks.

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
| [Desktop-only commands](DESKTOP.md) | Unavailable initially | Exclude private data, action targets and results from MCP search, resources and follow-up actions. File Search grants never enable File Manager. `dwight_clipboard_copy` confers no read access or GIF Picker access. |
| Third-party commands | Off | Require a supported headless interface, local plugin trust and an explicit grant for the plugin ID and command |

## Authorization and confirmation

**Enforcement:** The resident validates each method's input and output and checks MCP grants, enabled plugins, command capabilities, OS permissions, headless consent and resource scope. Explicit denials win. Missing or unknown grants deny access. [Command registration](PLUGINS.md#commands-views-and-host-operations) alone never publishes a tool. Show the native privilege warning when approving a third-party command.

![Three MCP examples: reject a missing grant without prompting, confirm a permitted destructive action on the desktop and recheck before commit, or return only names and IDs for an app listing.](images/mcp-policy.svg)

- Apply policy before discovery, catalog matching, dispatch and delivery, including cache hits. Filter tool listings, returned fields, counts, previews, resources and follow-up actions using the same scope. Resolve paths including symlinks before checking allowed roots. Recheck on each use and invalidate affected cached results and preview tokens on revocation.
- Destructive operations such as power changes, trash and shell execution need an explicit grant and fresh [in-app confirmation](PROTOCOL.md#action-validation-and-errors) of the exact target and arguments. Focus Cancel, omit a default Confirm accelerator and ignore keyboard approval for the first ~400 ms. Neither agent nor adapter can answer the prompt.
- Without a confirmation surface return `confirmation_required`. Decline returns `cancelled`; approval expires at the earlier of 60 s or the request deadline. The operation then gets its own [adapter deadline](PROTOCOL.md#desktop-adapters), still within the request deadline. Cancelling the call or closing the adapter withdraws the prompt and cancels uncommitted work. Recheck authorization and the exact target at [commit](CORE-DATA-MODEL.md#commit-at-most-once). Return `timeout` for expiry before execution and `outcome_unknown` for uncertain execution. Never replay a mutation.
- Exclude raw queries, paths, preview bodies, clipboard contents and calendar data from default logs. MCP neither reads nor updates ranking or calculator history. Keep [history controls](CONFIGURATION.md#settings-and-local-data) local.
