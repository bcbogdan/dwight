# Model Context Protocol

[Dwight docs](README.md) · Planned

Launch `dwight-mcp` or `dwight mcp` to expose selected commands to an agent. The [adapter configuration](CONFIGURATION.md#example-configuration) controls which tools, resources and actions the agent can use.

## Transport and trust

The explicitly launched adapter speaks MCP over `stdio`. It translates tool and resource requests into scoped [control API v1](PROTOCOL.md#connection-and-initialization) calls over `dwight/control.sock` in the `mcp` context. It has no palette session or HTTP listener. It never starts Dwight or evaluates commands itself. Even `dwight_calculate` requires the resident app.

Return `service_unavailable` when the resident cannot be reached. With a resident, missing cached rates return `rates_unavailable`; a desktop operation without an eligible desktop returns `ui_unavailable`. Even an authorized `dwight_ui_open` can only show the running app.

Keep optional Streamable HTTP disabled. Any future adapter listener requires loopback binding, bearer authentication, `Origin` validation and a `Host` allowlist. It must use the same resident policy.

**Trust boundary:** One `[mcp]` policy applies to all agents using the adapter. At `uid_only`, same-user software can impersonate either endpoint or claim the CLI context. Even a verified adapter identifies only the program; anyone with shell access can run it. Policy constrains agents confined to MCP. [Native plugins](PLUGINS.md#host-requirements) retain the user's OS privileges.

**OS consent:** External access relying on Dwight's OS grants, including cached results, requires mutually [verified peers](PROTOCOL.md#local-peer-identity) and a [headless consent grant](CONFIGURATION.md#headless-consent) for MCP and the data class. Keep access disabled until [the relevant qualification checks](ROADMAP.md#checks-before-enabling-later-integrations) establish peer identity and OS attribution. Tool grants and confirmation cannot override these checks.

## Default access

| Surface | Default when MCP is running | Required scope |
|---|---|---|
| `dwight_calculate` | Allowed | Local calculations and cached rates only; no history, copying, paste or network refresh |
| `dwight_apps_list` | Allowed | Installed app names and IDs only |
| `dwight_search` | Allowed | Only providers and fields already available to this caller; no private history or personalized ranking |
| `dwight_file_search`, `dwight_file_preview` | Off | Separate grants and explicit directory roots; content search also requires preview access |
| `dwight_calendar_agenda`, `dwight_contacts_search` | Off | Per-tool opt-in, limited to selected calendars or contact fields |
| `dwight://plugins`, `dwight://apps/running`, `dwight://calendar/today` | Off | Per-resource grant plus permission to read the underlying data |
| `dwight_app_launch`, `dwight_clipboard_copy`, `dwight_ui_open`, `dwight_system_command` | Off | Explicit tool and action grants; UI control also requires `allow_ui_control` |
| Clipboard History, Window Management, Snippets, Quicklinks and AI Chat | Unavailable initially | [Desktop-only commands](DESKTOP.md). Exclude their private data, action targets and results from MCP search, resources and follow-up actions. `dwight_clipboard_copy` confers no read access. |
| Third-party commands | Off | Trusted plugin plus an explicit grant for that plugin ID and command |

## Authorization and confirmation

**Enforcement:** `expose_to_mcp = true` makes an invokable command eligible for publication. Require [input and output schemas](PLUGINS.md#commands-views-and-host-operations). The resident core intersects global MCP grants, enabled plugins, command capabilities, OS permissions, headless consent grants and resource scope. Explicit denials win. Missing or unknown grants deny access. Trusting a native binary is separate from granting MCP access. Show the native privilege warning when approving a third-party command.

![Three MCP examples: reject a missing grant without prompting, require fresh desktop confirmation for a permitted protected action, or return only names and IDs for an app listing.](images/mcp-policy.svg)

- Apply policy before provider fan-out, including aliases, fallbacks and widgets. Filter tool listings, returned fields, counts, previews, resources and follow-up actions using the same scope. Resolve paths including symlinks before checking allowed roots. Recheck on each use and invalidate affected cached results and preview tokens on revocation.
- Destructive operations such as power changes, trash and shell execution need an explicit grant and fresh [in-app confirmation](PROTOCOL.md#action-validation-and-errors) of the exact target and arguments. Focus Cancel, omit a default Confirm accelerator and ignore keyboard approval for the first ~400 ms. Neither agent nor adapter can answer the prompt or receive a CLI challenge.
- Without a confirmation surface return `confirmation_required`. Decline returns `cancelled`; expiry returns `timeout` within 60 s. Cancelling the tool call or closing the adapter withdraws the prompt. Recheck authorization before dispatch.
- Exclude raw queries, paths, preview bodies, contact details, clipboard contents and calendar data from default logs. MCP requests do not update personal search or calculator history. Keep interactive frecency and history local, with controls to disable collection and clear stored data.
