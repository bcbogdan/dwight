# Configuration and local data

[Dwight docs](README.md) · [Glossary](domain.md) · Planned

Use `config.toml` to set shortcuts, plugin options and [MCP policy](MCP.md#default-access). Keep approvals, credentials and personal data local to each machine.

## Settings and local data

| Platform | Settings | Local data |
|---|---|---|
| macOS | `~/.config/dwight/config.toml` | `~/Library/Application Support/Dwight` |
| Linux | `$XDG_CONFIG_HOME/dwight/config.toml` (default `~/.config/dwight/config.toml`) | `$XDG_DATA_HOME/dwight` (default `~/.local/share/dwight`) |
| Windows | `%APPDATA%\dwight\config.toml` | `%LOCALAPPDATA%\Dwight` |

**Reloading:** Validate changes before applying them atomically. On invalid reload, keep the previous valid settings and report the field in error. With no valid initial policy, disable MCP until corrected.

**Local data:** Install native binaries and manifests under `plugins/<plugin-id>/`. Host storage (`StoreGet`/`StorePut`/`StoreDelete`) scopes atomic writes to `data/<plugin-id>/` without a general `fs:write` grant. This directory convention does not isolate native code from the user's other files. See [native plugin trust](PLUGINS.md#host-requirements).

Keep approvals, UI-saved layout preferences, indexes and history outside the dotfile. Bind approval to the reviewed executable and manifest. Approve a third-party [trigger](PLUGINS.md#root-search-strategies) locally for the effective command and prefix. Reject conflicting assignments. A copied configuration cannot transfer trust, authorize access to ordinary typing or grant access to OS-protected data.

**File Search:** `backend = "portable"` uses a [plugin-owned filename cache](plugins/FILE-SEARCH.md#persistent-filename-index). `backend = "system"` requests a [qualified desktop index](plugins/FILE-SEARCH.md#existing-os-indexes) instead. Switching to a system service requires local approval before sending terms. Changing the backend cancels searches and invalidates cursors. Neither backend receives ordinary palette searches.

**Development builds:** Use a sibling `dwight-dev/` runtime directory for `control.sock` and locks (`/tmp/dwight-dev-$UID/` for the fallback), with the [same ownership checks](PROTOCOL.md#connection-and-initialization). Use `~/.config/dwight-dev/` on macOS and `$XDG_CONFIG_HOME/dwight-dev/` on Linux for development settings. Use `~/Library/Application Support/Dwight Dev/` or `$XDG_DATA_HOME/dwight-dev/` for data. Launch development builds explicitly and never import release grants.

**Ranking history:** `history_enabled = false` stops learning and ignores existing [frecency and query affinity](SEARCH.md#learning-from-selections). From Phase 1a, choose **Clear Ranking History** in the menu bar to clear memory, pending updates and [`history.sqlite3`](CORE-DATA-MODEL.md#ranking-history) in the local data directory. This also works when learning is disabled. Calculator and clipboard history are independent.

**Private data:** Enabling [Clipboard History](DESKTOP.md#clipboard-history) makes its setup available; capture still requires local consent. Configure [AI provider credentials](DESKTOP.md#ai-chat) through the desktop settings. Never put tokens, captured text, chat transcripts or snippet bodies in the shared dotfile.

Keep [File Manager](DESKTOP.md#file-manager) selections and pending operations out of configuration. [GIF Picker](DESKTOP.md#gif-picker) favorites, provider approvals and credentials stay local. Syncing settings cannot enable online queries.

**Plugin settings:** A manifest may declare `settings_schema` and defaults. Merge overrides from `[plugins."<plugin-id>".settings]`, validate against the schema and send only that plugin's settings during initialization. Reject invalid overrides with field-level diagnostics. Reinitialize affected plugins after a valid settings change.

### Headless consent

When access depends on [Dwight's OS consent](ARCHITECTURE.md#os-ownership), require a separate local approval for each caller context (`cli` or `mcp`) and data class (`calendar` or `protected_files`). Store it as `headless_consent.<context>.<class>` in local approval state, default `false`. Only the desktop settings flow can grant it. Never read it from `config.toml`. Explain that other software can launch the approved client.

Check this grant before discovery, lookup and delivery, including cached rows, counts and previews. Revocation cancels pending reads and removes affected results immediately. Existing tool, field, calendar and root restrictions still apply. Keep all other uses of Dwight's OS consent unavailable to headless clients until separately specified.

## Example configuration

Phase 1a reads `config.toml` at startup. Use the menu-bar item to change Launch at Login and follow [shortcut setup](PALETTE.md#opening-the-palette) for conflicts. The example spans later phases: the Action Panel and optional Vim modes start in 1b, layout cycling needs a second supported layout, and MCP starts in Phase 4. [`Mod` resolves per platform](PALETTE.md#opening-the-palette).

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
hotkey = "Mod+Shift+F"

[plugins."@builtin/file-search".settings]
backend = "portable"
exclude = ["node_modules", ".git", "target"]

[plugins."@builtin/file-search".commands.search-files]
default_layout = "preview"
trigger_prefix = "fs "

[plugins."@builtin/app-launcher"]
enabled = true                          # Disable to stop discovery and remove app results

[plugins."@builtin/clipboard-history"]
enabled = false

[plugins."@builtin/ai-chat"]
enabled = false
```

## Vim navigation

For compatibility with the earlier Vim setting, accept `false` as `"off"` and `true` as `"results"`. Changing the setting preserves the query and focus. When enabling Modal, derive the mode from [current focus](PALETTE.md#vim-navigation).

## Granting file search to MCP

For example, to allow filename searches only in `~/projects`, add `dwight_file_search` to `allowed_tools` and set `file_roots = ["~/projects"]`. Preview and content search remain off. Empty scope lists grant no access. Identify plugin commands as `plugin_id:command` and actions as `plugin_id:command:action_id`; a tool grant alone cannot authorize an action. A capability in `denied_capabilities` must be removed from that list before an explicit action grant and confirmation can take effect.
