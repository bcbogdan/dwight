# Configuration and local data

[Dwight docs](README.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Planned

Use `config.toml` to set shortcuts, plugin options and [MCP policy](mcp.md#default-access). This doc covers where settings and local data live, how changes reload and how headless access is approved. Keep approvals, credentials and personal data local to each machine.

## Settings and local data

| Platform | Settings | Local data |
|---|---|---|
| macOS | `~/.config/dwight/config.toml` | `~/Library/Application Support/Dwight` |
| Linux | `$XDG_CONFIG_HOME/dwight/config.toml` (default `~/.config/dwight/config.toml`) | `$XDG_DATA_HOME/dwight` (default `~/.local/share/dwight`) |
| Windows | `%APPDATA%\dwight\config.toml` | `%LOCALAPPDATA%\Dwight` |

### Development builds

Launch development builds explicitly and never import release grants. They use separate locations:

| Platform | Settings | Local data |
|---|---|---|
| macOS | `~/.config/dwight-dev/` | `~/Library/Application Support/Dwight Dev/` |
| Linux | `$XDG_CONFIG_HOME/dwight-dev/` | `$XDG_DATA_HOME/dwight-dev/` |

The control socket and locks live in a [runtime directory](protocol.md#endpoint), not with settings or data. Release and development builds each have their own.

### Reload settings

Read `config.toml` at startup and again when it changes. Validate the whole change before applying it atomically. On error, keep the previous valid settings and identify the invalid field. With no valid initial policy, disable MCP until corrected.

**Plugin settings:** Merge `[plugins."<plugin-id>".settings]` overrides with the plugin's defaults. Validate each field and pass only that plugin's settings at initialization. Reinitialize affected plugins after a valid change. On disable or revocation, withdraw affected rows and bindings immediately and cancel reads and uncommitted actions. Keep reserved [prefixes](search.md#routing-a-query) exclusive.

### What stays local

**Plugin data:** Install native binaries and manifests under `plugins/<plugin-id>/`. Give each plugin `data/<plugin-id>/` for its own indexes, preferences and other persistent state. The plugin handles atomic updates and recovery. This directory convention does not sandbox [native code](plugins.md#host-requirements) or grant access to other files through Dwight.

**Approvals:** Keep approvals, UI-saved layout preferences, indexes and history outside the dotfile. Bind trust to the reviewed executable and manifest. Separately approve each third-party [command and prefix](plugins.md#command-registration) locally. Reject conflicting assignments. Changing a prefix requires fresh approval. A copied configuration cannot transfer trust, authorize access to ordinary typing or grant access to OS-protected data.

**File Search:** Identify the [platform tools](plugin-file-search.md#system-search-providers) and obtain local approval for the provider and roots before use. On macOS, `fd` lists names and ripgrep reads files only for explicit content searches. Apply exclusions to both. Changing providers requires fresh approval and invalidates pending queries, picker state and cursors. Ordinary palette searches stay local to the core.

**Ranking history:** `history_enabled = false` stops learning and ignores saved [frecency](search.md#learning-from-selections). Saved preferences stay in [`history.sqlite3`](core.md#ranking-history) until you choose **Clear Ranking History** in the menu bar. Clearing erases them from memory and disk, even when learning is disabled. Both disabling and clearing [invalidate pending updates](core.md#learn-save-and-clear) immediately. Calculator and clipboard history are independent.

**Private data:** Enabling [Clipboard History](plugin-clipboard-history.md) makes its setup available; capture still requires local consent. Configure [AI provider credentials](plugin-ai-chat.md) through the desktop settings. Never put tokens, captured text, chat transcripts or snippet bodies in the shared dotfile.

Keep [File Manager](plugin-file-manager.md) selections and pending operations out of configuration. [GIF Picker](plugin-gif-picker.md) favorites, provider approvals and credentials stay local. Syncing settings cannot enable online queries.

### Headless consent

When access depends on [Dwight's OS consent](architecture.md#os-ownership), require a separate local approval for each caller context (`cli` or `mcp`) and data class (`calendar` or `protected_files`). Store it as `headless_consent.<context>.<class>` in local approval state, default `false`. Only the desktop settings flow can grant it. Never read it from `config.toml`. Explain that other software can launch the approved client.

Require mutually [verified peers](protocol.md#local-peer-identity), current OS permission and caller grants. Check scope before discovery, matching, dispatch and delivery, including cached rows, counts and previews. Revocation cancels pending reads and removes affected results immediately. Existing tool, field, calendar and root restrictions still apply. Keep all other uses of Dwight's OS consent unavailable to headless clients until separately specified.

## Example configuration

To disable a plugin while Dwight runs, set `enabled = false` under its table, such as `[plugins."@builtin/app-launcher"]`, and save. Its results disappear immediately. Other plugins stay available.

Use the menu-bar item to change Launch at Login and follow [shortcut setup](ui.md#opening-the-palette) for conflicts. The example includes optional Vim modes and planned MCP settings. Layout cycling needs a second supported layout. [`Mod` resolves per platform](ui.md#opening-the-palette).

```toml
[global]
hotkey = "Cmd+Space"
action_panel_hotkey = "Mod+."
layout_cycle_hotkey = "Mod+L"
vim_navigation = "off"                  # "off", "results" or "modal"
dismiss_on_focus_loss = true
reduced_motion = "system"
history_enabled = true
root_layout = "compact"
theme = "system"

[mcp]
enabled = true
http_enabled = false
allow_ui_control = false
allowed_tools = ["dwight_calculate", "dwight_apps_list", "dwight_search"]
allowed_resources = []
allowed_actions = []
allowed_plugin_commands = []
file_roots = []
calendar_ids = []
denied_capabilities = ["system:power", "fs:trash", "shell:exec"]

[plugins."@builtin/file-search"]
enabled = true

[plugins."@builtin/file-search".settings]
exclude = ["node_modules", ".git", "target", "~/Library"] # macOS example

[plugins."@builtin/file-search".commands.search-files]
default_layout = "preview"
prefix = "fs "

[plugins."@builtin/app-launcher"]
enabled = true                          # Disable to stop discovery and remove app results

[plugins."@builtin/clipboard-history"]
enabled = false

[plugins."@builtin/ai-chat"]
enabled = false
```

## Vim navigation

For compatibility with the earlier Vim setting, accept `false` as `"off"` and `true` as `"results"`. Changing the setting preserves the query and focus. When enabling Modal, derive the mode from [current focus](ui.md#vim-navigation).

## Granting file search to MCP

For example, to allow filename searches only in `~/projects`, add `dwight_file_search` to `allowed_tools` and set `file_roots = ["~/projects"]`. Preview and content search remain off. Empty scope lists grant no access. Identify plugin commands as `plugin_id:command` and actions as `plugin_id:command:action_id`; a tool grant alone cannot authorize an action. A capability in `denied_capabilities` must be removed from that list before an explicit action grant and confirmation can take effect.

## Glossary

**Headless consent**:
Separate local approval for the CLI or MCP to use Dwight's OS consent for a specific data class, including cached results. [Other permission and identity checks](#headless-consent) still apply.

Also used here:

- [OS consent, capability, grant and Clear Ranking History](core.md#glossary).
- [Plugin trust and trigger approval](plugins.md#glossary): stored in local approval state, never in `config.toml`.
- [Caller scope and caller context](protocol.md#glossary).
- [Tool grant](mcp.md#glossary): set in `allowed_tools`.
- [Ranking history, frecency and trigger prefix](search.md#glossary).

## Performance

There is no numeric target for loading or reloading settings. These requirements apply:

- Read and validate settings [off the input path](core.md#keeping-work-off-the-input-path). Opening and typing still meet the [desktop targets](ui.md#performance) during a reload.
- Apply a valid change atomically. On disable or revocation, withdraw affected rows and bindings and cancel reads immediately.

Report startup load time, reload time and plugin reinitialization separately.

## Testing

| Action | Expected result |
|---|---|
| Save a change with one valid and one invalid field | Apply neither. Keep the previous settings and identify the invalid field. |
| Start with no valid policy, then correct the file | MCP stays disabled until the policy is valid. |
| Set `enabled = false` under `[plugins."@builtin/app-launcher"]` and save. Repeat through a test hook. | App results disappear immediately. File Search stays available. |
| Override one plugin setting | Merge it with that plugin's defaults. Only that plugin receives it. |
| Assign one prefix to two commands | Reject the conflict. |
| Change an approved third-party prefix | No text is routed to it until the user approves it again. |
| Copy `config.toml` to another machine | Shortcuts and plugin options carry over. Trust, prefix approval, credentials, online providers and OS access do not. |
| Add `headless_consent.mcp.calendar = true` to `config.toml` | It grants nothing. Only the desktop settings flow can. |
| Grant headless consent to `cli` for `calendar`, then try `mcp` or `protected_files` | Both stay denied. Each caller context and data class needs its own approval. |
| Revoke headless consent during a read | Cancel the read and remove affected rows, counts and previews, including cached ones. |
| Set `history_enabled = false` with learning pending, then set it back to `true` | Pending updates are discarded. Ranking is unpersonalized while disabled. Earlier saved preferences apply again. |
| Choose Clear Ranking History while learning is disabled | Saved preferences are erased. Calculator and clipboard history are unaffected. |
| Change the File Search provider | Require approval before use. Invalidate pending queries, picker state and cursors. |
| Set `vim_navigation` to `false`, then `true` | Accept them as `"off"` and `"results"`. Preserve the query and focus. |
| Switch to `"modal"` with search focused, then with results focused | Derive the mode from [current focus](ui.md#vim-navigation). |
| Follow [Granting file search to MCP](#granting-file-search-to-mcp), then empty `file_roots` | Filename search works only in `~/projects`. With no roots it is denied. Preview and content search stay off throughout. |
| Start a development build beside a release build | Each uses its own settings, data, socket and locks. No release grant carries over. |
