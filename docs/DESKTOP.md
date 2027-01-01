# Desktop-only commands

[Dwight docs](README.md) · [Glossary](domain.md) · Planned

The commands on this page initially require the desktop client. Exclude them and their private data from CLI and MCP discovery, search, invocation and `ui.open`.

[File Manager](#file-manager) · [GIF Picker](#gif-picker) · [Clipboard History](#clipboard-history) · [Window Management](#window-management) · [Snippets](#snippets) · [Quicklinks](#quicklinks) · [AI Chat](#ai-chat)

The [desktop adapter](ARCHITECTURE.md#os-ownership) handles window and clipboard access. The [SDK view model](PLUGINS.md#view-model) keeps field input and chat drafts separate from search.

## File Manager

`@builtin/file-manager` · [Plugin spec](plugins/FILE-MANAGER.md)

**Organize a folder.** Open File Manager directly or start with a match in [File Search](SEARCH.md#file-search). Browse parent, current directory and preview in [Miller columns](PALETTE.md#miller). Filter the current directory, mark files and choose a destination in another tab.

Review the exact files and conflicts before a move. Recheck access and file identities before each change. Show which files succeeded, failed or still need verification. Never repeat an uncertain move or substitute permanent deletion for Trash.

## GIF Picker

`@builtin/gif-picker` · [Plugin spec](plugins/GIF-PICKER.md)

**Reuse an animation.** Open the [grid](PALETTE.md#grid), search a local collection offline and copy a GIF. Keep previews still under reduced motion. Offer Paste only for a verified destination and supported format.

Online search requires an explicit provider choice and consent. Root Search never forwards text to the provider. Keep attribution visible and offer only the actions the provider permits. Label links separately from GIF data.

## Clipboard History

`@builtin/clipboard-history` · [Plugin spec](plugins/CLIPBOARD-HISTORY.md)

**Find something copied earlier.** Open Clipboard History, filter local entries by text, and inspect the selected entry in `preview`. `Enter` copies it; the Paste action first verifies the [original destination](PALETTE.md#focus-recovery-and-accessibility). Offer Pin, Unpin, Delete, Pause Capture and Clear All. Confirm clearing pinned entries.

- **Capture:** Off by default. Require separate `clipboard:monitor` consent in the desktop app. Observe plain text only, skip Dwight's own temporary writes and entries marked confidential or transient, and honor app exclusions before storing anything. If the desktop cannot enforce an exclusion, suspend capture and explain why. Warn users that some applications leave sensitive text unmarked.
- **Retention:** Keep a per-session memory buffer of up to 100 entries, including pins, capped at **256 KiB per plain-text entry** and **4 MiB total per session**. Move duplicate text to the front and evict the oldest unpinned items first. Skip an entry if it cannot fit without evicting pins. Pause preserves existing entries. Disabling capture, revoking consent or ending the desktop session clears the buffer, including pins. Do not write contents to disk, logs or Root Search.
- **Access:** Only the dedicated desktop view can search history. Queries push filtering down to the adapter and return metadata/snippet rows; full text is fetched only on preview or Copy/Paste. Copy requires `clipboard:write`; Paste requires `os:paste` and the [clipboard grants](PALETTE.md#focus-recovery-and-accessibility). A desktop that cannot monitor the clipboard can still support explicit Copy.

## Window Management

`@builtin/window-management` · [Plugin spec](plugins/WINDOW-MANAGEMENT.md)

**Arrange the window that was active before Dwight opened.** Search for “Left Half”, “Top Right”, “Center”, “Maximize”, “Next Display” or “Restore”. Show the target app, window and display in the action subtitle. Support halves, quarters and moving between displays from the palette or a user-assigned shortcut.

- **Target:** The desktop adapter records the original window identity without blocking the [first frame](ARCHITECTURE.md#opening-the-palette). Require `os:windows:read` for deferred inspection and `os:windows:manage` to change bounds. Revalidate the same window and display at execution. If either cannot be verified, cancel and ask the user to select a target again.
- **Placement:** Compute bounds in logical coordinates within the display's usable area. Respect minimum sizes, scaling, docks and menu bars. Save the previous bounds only after a successful change. Restore applies to that window and clamps the saved bounds to a remaining display.
- **Availability:** On macOS explain Accessibility consent before requesting it. On Linux probe the window manager or compositor; omit unsupported placements. A refusal leaves the target unchanged and the palette usable. Never move Dwight itself.

## Snippets

`@builtin/snippets` · [Plugin spec](plugins/SNIPPETS.md)

**Insert reusable text.** Create a named snippet with a body and optional keyword. Search names or keywords, then preview the expanded text. For `Hi {name}, thanks for the update!`, prompt for `name` once and substitute every occurrence. Keep field values local to this invocation.

- **Editing:** Support create, edit, duplicate and delete in the dedicated view. Require unique keywords. Treat placeholders as plain text fields; reject malformed templates with a field-level error. Never evaluate code or expand text from global keystrokes.
- **Actions:** `Enter` copies the finished text with `clipboard:write`. Offer Paste with `os:paste` and the [clipboard grants](PALETTE.md#focus-recovery-and-accessibility) only when the target can be verified. Cancelling a prompt leaves the clipboard unchanged.
- **Storage:** Keep definitions in the module's [local data directory](CONFIGURATION.md#settings-and-local-data). Expose only opted-in names and keywords to desktop Root Search. Exclude snippet bodies and field values from ranking history, logs and other clients.

## Quicklinks

`@builtin/quicklinks` · [Plugin spec](plugins/QUICKLINKS.md)

**Open a saved destination with parameters.** Save a title, optional keyword and HTTPS URL template. For example, `issues` can open `https://github.com/bcbogdan/dwight/issues?q={query}`. Select the entry, supply the missing query, inspect the resolved host and URL, then press `Enter` to open it in the default browser. A fixed URL needs no prompt.

- **Resolution:** Validate the template on save. Allow placeholders only in path segments and query values. Encode each supplied value for its position so `a&b` remains one search term. Parse the final URL again and require the original scheme, host and port. Reject embedded credentials, script URLs and shell commands.
- **Actions:** Open requires `os:open`; Copy URL requires `clipboard:write`. Typing, previewing and cancelling never contact the destination. Report browser handoff failures without retrying.
- **Storage:** Keep definitions local. Only opted-in titles and keywords appear in desktop Root Search. Never log resolved URLs or retain prompt values in search history.

## AI Chat

`@builtin/ai-chat` · [Plugin spec](plugins/AI-CHAT.md)

**Ask a question without leaving the palette.** Open a dedicated conversation view. Show the selected provider and model above the composer. `Enter` sends the message, `Shift+Enter` inserts a newline and Stop cancels the active reply. During composition the IME has priority. Offer Copy Response, Retry and New Chat.

- **Setup and scope:** Off by default. Choose a local or remote model endpoint and grant [`network:ai`](PLUGINS.md#typed-host-operations) for that provider. Store credentials in the OS credential store. Before the first remote send, explain that the provider receives the submitted message and prior turns in this conversation. Changing providers starts a fresh conversation.
- **Privacy:** Root Search never sends text to a model. Include only messages submitted in this chat. No automatic clipboard, file, contact or history access. Treat replies as display text; never invoke commands, plugins or MCP tools from model output. Copy requires `clipboard:write`.
- **Streaming:** The core starts generation only on explicit Send or Retry. Bind each stream to its conversation and request ID. Render ordered deltas, mark partial responses on interruption and discard late chunks after Stop, dismissal or New Chat. Never silently retry a billable request. Keep turns in memory until the view closes; omit message bodies and credentials from logs.
