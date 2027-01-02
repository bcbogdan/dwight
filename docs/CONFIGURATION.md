# Configuration and local data

[Dwight docs](README.md) · [Glossary](domain.md) · Planned

Use `config.toml` to set shortcuts, plugin options and [MCP policy](MCP.md#default-access). Keep approvals, credentials and personal data local to each machine.

## Settings and local data

| Platform | Settings | Local data |
|---|---|---|
| macOS | `~/.config/dwight/config.toml` | `~/Library/Application Support/Dwight` |
| Linux | `$XDG_CONFIG_HOME/dwight/config.toml` (default `~/.config/dwight/config.toml`) | `$XDG_DATA_HOME/dwight` (default `~/.local/share/dwight`) |
| Windows | `%APPDATA%\dwight\config.toml` | `%LOCALAPPDATA%\Dwight` |

**Reloading:** Validate the whole change before applying it atomically. On error, keep the previous valid settings and identify the invalid field. With no valid initial policy, disable MCP until corrected.

**Local data:** Install native binaries and manifests under `plugins/<plugin-id>/`. Give each plugin `data/<plugin-id>/` for its own indexes, preferences and other persistent state. The plugin handles atomic updates and recovery. This directory convention does not sandbox [native code](PLUGINS.md#host-requirements) or grant access to other files through Dwight.

Keep approvals, UI-saved layout preferences, indexes and history outside the dotfile. Bind trust to the reviewed executable and manifest. Separately approve each third-party [command and prefix](PLUGINS.md#root-search-strategies) locally. Reject conflicting assignments. Changing a prefix requires fresh approval. A copied configuration cannot transfer trust, authorize access to ordinary typing or grant access to OS-protected data.

**File Search:** Identify the [platform tools](plugins/FILE-SEARCH.md#system-search-providers) and obtain local approval for the provider and roots before use. On macOS, `fd` lists names and ripgrep reads files only for explicit content searches. Apply exclusions to both. Changing providers requires fresh approval and invalidates pending queries, picker state and cursors. Ordinary palette searches stay local to the core.

**Runtime socket:** On macOS, resolve the per-user temporary directory via `confstr(_CS_DARWIN_USER_TEMP_DIR)` rather than `$TMPDIR` alone so SSH sessions match LaunchServices' `/var/folders/...` directory instead of falling back to `/tmp`. Enforce macOS's 104-byte `sockaddr_un.sun_path` limit, falling back to `/tmp/dwight-$UID/control.sock` (or `/tmp/dwight-dev-$UID/control.sock` for development builds) with `0700` directory mode and `O_NOFOLLOW` if the `confstr` path would exceed `sun_path`. On Linux, use `$XDG_RUNTIME_DIR/dwight/control.sock` with the same fallback and [ownership checks](PROTOCOL.md#connection-and-initialization).

**Development builds:** Use a sibling `dwight-dev/` runtime directory for `control.sock` and locks (`/tmp/dwight-dev-$UID/control.sock` when falling back), with the same `0700` and `O_NOFOLLOW` checks. Use `~/.config/dwight-dev/` on macOS and `$XDG_CONFIG_HOME/dwight-dev/` on Linux for development settings. Use `~/Library/Application Support/Dwight Dev/` or `$XDG_DATA_HOME/dwight-dev/` for data. Launch development builds explicitly and never import release grants.

**Ranking history:** `history_enabled = false` stops learning and ignores saved [frecency](SEARCH.md#learning-from-selections). The resident accesses [`history.sqlite3`](CORE-DATA-MODEL.md#ranking-history) through a single dedicated SQLite connection/worker (no lingering open readers) so `PRAGMA wal_checkpoint(TRUNCATE)` succeeds without `busy = 1` contention. Choose **Clear Ranking History** in the menu bar to erase preferences from memory and `history.sqlite3`, even when learning is disabled. Both disabling and clearing [invalidate pending updates](CORE-DATA-MODEL.md#learn-save-and-clear) immediately. Calculator and clipboard history are independent.

**Private data:** Enabling [Clipboard History](DESKTOP.md#clipboard-history) makes its setup available; capture still requires local consent. Configure [AI provider credentials](DESKTOP.md#ai-chat) through the desktop settings. Never put tokens, captured text, chat transcripts or snippet bodies in the shared dotfile.

Keep [File Manager](DESKTOP.md#file-manager) selections and pending operations out of configuration. [GIF Picker](DESKTOP.md#gif-picker) favorites, provider approvals and credentials stay local. Syncing settings cannot enable online queries.

**Plugin settings:** Merge `[plugins."<plugin-id>".settings]` overrides with the plugin's defaults. Validate each field and pass only that plugin's settings at initialization. Reinitialize affected plugins after a valid change. On disable or revocation, withdraw affected rows and bindings immediately and cancel reads and uncommitted actions. Keep reserved [prefixes](SEARCH.md#routing-a-query) exclusive.

### Headless consent

When access depends on [Dwight's OS consent](ARCHITECTURE.md#os-ownership), require a separate local approval for each caller context (`cli` or `mcp`) and data class (`calendar` or `protected_files`). Store it as `headless_consent.<context>.<class>` in local approval state, default `false`. Only the desktop settings flow can grant it. Never read it from `config.toml`. Explain that other software can launch the approved client.

Require mutually [verified peers](PROTOCOL.md#local-peer-identity), current OS permission and caller grants. Check scope before discovery, matching, dispatch and delivery, including cached rows, counts and previews. Revocation cancels pending reads and removes affected results immediately. Existing tool, field, calendar and root restrictions still apply. Keep all other uses of Dwight's OS consent unavailable to headless clients until separately specified.

## Example configuration

Read `config.toml` at startup. Test live revocation with a hook and with reload: set `enabled = false` under `[plugins."@builtin/app-launcher"]` and save. Remove app results immediately; keep File Search available.

Use the menu-bar item to change Launch at Login and follow [shortcut setup](PALETTE.md#opening-the-palette) for conflicts. The example includes optional Vim modes and planned MCP settings. Layout cycling needs a second supported layout. [`Mod` resolves per platform](PALETTE.md#opening-the-palette).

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

For compatibility with the earlier Vim setting, accept `false` as `"off"` and `true` as `"results"`. Changing the setting preserves the query and focus. When enabling Modal, derive the mode from [current focus](PALETTE.md#vim-navigation).

## Granting file search to MCP

For example, to allow filename searches only in `~/projects`, add `dwight_file_search` to `allowed_tools` and set `file_roots = ["~/projects"]`. Preview and content search remain off. Empty scope lists grant no access. Identify plugin commands as `plugin_id:command` and actions as `plugin_id:command:action_id`; a tool grant alone cannot authorize an action. A capability in `denied_capabilities` must be removed from that list before an explicit action grant and confirmation can take effect.
