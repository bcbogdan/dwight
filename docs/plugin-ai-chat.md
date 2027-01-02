# AI Chat

[Dwight docs](README.md) · [Plugin SDK](plugins.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Planned · `@builtin/ai-chat`

AI Chat sends messages to a model you choose and streams the reply in the palette. This doc covers setup, what a provider receives, and how to stop, retry or copy a reply.

**Draft a release note.** Open AI Chat, check the selected model and type “Rewrite this for customers:”
followed by `Shift+Enter` and “Fixed a crash when reconnecting a monitor.” Press `Enter` to send.
Ask “Can you make it shorter?” in the same chat, then choose **Copy Response** on the reply you want.

| At a glance | |
|---|---|
| Layout | `list` of turns, with the provider and model above a multiline composer |
| Actions | Send (`Enter`), Stop, Retry, Copy Response, New Chat |
| Setup | Off by default. Choose a local or remote model endpoint. |
| Capabilities | `network:ai` granted per provider, local or remote; `clipboard:write` for Copy Response |
| Retention | Turns stay in memory until the view closes. Credentials stay in the OS credential store. |
| Access | A [desktop-only command](protocol.md#desktop-only-commands) |

## What belongs where

A conversation lasts for one open chat view. Only an explicit **Send** or **Retry** starts generation. Root Search can find the enabled command. It never sends search text to a model.

| Owner | Responsibility |
|---|---|
| `dwight-ui` | Render a `list` of turns with stable IDs. Own the multiline draft, IME, caret, focus, selection and scroll position. Show provider and model above the composer. |
| Rust built-in | Own the in-memory conversation, active generation, cancellation and ordered updates to the assistant turn. Publish turns as `Rows` with stable keys. |
| `dwight-core` | Own the Rust session, private action bindings, provider authorization and desktop confirmation. Inject scoped provider and credential services. |
| OS credential store | Keep provider credentials on the machine. Keep secrets out of the conversation, view data, logs and shared dotfile. |

The built-in uses the [shared view and action model](plugins.md#commands-views-and-host-operations). The palette calls the core in process. Require multiline composer support before offering chat.

Exclude the command, turns, previews and actions from [CLI](cli.md) and [MCP](mcp.md#default-access) discovery, search, resources and invocation.

## Set up and compose

1. **Enable AI Chat** in [desktop settings](configuration.md#settings-and-local-data). It starts off. Select a local or remote endpoint and model, configure any credential and grant `network:ai` for that provider. A local endpoint also requires the scoped grant.
2. **Open the conversation.** The UI enters the `list` layout locally. Read-only `query` returns the chosen destination and an empty conversation. Opening or highlighting a row starts no generation.
3. **Write a message.** `Shift+Enter` inserts a newline. During composition the [IME has priority](ui.md#keyboard-shortcuts), including for `Enter` and `Escape`. Plain Vim keys edit text. Draft changes remain local; they never become search queries.
4. **Press `Enter` to send.** Require a fresh press in the composer. Use `Session::activate` to submit the committed message with the view's Send action. The core [validates](core.md#action-validation-and-errors) the current binding, conversation, destination and submitted input.

### First remote send

Before dispatching the first remote Send, `dwight-core` requests desktop confirmation for the selected provider, model and submitted message. Name the provider and explain that it receives this message and prior turns in this conversation.

Require explicit **Continue**. Focus **Cancel** first; cancelling returns to the composer without contacting the provider. The disclosure cannot override missing authorization. If the provider changes while the dialog is open, discard the pending send.

For the example, the first request includes the two lines the user submitted. The follow-up includes the earlier exchange and the new question.

Never add other chats, search history, clipboard contents, files or contacts automatically. Keep message bodies out of logs, including provider errors and traces.

## Send and read a reply

1. **Start.** The plugin's `run` starts generation through the [injected provider service](plugins.md#typed-host-operations). Bind a fresh `RequestStamp` to this attempt, conversation and assistant turn. At [commit](core.md#commit-at-most-once), recheck the binding, exact message, provider, model, `network:ai` grant, required approval and deadline before sending once. Settle the Send operation on start acknowledgement so **Stop** can run while the reply streams.
2. **Stream.** The plugin appends ordered provider deltas only to the active turn. Check the attempt, conversation, registration and grants before publishing. Start with whole immutable snapshots, sharing unchanged turns. Add incremental UI delivery only if measured copying costs warrant it.
3. **Read.** Wrap reply text and preserve the caret, pinned selection and scroll anchor. Render model output as text. A command, link or tool request in a reply never launches an app, runs a plugin or calls an MCP tool.
4. **Recover a missing update.** Discard stale deltas. If the UI coalesces redraws, read the [current local snapshot](core.md#sessions-and-snapshots) without starting another generation. Deliver every action settlement.
5. **Finish.** Mark the reply complete and restore Send. A completed request cannot append more text. The next explicit submission continues this conversation.

## Stop, retry, copy or start over

Bind Stop to the active generation, New Chat to the conversation and turn actions to their exact displayed content. Leaving the view, closing the session or quitting cancels the active generation even without Stop.

![An active request can update the assistant turn. Stop invalidates the request and preserves the partial reply, even if a late chunk arrives.](images/plugin-chat.svg)

| User action | What Dwight does |
|---|---|
| **Stop** | Invalidate the active attempt immediately and signal cancellation to the provider service. Allow cancellation during another mutation and after grant revocation. Ignore late events even if the provider takes time to acknowledge. |
| **Read an interrupted reply** | Preserve received text and label it [“Stopped · partial reply”](../design/dwight-ui-design.md#62-feature-states). Offer Copy Response and Retry as allowed. If no text arrived, show the interruption or error without inventing a reply. |
| **Retry** | Require a fresh explicit action and check provider access again. Start with a new request stamp even for identical input. Never automatically retry a potentially billable operation. |
| **Copy Response** | Bind `Copy(text)` to the displayed response, excluding status labels. Use an immutable versioned reference for large replies. Recheck the turn, binding and `clipboard:write` at commit and await the [originating desktop's acknowledgement](architecture.md#os-ownership). A denial leaves the text readable. |
| **New Chat** | Cancel any active request, discard the old conversation and draft, and show an empty conversation. No old turn or late event can enter the new one. |
| **Change provider** | Start a fresh conversation. Check the new provider's grant and require the first remote disclosure for that provider before sending. Never forward the previous conversation. |
| **Leave the view or dismiss Dwight** | Cancel outstanding work, drop in-memory turns and transient input, and reject further events for the closed view. Reopening starts empty. |

**Proposed Retry behavior:** Regenerate the latest reply from the conversation through its original user message, excluding the interrupted answer. Keep any unsent draft separate.

Provider adapters and credential-store access remain internal. Define the control and action IDs before shipping the view.

## Availability and recovery

- Check [operation availability](core.md#operation-availability) in the current desktop session. On macOS, Linux and future Windows builds, report missing credential storage for providers that need it. Never fall back to plaintext credentials or silently switch providers.
- On revocation, stop generation, reject further deltas and explain the missing provider permission. On timeout or provider failure, keep any partial text visible and show a safe error. Stop cannot withdraw a message already delivered to a provider.
- If the provider connection drops after Send, report `outcome_unknown` when delivery is uncertain. Preserve any partial reply until the view closes. Never automatically resend.

## Glossary

**Chat provider**:
The local or remote service that receives submitted messages. The **model** is the choice within that service that produces the reply.

**Conversation**:
The exchange in the current chat, available as context for follow-up questions. New Chat, changing providers or leaving the view ends that exchange.

**Draft**:
The unsent text in the composer. It stays local and outside both Root Search and the conversation sent to the model.

**Turn**:
One submitted user message or one assistant reply. Asking “Can you make it shorter?” adds a user turn to the earlier exchange.

**Reply generation**:
One attempt by the model to produce a reply after Send or Retry. Retry starts a new attempt that may incur another charge.

**Partial reply**:
The text received before a reply stopped or was interrupted. Stop keeps that text available to copy but cannot recall a message already delivered to the provider.

Also used here:

- [Request stamp, snapshot, session, commit, confirmation, capability and unknown outcome](core.md#glossary): a request stamp here identifies one reply generation, not a search.
- [Highlight pin](ui.md#glossary): keeps the selected turn in place while a reply streams.
- [Search provider](plugins.md#glossary): a source of matches or answers, unrelated to a chat provider.
- [Desktop-only command](protocol.md#glossary).

## Performance

These are proposed, unmeasured targets. Follow the [benchmark protocol](performance.md#benchmark-protocol).
Use a fake provider with a valid scoped grant, an in-memory test credential, 20 prior 256-byte turns and a 128-byte follow-up. Emit 100 ordered 32-byte deltas at 40 ms intervals.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Send after any disclosure | `dwight-core` receives action → authorized request dispatched to fake provider | < 5 ms |
| Apply one reply delta | Provider service receives ordered delta → current turn updated in memory | < 2 ms |
| Present a streamed update | Provider service receives delta → first presented frame containing that text | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| Stop mid-reply | UI activates Stop → plugin invalidates the active request | < 5 ms |

The streamed update has its own target because timing starts when a delta arrives, not at user input.

Report credential lookup, provider dispatch to first token, generation time and cancellation acknowledgement separately.

Delay the first token by 500 ms. During the delay, stop and start a new chat. Composition must stay responsive; a late first token must produce no visible update.

## Testing

Extend the [shared acceptance tests](core.md#testing) with a recording provider and desktop adapter.

- **First remote send.** Compose the example using an IME, insert a newline and cancel the first remote disclosure. Observe zero provider calls. Continue on a fresh send and observe one request with exactly the submitted text.
- **Skipped redraw.** Skip a render update while deltas arrive. The latest local snapshot contains the entire reply once, in order, with no second generation.
- **Stop and retry.** Stop after three deltas. Copy the partial reply, then retry. Verify a fresh request stamp and no late text from the cancelled stream.
- **Stop and start over.** Stop a stream, start a new chat and deliver an old chunk. The chunk is discarded. No automatic retry or previous message reaches the new chat.
- **Revoked grants.** Revoke `network:ai` mid-reply. Cancellation still works, Retry is denied and no further provider request starts. Revoking only `clipboard:write` blocks Copy Response independently.
- **Isolation.** Switch providers, then dismiss and reopen. No old text appears in either new view, the next request, logs or configuration. A reply containing a command causes no OS or tool call.
