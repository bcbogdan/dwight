# AI Chat

[Plugin specs](README.md) · Planned · `@builtin/ai-chat` · [Product summary](../DESKTOP.md#ai-chat)

**Draft a release note.** Open AI Chat, check the selected model and type “Rewrite this for customers:”
followed by `Shift+Enter` and “Fixed a crash when reconnecting a monitor.” Press `Enter` to send.
Ask “Can you make it shorter?” in the same chat, then choose **Copy Response** on the reply you want.

## What belongs where

A conversation lasts for one open chat view. Only an explicit **Send** or **Retry** starts generation.
Root Search can find the enabled command. It never sends search text to a model.

| Owner | Responsibility |
|---|---|
| `dwight-ui` | Render a `list` of turns with stable IDs. Own the multiline draft, IME, caret, focus, selection and scroll position. Show provider and model above the composer. |
| Rust built-in | Describe the conversation view and declared actions. Handle submissions and request generation, cancellation or copy through the host. |
| `dwightd` | Own the session, in-memory conversation, active request, provider authorization and ordered updates to the assistant turn. |
| OS credential store | Keep provider credentials on the machine. Keep secrets out of the conversation, view data, logs and shared dotfile. |

The [Phase 5](../ROADMAP.md#phase-5-utilities-and-platform-expansion) built-in links into `dwightd` and emits the exact same declarative `View` and action model as [SDK v2 `Plugin`](../PLUGINS.md#commands-views-and-host-operations) plugins while using internal daemon chat/streaming services for its stateful conversation engine.
The daemon calls its handlers in process. The experimental v1 SDK and native plugin stdio example do not implement chat.
`dwight-ui` uses the planned, independently versioned [client RPC v1](../PROTOCOL.md#connection-and-initialization). Negotiate the multiline composer during `initialize` before offering chat.
Exclude the command, turns, previews and actions from [CLI](../CLI.md) and [MCP](../MCP.md#default-access) discovery, search, resources and invocation.

## Set up and compose

1. **Enable AI Chat** in [desktop settings](../CONFIGURATION.md#settings-and-local-data). It starts off. Select a local or remote endpoint and model, configure any credential and grant `network:ai` for that provider. A local endpoint also requires the scoped grant.
2. **Open the conversation.** Within the desktop session, `dwightd` resolves `list` and calls read-only `query` with `scope = "command"`. The initial snapshot shows the chosen destination and an empty conversation. Opening or highlighting a row starts no generation.
3. **Write a message.** `Shift+Enter` inserts a newline. During composition the [IME has priority](../PALETTE.md#keyboard-shortcuts), including for `Enter` and `Escape`. Plain Vim keys edit text. Draft changes remain local; they never become `session.query` requests.
4. **Press `Enter` to send.** The UI submits the committed message via `action.execute` using a view-level target (`view_generation`). `dwightd` [validates](../PROTOCOL.md#action-validation-and-errors) the session, view, revision, view generation, declared action and control input before calling `execute`. No queued Root Search activation can send a message.

### First remote send

Before the first remote request, name the provider and explain that it receives the submitted message and prior turns in this conversation.
Require explicit **Continue**. Focus **Cancel** first; cancelling returns to the composer without contacting the provider.
The disclosure cannot override missing authorization. If the provider changes while the dialog is open, discard the pending send.

For the example, the first request includes the two lines the user submitted. The follow-up includes the earlier exchange and the new question.
Never add other chats, search history, clipboard contents, files or contacts automatically. Keep message bodies out of logs, including provider errors and traces.

## Send and read a reply

1. **Start.** `execute` requests `StartChat` through [`ctx.host.call`](../PLUGINS.md#typed-host-operations). The daemon rechecks the chosen provider and `network:ai` grant, spawns the generation task owned by the daemon's chat session, and immediately returns an async stream handle (`request_id`) without holding `execute` open for the entire generation duration. Bind that `request_id` to this conversation and assistant turn. Replace Send with **Stop** while streaming.
2. **Stream.** The host applies ordered reply deltas only to that active turn. `dwightd` publishes `view.patch` updates keyed to the current session, view and revision using incremental `append_text` operations keyed by item ID (keeping streaming O(N) instead of O(N²) full-turn upserts). The `StartChat` request ID identifies the generation; the patch sequence orders updates to the whole view.
3. **Read.** Wrap reply text and preserve the caret, pinned selection and scroll anchor. Render model output as text. A command, link or tool request in a reply never launches an app, runs a plugin or calls an MCP tool.
4. **Recover a missing update.** Ignore stale and duplicate patches. On a sequence gap, pause actions and fetch `session.snapshot`. Resume at the next sequence from the replacement snapshot. This [resynchronizes the view](../PROTOCOL.md#session-state-and-streaming) without starting another request.
5. **Finish.** Mark the reply complete and restore Send. A completed request cannot append more text. The next explicit submission continues this conversation.

## Stop, retry, copy or start over

Stop, Retry, Copy Response and New Chat use the same validated `action.execute` path as Send—view-level target (`view_generation`) for `Send`, `Stop` and `New Chat`, and item target (`item_key`, `item_generation`) for turn-specific actions such as `Copy Response`.
On `session.pop`, `session.close` or disconnect, the daemon cleans up a closing chat even if the UI never requested Stop.

![An active request can update the assistant turn. Stop invalidates the request and preserves the partial reply, even if a late chunk arrives.](../images/plugin-chat.svg)

| User action | What Dwight does |
|---|---|
| **Stop** | Invalidate the active stream immediately and request `CancelChat` for that request through the host. Cancellation remains available after grant revocation. Ignore late events even if the provider takes time to acknowledge. |
| **Read an interrupted reply** | Preserve received text and label it [“Stopped · partial reply”](../../design/dwight-ui-design.md#62-later-phases). Offer Copy Response and Retry as allowed. If no text arrived, show the interruption or error without inventing a reply. |
| **Retry** | Require a fresh explicit action and check provider access again. Start a new request with a distinct ID. Never automatically retry a potentially billable operation. |
| **Copy Response** | Resolve the selected turn and generation again. Call `CopyText { text }` with `clipboard:write` and await the [originating desktop's acknowledgement](../ARCHITECTURE.md#os-ownership). Copy the displayed response text, excluding status labels. A denial leaves the text readable. |
| **New Chat** | Cancel any active request, discard the old conversation and draft, and show an empty conversation. No old turn or late event can enter the new one. |
| **Change provider** | Start a fresh conversation. Check the new provider's grant and require the first remote disclosure for that provider before sending. Never forward the previous conversation. |
| **Leave the view or dismiss Dwight** | Cancel outstanding work, drop in-memory turns and transient input, and reject further events for the closed view. Reopening starts empty. |

**Proposed Retry behavior:** Regenerate the latest reply from the conversation through its original user message, excluding the interrupted answer. Keep any unsent draft separate.
Provider adapters, credential-store integration and exact control/action IDs still need a v2 contract.

## Availability and recovery

- Check [operation availability](../ARCHITECTURE.md#operation-availability) in the current desktop session. On macOS, Linux and future Windows builds, report missing credential storage for providers that need it. Never fall back to plaintext credentials or silently switch providers.
- On revocation, stop generation, reject further deltas and explain the missing provider permission. On timeout or provider failure, keep any partial text visible and show a safe error. Stop cannot withdraw a message already delivered to a provider.
- On disconnect, abandon the stream and show reconnect status. If Send may have reached the provider, report `outcome_unknown`. Initialize a fresh session without replaying Send, Retry or Copy Response.

## Performance

Use the [shared targets](../PERFORMANCE.md#latency-and-resource-targets) and [benchmark protocol](../PERFORMANCE.md#benchmark-protocol). Run at least 100 warm samples per case.
Use a fake provider with a valid scoped grant, an in-memory test credential, 20 prior 256-byte turns and a 128-byte follow-up. Emit 100 ordered 32-byte deltas at 40 ms intervals.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Warm local RPC baseline, 1 KiB echo | Client sends request on established connection → client receives reply | < 2 ms |
| Send after any disclosure | `dwightd` receives decoded action → authorized request dispatched to fake provider | < 5 ms |
| Apply one reply delta | Daemon receives ordered delta → current turn patch ready for serialization | < 2 ms |
| Present a streamed update | Daemon receives delta → first presented frame containing that text | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| Stop mid-reply | UI activates Stop → daemon invalidates the active request | < 5 ms |

Report credential lookup, provider dispatch to first token, generation time and cancellation acknowledgement separately.
Delay the first token by 500 ms. During the delay, stop and start a new chat. Composition must stay responsive; a late first token must produce no visible update.

## Acceptance cases

Extend the [shared acceptance tests](../PERFORMANCE.md#acceptance-tests) with a recording provider and desktop bridge.

- Compose the example using an IME, insert a newline and cancel the first remote disclosure. Observe zero provider calls. Continue on a fresh send and observe one request with exactly the submitted text.
- Drop one patch and duplicate another. After snapshot recovery the reply appears once in order, with no second generation.
- Stop after three deltas. Copy the partial reply, then retry. Verify a fresh request ID and no late text from the cancelled stream.
- Revoke `network:ai` mid-reply. Cancellation still works, Retry is denied and no further provider request starts. Revoking only `clipboard:write` blocks Copy Response independently.
- Switch providers, then dismiss and reopen. No old text appears in either new view, the next request, logs or configuration. A reply containing a command causes no OS or tool call.
