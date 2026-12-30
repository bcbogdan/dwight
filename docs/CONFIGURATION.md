# Configuration and local data

[Dwight docs](README.md) · Planned

Use `config.toml` to set shortcuts, plugin options and [MCP policy](MCP.md#default-access). Keep approvals, credentials and personal data local to each machine.

## Settings and local data

| Platform | Settings | Local data |
|---|---|---|
| macOS | `~/.config/dwight/config.toml` | `~/Library/Application Support/Dwight` |
| Linux | `$XDG_CONFIG_HOME/dwight/config.toml` (default `~/.config/dwight/config.toml`) | `$XDG_DATA_HOME/dwight` (default `~/.local/share/dwight`) |
| Windows | `%APPDATA%\dwight\config.toml` | `%LOCALAPPDATA%\Dwight` |

**Reloading:** Validate changes before applying them atomically. On invalid reload, keep the previous valid settings and report the field in error. With no valid initial policy, disable MCP until corrected.

**Local data:** Install binaries and manifests under `plugins/<plugin-id>/` and give each plugin a separate `data/<plugin-id>/`. Built-in and custom plugins persist state through host-scoped KV/blob storage (`StoreGet`/`StorePut`/`StoreDelete`) backed by `data/<plugin-id>/` with atomic writes (no general `fs:write` needed); native plugins may also receive their isolated `data/<plugin-id>/` path when needed. Keep approvals, live-query consent, UI-saved layout preferences, indexes and history in local state outside the dotfile. Copying a config file never transfers native plugin trust.

**Ranking history:** `history_enabled = false` stops learning and ignores existing [frecency and query affinity](SEARCH.md#learning-from-selections). Clear Ranking History deletes both from memory and SQLite, including pending updates. This setting is independent of calculator and clipboard history.

**Private data:** Enabling [Clipboard History](DESKTOP.md#clipboard-history) makes its setup available; capture still requires local consent. Configure [AI provider credentials](DESKTOP.md#ai-chat) through the desktop settings. Never put tokens, captured text, chat transcripts or snippet bodies in the shared dotfile.

**Plugin settings:** A manifest may declare `settings_schema` and defaults. Merge overrides from `[plugins."<plugin-id>".settings]`, validate against the schema and send only that plugin's settings during initialization. Reject invalid overrides with field-level diagnostics. Reinitialize affected plugins after a valid settings change.

## Example configuration

Example with the default macOS shortcut. [`Mod` resolves per platform](PALETTE.md#opening-the-palette). The MCP section shows the default grants for an explicitly launched adapter.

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
contact_fields = []
denied_capabilities = ["system:power", "fs:trash", "shell:exec"]

[plugins."@builtin/file-search"]
enabled = true
hotkey = "Mod+Shift+F"

[plugins."@builtin/file-search".settings]
exclude = ["node_modules", ".git", "target"]

[plugins."@builtin/file-search".commands.search-files]
default_layout = "preview"
trigger_prefix = "f "

[plugins."@builtin/contacts"]
enabled = false                         # Any built-in plugin can be turned off cleanly

[plugins."@builtin/clipboard-history"]
enabled = false

[plugins."@builtin/ai-chat"]
enabled = false
```

## Vim navigation

For compatibility with the earlier Vim setting, accept `false` as `"off"` and `true` as `"results"`. Changing the setting preserves the query and focus. When enabling Modal, derive the mode from [current focus](PALETTE.md#vim-navigation).

## Granting file search to MCP

For example, to allow filename searches only in `~/projects`, add `dwight_file_search` to `allowed_tools` and set `file_roots = ["~/projects"]`. Preview and content search remain off. Empty scope lists grant no access. Identify plugin commands as `plugin_id:command` and actions as `plugin_id:command:action_id`; a tool grant alone cannot authorize an action. A capability in `denied_capabilities` must be removed from that list before an explicit action grant and confirmation can take effect.
