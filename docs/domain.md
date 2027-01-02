# Dwight

Dwight is a keyboard-first desktop command palette. [Dwight docs](README.md) · [Core data model](CORE-DATA-MODEL.md) · [Plugin glossaries](#plugin-glossaries)

## Language

### Commands and plugins

**Resident app**:
The desktop app that keeps running when the palette closes. Its **core** coordinates search, sessions and permissions.
_Avoid_: Daemon

**Plugin**:
A built-in or custom extension that owns commands and their feature data. App Launcher is a plugin; Root Search belongs to the core.

**Linked plugin**:
A built-in that runs inside the resident app. A **native plugin** runs as a supervised executable.

**Host**:
Dwight in its role of running plugins and authorizing services such as clipboard access.

**Command**:
A named task offered by a plugin, such as Calculate.

**Catalog command**:
A task discoverable by name, such as **Search Folders**. [System Commands](plugins/system-commands/domain.md) is the plugin for desktop controls.

**Action**:
A choice on an item or view, such as Copy Result or Clear All. The **primary action** is the choice assigned to Enter.

**Invocation**:
A direct request with arguments, such as a terminal calculation that returns a value without opening the palette.

**Search provider**:
A source of matches or answers.

### Root Search

**Root Search**:
The palette's starting view. [Routing](SEARCH.md#routing-a-query) selects one command by prefix or searches the permitted local catalog.

**Query**:
A read-only request based on committed text and filters. Typing `> volume 40` can find a proposed change without changing the volume.

**Command registry**:
The core's record of [command registrations](PLUGINS.md#root-search-strategies), including ownership, discovery terms, prefixes, actions and required permissions.

**Local search catalog**:
Commands and published items the core can match locally. It contains **Search Files**; filenames stay in File Search.

**Static discovery**:
Finding a command by title, aliases or keywords. A search can find GIF Picker without searching any GIFs.

**Keyword**:
A search term associated with a command or item, such as `follow` for a snippet.

**Trigger prefix**:
A rule reserving the start of the input for one command. In `fs readme`, the literal prefix `fs ` selects File Search.

**Variable prefix**:
A pattern whose value varies between queries. For Calculator, `2+` already matches; `2` alone does not.

**Ranking**:
The order of results. The core ranks catalog matches; a triggered search keeps the command's order.

### Results and identity

**Item**:
Something a command offers, such as a particular Terminal installation or the answer to a calculation.

**Result**:
An item returned for a query. A **row** describes an item the UI can present in a list or grid. An **answer** is a direct result, such as `172.8` for `32% of 540`.

**Item key**:
The owning plugin, command and item ID together. Two commands can each have an item called `terminal` without sharing an identity.
_Avoid_: Row number, display name

**Snapshot**:
A consistent picture at one point in time. A **source snapshot** covers one published collection. A **view snapshot** shows ordered rows, a single answer or a message with no action.

**Target version**:
The state of the underlying resource when observed. An app update can change the installation version while keeping the same item key.

### Palette session

**Session**:
One opening of the palette through dismissal. A desktop login can span many palette sessions.

**View**:
A place in the palette with its own query, results and actions. Its **layout** is how the UI presents that content, for example as a list or beside a preview.

**Request stamp**:
The identity of one query attempt. A replacement gets a fresh stamp even when the text is unchanged.

**Highlight**:
The item currently indicated in the results. A **pin** keeps the highlight on a chosen item across reordering.

**Preview**:
A read-only look at an item. A lazy preview loads when the user pauses on it.

### Acting on a result

**Action selection**:
The user's choice of an action on a particular item or view as displayed.

**Action binding**:
The core's private, immutable record of an offered action and its exact target, version or value. Copy uses the displayed conversion even if rates change.

**Stale selection**:
A choice that is no longer current. Withdrawing an action ends its binding even if an identical row returns.

**Dispatch**:
The handoff of an authorized request to a plugin or service.

**Commit**:
The [point](CORE-DATA-MODEL.md#commit-exactly-once) beyond which cancellation can no longer guarantee that a change was prevented.

**Submission**:
Acceptance of a request by the operating system. A submitted app launch can still fail.

**Completion**:
The eventual result of the work, when observable. Opening an app and gaining focus are separate observations.

**Unknown outcome**:
Uncertainty about whether a change took effect, for example after losing a reply.

**View effect**:
A change to the originating palette view, such as a notice or dismissal.

**Paste target**:
The original window Dwight can identify when the palette opens and verify again before sending input.

**Reveal**:
A request to select an app or file on disk in the system file manager, such as Finder. Open Containing Folder shows the folder without promising to select the entry.

### Access and consent

**Caller scope**:
The commands, actions, resources and fields available to a requester. An MCP agent may see app names and IDs without access to running status or launch.

**Desktop-only command**:
A command reserved for the local palette. Its private data and actions are also outside CLI and MCP discovery and execution.

**Capability**:
A kind of access an operation needs, such as reading file contents or writing to the clipboard. A **grant** is actual permission to use that capability within a given scope.

**Plugin trust**:
Local approval to run a particular native plugin. It is separate from permission to receive searches or use Dwight's services, and native code retains the user's operating system privileges.

**Trigger approval**:
Local permission for one third-party command to receive text after a specific prefix.

**OS consent**:
Permission the operating system gives Dwight to use a protected resource, such as a native calendar.

**Headless consent**:
Separate local approval for the CLI or MCP to use Dwight's OS consent for a specific data class, including cached results. [Other permission and identity checks](CONFIGURATION.md#headless-consent) still apply.

**Confirmation**:
One-time approval of a specific proposed action, its target and arguments. Confirming a request cannot supply a missing grant.

### Ranking history

**Ranking history**:
Local preferences learned from successful, explicit desktop choices of apps and eligible commands. The CLI can use that ordering without changing it; MCP neither uses nor changes it.

**Frecency**:
How often and how recently an item was chosen across queries. Older choices gradually count less.

**Query affinity**:
A learned preference for an item when a particular prefix matches one of its fields. Choosing Terminal for `ter` can favor it for that prefix without retaining the raw query.

**Clear Ranking History**:
Erasure of learned preferences and pending updates. Disabling history pauses learning and personalization while keeping saved preferences. [Calculator](plugins/calculator/domain.md) and [Clipboard History](plugins/clipboard-history/domain.md) have separate records.

## Plugin glossaries

| Area | Terms |
|---|---|
| Finding and opening | [App Launcher](plugins/app-launcher/domain.md) · [File Search](plugins/file-search/domain.md) · [File Manager](plugins/file-manager/domain.md) |
| Answers and schedules | [Calculator](plugins/calculator/domain.md) · [Calendar](plugins/calendar/domain.md) · [AI Chat](plugins/ai-chat/domain.md) |
| Desktop controls | [System Commands](plugins/system-commands/domain.md) · [Window Management](plugins/window-management/domain.md) |
| Picking and reusing content | [Emoji and symbols](plugins/emoji-picker/domain.md) · [GIF Picker](plugins/gif-picker/domain.md) · [Clipboard History](plugins/clipboard-history/domain.md) |
| Templates | [Snippets](plugins/snippets/domain.md) · [Quicklinks](plugins/quicklinks/domain.md) |
| Proposed SDK example | [Hello](plugins/hello/domain.md) |
