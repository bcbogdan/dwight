# Dwight

Dwight is a keyboard-first desktop command palette. These terms describe the planned product in the [Dwight docs](README.md); the [core data model](CORE-DATA-MODEL.md) shows how a result stays tied to the action the user chose.

## Language

### Commands and plugins

**Resident app**:
The desktop app that stays running when the palette closes. Its **core** coordinates search, commands, interactive sessions and permissions.
_Avoid_: Daemon

**Plugin**:
A built-in or custom extension that owns one or more commands. App Launcher is a plugin; Root Search belongs to the core.

**Linked plugin**:
A built-in Rust plugin that the resident app registers with the core and calls in the same process. A custom native plugin runs in a separate process.

**Host**:
Dwight in its role of running plugins and deciding which requests it can carry out for them. A plugin can ask the host to copy an answer, for example.

**Command**:
A named task a plugin offers through a view, a direct invocation or both. Calculate is a command.

**Catalog command**:
A discoverable task in the core index, such as **Search Folders**. This applies to every plugin; [System Commands](plugins/system-commands/domain.md) is the particular plugin for desktop controls.

**Action**:
A specific choice within a command, such as Copy Result on a calculation or Clear All on a whole view. The primary action is the first choice assigned to an item; other choices may appear in the Action Panel.

**Invocation**:
A request to run a command directly with supplied arguments. For example, a terminal calculation returns the value without opening a view or choosing Copy Result.

**Search provider**:
A source of matches or answers for a search. A plugin can supply results through several commands, each with its own search rules.

### Root Search

**Root Search**:
The palette's starting view. Each edit either selects a single command through a trigger or searches the core catalog.

**Query**:
A read-only request for matches or an answer based on committed text and filters. Typing `> volume 40` can find a proposed change without changing the volume.

**Command registry**:
The core's record of which plugin owns each command and which prefixes, if any, select it.

**Local search catalog**:
The core's searchable collection of enabled commands and items that plugins have published for local matching. It contains **Search Files**, while the filenames stay in File Search.

**Static discovery**:
Finding a command by its title, aliases or keywords. A search can find GIF Picker without searching any GIFs.

**Keyword**:
A search term associated with a command or item. A saved keyword such as `follow` can find a snippet in Dwight without expanding it as the user types.

**Search strategy**:
Where matching happens for a command's items beyond static discovery. Each command can have its own [strategy](PLUGINS.md#root-search-strategies).

**Catalog**:
The strategy in which the core matches items published ahead of time. For example, the core finds Terminal for `term` without sending the text to App Launcher.

**Triggered**:
The strategy in which a matching prefix selects one command to answer the query. A command without a trigger can still be opened by selecting its catalog entry.

**Trigger prefix**:
An optional rule registered with a command that matches the start of the input. A literal shortcut such as `fs ` takes priority and is removed before dispatch. In `fs readme`, only File Search can receive `readme`.

**Variable prefix**:
A prefix with a value that varies between queries. A leading number followed by `+`, `-`, `*` or `/` selects Calculator. The plugin receives the entire expression, including the prefix. `2+` already matches; `2` alone does not.

**Ranking**:
The order of results within a search. The core ranks local matches; a triggered search keeps its command's ordering.

**Local completion**:
The point when the selected local search (catalog or Calculator) finishes or expires. Other commands cannot contribute more rows to that search.

### Results and identity

**Item**:
Something a command offers, such as a particular Terminal installation or the answer to a calculation.

**Result**:
An item returned for a particular query, usually shown as a row or tile. A **hero** is the prominent result reserved for a direct answer, such as `172.8` for `32% of 540`.

**Item key**:
The stable identity of an item within Dwight: the owning plugin and command together with the item's own ID. Two commands can each have an item called `terminal` without sharing an identity.
_Avoid_: Row number, display name

**Snapshot**:
A consistent picture of something at one point in time, such as a catalog or the current view. A complete snapshot of the view can still show that a provider is searching.

**Generation**:
One version of a particular set of data or of what an action would do. A catalog generation identifies a published collection; an item or view generation distinguishes changes to the actions, their targets, values or required inputs.

**Target version**:
The state of the underlying resource that the plugin observed. An app update can leave the item key unchanged while changing the installation version and therefore the item's generation.

### Palette session

**Session**:
One opening of the palette through dismissal. A desktop login can span many palette sessions.

**View**:
A place in the palette with its own query, results and actions. Its **layout** is how that content appears, for example as a list or beside a preview.

**View activation**:
One visit to a view in a session. Returning to a saved view, refreshing it or switching layouts starts a fresh activation even if the text is unchanged.

**Revision**:
One committed query state within an activation. Typing another letter advances the revision; a catalog refresh can change generations while the revision stays the same.

**Highlight**:
The item currently indicated in the results. Moving the highlight can pin it to an item across reordering while keyboard focus stays in the search field.

**Preview**:
A read-only look at an item before choosing an action. A lazy preview is requested only when the user pauses on that item.

**Pending Enter**:
An Enter press held briefly while Root Search is still running and has no current results. At local completion, only the top visible item can run, and only for an eligible app launch or Calculator copy.

### Acting on a result

**Action selection**:
The user's choice of an action on a particular item or view as displayed at that moment. It identifies the choice even if the results reorder.

**Action binding**:
The immutable record the core keeps of what the offered action means, including the exact target, version or value where applicable. A selection refers to this record; for example, Copy uses the reviewed currency conversion even if exchange rates have since changed.

**Stale selection**:
A choice whose view, revision or binding is no longer current. If the chosen app disappears, the row that takes its place cannot inherit the launch.

**Dispatch**:
The handoff of an authorized request to the plugin or service responsible for it. A launch can still fail before it reaches the operating system.

**Commit**:
The point beyond which cancellation can no longer guarantee that a change was prevented. A queued desktop action can still be cancelled before that point.

**Submission**:
Acceptance of a request by the operating system. For a launch, submission is enough to dismiss the palette even while the app is starting.

**Completion**:
The eventual result of the work, when observable. A submitted launch may later succeed or fail, and whether the app gained focus is a separate observation.

**Unknown outcome**:
Uncertainty about whether a change took effect, for example after losing a reply. Repeating the request could perform the same action twice.

**View effect**:
A change requested for the originating palette view, such as a notice or dismissal. A completed action can outlive that view without affecting a later session.

**Paste target**:
The original window Dwight can identify when the palette opens and verify again before sending input. Copy only writes the clipboard; Paste also depends on this destination.

**Reveal**:
A request to select an app or file on disk in the system file manager, such as Finder. Open Containing Folder shows the folder without promising to select the entry.

### Access and consent

**Caller scope**:
The commands, actions, resources and individual fields available to a particular requester. For example, an agent using MCP may see app names and IDs without access to running status or launch.

**Desktop-only command**:
A command reserved for the local palette. Its private data and actions are also outside CLI and MCP discovery and execution.

**Capability**:
A kind of access an operation needs, such as reading file contents or writing to the clipboard. A **grant** is actual permission to use that capability within a given scope.

**Plugin trust**:
Local approval to run a particular native plugin. It is separate from permission to receive searches or use Dwight's services, and native code retains the user's operating system privileges.

**Trigger approval**:
Local permission for one third-party command to receive text after its registered prefix. Ordinary search text always stays in the core.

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
Erasure of learned preferences and pending updates. Disabling history pauses learning and personalization while keeping saved preferences; [Calculator](plugins/calculator/domain.md) and [Clipboard History](plugins/clipboard-history/domain.md) have separate records.

## Plugin glossaries

| Area | Terms |
|---|---|
| Finding and opening | [App Launcher](plugins/app-launcher/domain.md) · [File Search](plugins/file-search/domain.md) · [File Manager](plugins/file-manager/domain.md) |
| Answers and schedules | [Calculator](plugins/calculator/domain.md) · [Calendar](plugins/calendar/domain.md) · [AI Chat](plugins/ai-chat/domain.md) |
| Desktop controls | [System Commands](plugins/system-commands/domain.md) · [Window Management](plugins/window-management/domain.md) |
| Picking and reusing content | [Emoji and symbols](plugins/emoji-picker/domain.md) · [GIF Picker](plugins/gif-picker/domain.md) · [Clipboard History](plugins/clipboard-history/domain.md) |
| Templates | [Snippets](plugins/snippets/domain.md) · [Quicklinks](plugins/quicklinks/domain.md) |
| Proposed SDK example | [Hello](plugins/hello/domain.md) |
