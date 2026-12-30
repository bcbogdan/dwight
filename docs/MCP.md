# Model Context Protocol

[Dwight docs](README.md) · Planned

Launch `dwight-mcp` or `dwight mcp` to expose selected commands to an agent. The [adapter configuration](CONFIGURATION.md#example-configuration) controls which tools, resources and actions the agent can use.

## Transport and trust

The adapter runs over `stdio` when explicitly launched. Local Streamable HTTP is disabled by default; enabling it requires loopback binding, mandatory bearer authentication, `Origin` validation and `Host` header validation (to block DNS rebinding). Starting `dwightd` alone opens no HTTP listener.

**Trust boundary:** One global `[mcp]` policy applies to all adapter clients and transports in this release. It limits operations available through Dwight's MCP interface. Local IPC identifies the OS user; it cannot establish that a same-user process really is the CLI or adapter. Software with independent shell or configuration access retains the user's privileges outside this policy. Native plugins run with the same [trust limitation](PLUGINS.md#host-requirements). For desktop confirmation bridges, `dwightd` additionally applies [peer-credential verification](PROTOCOL.md#desktop-bridge-reverse-rpc) where available so a stray same-user process cannot impersonate `dwight-ui` when the UI is not running.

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

**Enforcement:** `expose_to_mcp = true` makes an invokable command eligible for publication. Require [input and output schemas](PLUGINS.md#commands-views-and-host-operations). `dwightd` intersects global MCP grants, enabled plugins, command capabilities, OS permissions and resource scope. Explicit denials win. Missing or unknown grants deny access. Trusting a native binary is separate from granting MCP access. Show the native privilege warning when approving a third-party command.

![Three MCP examples: reject a missing grant without prompting, require fresh desktop confirmation for a permitted protected action, or return only names and IDs for an app listing.](images/mcp-policy.svg)

- Apply policy before provider fan-out, including aliases, fallbacks and widgets. Filter tool listings, returned fields, counts, previews, resources and follow-up actions using the same scope. Resolve paths including symlinks before checking allowed roots. Recheck on each use and invalidate affected cached results and preview tokens on revocation.
- For destructive actions such as power changes, trash operations and shell execution, require both an explicit grant and a fresh user confirmation bound to the exact operation and arguments. Agent-initiated desktop confirmation prompts must guard against accidental approval: focus Cancel first, provide no default Confirm accelerator, and enforce a brief (~400 ms) input guard before Confirm accepts keyboard activation so focus-stealing cannot turn a stray `Enter` into approval. If no UI can confirm, return `confirmation_required` without executing. A prompt cannot override a denial.
- Exclude raw queries, paths, preview bodies, contact details, clipboard contents and calendar data from default logs. MCP requests do not update personal search or calculator history. Keep interactive frecency and history local, with controls to disable collection and clear stored data.
