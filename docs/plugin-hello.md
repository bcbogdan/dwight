# Hello

[Dwight docs](README.md) · [Plugin SDK](plugins.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Proposed SDK example · `example.hello`

Hello is a small greeting picker that runs the same plugin in process and over stdio, without a desktop session. Use it to compare linked and native plugins.

Open **Choose Greeting**, type `HOL` and choose **Hola**.

## From query to action

Register `example.hello:greet` with title **Choose Greeting** and action `choose`. No prefix, permissions or MCP exposure. Root Search matches the title locally. Selection opens the list with an empty filter. Test query and choice in both modes; compare [lazy preview](plugins.md#view-model) on selection.

| Intended interaction | What the host and plugin exchange |
|---|---|
| Open the picker | `query` returns `Rows` in order: Hello (`en`), Hola (`es`), Bonjour (`fr`). |
| Type `HOL` | A case-insensitive substring match leaves one row: `es`, title `Hola`, action `choose`. A miss returns empty `Rows`. |
| Inspect the row | `preview` resolves the opaque token `es` to `Hola, Dwight!` without choosing it. |
| Choose the greeting | The core validates the private binding. `run` looks up `es` for `choose` and composes a personalized greeting. Expect data `"Hola"` and one `Toast` with `Hola, Dwight!`. |

Hello keeps no mutable session state. The host supplies only the bound identity for the choice. Hello owns the greeting text and formatting.

## Two ways to call Hello

![Both paths return the Hola row and the same choice and toast. Compare previews on selection.](images/plugin-hello.svg)

**In-process:** pass `Context` and the request to the [`Plugin` handler](plugins.md#commands-views-and-host-operations). The handler returns a typed result directly.

**Native:** after trust approval and [initialization](plugins.md#native-transport-and-example), send `plugin.query` then `plugin.run`, inserting `plugin.preview` on selection. Allow one active request and correlate each reply by ID.

Compare both paths against the expected values above. Two identical replies can still contain the same mistake.

## Glossary

**Greeting**:
One of three choices: Hello, Hola or Bonjour. The filter `HOL` matches the title `Hola` regardless of letter case.

**Greeting preview**:
The greeting addressed to Dwight, such as `Hola, Dwight!`. Inspecting it leaves the choice open.

**Choose greeting**:
Hello looks up the selected greeting (`Hola`) and composes a notification (`Hola, Dwight!`).

Also used here: [Linked plugin and Plugin trust](plugins.md#glossary); [Action binding and Stale selection](core.md#glossary); [Preview](ui.md#glossary).

## Performance

Use the [benchmark protocol](performance.md#benchmark-protocol) on a release build with one already-running Hello process, one outstanding request and the three fixed greetings. These proposed targets include host serialization, transport and handler work. Report process startup and direct Rust calls separately.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Native `HOL` query | Start encoding `plugin.query` to decoding the complete single-row reply, including both pipes | < 1 ms |
| Query, preview and choose | Encode the same query through decoding the `plugin.run` outcome, including `plugin.preview` of `es` in between | < 3 ms |

### Local measurement

Measure the list query and the full interaction with previews separately. Verify the row, preview text and toast on each applicable iteration. Interleave an invalid preview token in a separate recovery run and check that the next valid reply still matches its request ID.

## Testing

Run each case without a desktop session. Cases that name a process, pipe or JSON-RPC code apply to the native path only.

| Action | Expected result |
|---|---|
| Open the picker, type `HOL`, preview and choose `es` on both paths | Each path matches the [expected values](#from-query-to-action), not just the other path. |
| Repeat with an omitted optional field, then with an unknown optional field | Both paths still match the expected values. |
| Send an expired preview token or choose a stale item | `stale_view`. |
| Request an undeclared action | Rejected before dispatch. |
| Cancel a slow query while its handler is active | The reader signals cancellation promptly, no late result appears and the next request can complete. Typed errors and cancellation agree on both paths. |
| Stall a native preview, then type another character | Measure cancellation and queue time against the next query's deadline. Qualify the single request slot only if search remains responsive. |
| Call an unknown method, then send invalid parameters | `-32601`, then `-32602`. The process can still answer the next properly framed call. |
| Send a notification | No reply. |
| Send a truncated request or a length above 8 MiB | The process ends with an error. Start a fresh process for subsequent calls. |
