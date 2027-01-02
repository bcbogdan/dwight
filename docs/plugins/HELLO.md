# Hello

[Plugin specs](README.md) · [Plugin terms](hello/domain.md) · Proposed SDK example · `example.hello`

Open **Choose Greeting**, type `HOL` and choose **Hola**. Compare the same plugin in process and over stdio without a desktop session.

## From query to action

Register `example.hello:greet` with title **Choose Greeting** and action `choose`. No prefix, permissions or MCP exposure. Root Search matches the title locally. Selection opens the list with an empty filter. Test query and choice in both modes; compare [lazy preview](../PLUGINS.md#view-model) on selection.

| Intended interaction | What the host and plugin exchange |
|---|---|
| Open the picker | `query` returns `Rows` in order: Hello (`en`), Hola (`es`), Bonjour (`fr`). |
| Type `HOL` | A case-insensitive substring match leaves one row: `es`, title `Hola`, action `choose`. A miss returns empty `Rows`. |
| Inspect the row | `preview` resolves the opaque token `es` to `Hola, Dwight!` without choosing it. |
| Choose the greeting | The core validates the private binding. `run` looks up `es` for `choose` and composes a personalized greeting. Expect data `"Hola"` and one `Toast` with `Hola, Dwight!`. |

Hello keeps no mutable session state. The host supplies only the bound identity for the choice. Hello owns the greeting text and formatting.

## Two ways to call Hello

![Both paths return the Hola row and the same choice and toast. Compare previews on selection.](../images/plugin-hello.svg)

**In-process:** pass `Context` and the request to the [`Plugin` handler](../PLUGINS.md#commands-views-and-host-operations). The handler returns a typed result directly.

**Native:** after trust approval and [initialization](../PLUGINS.md#native-transport-and-example), send `plugin.query` then `plugin.run`, inserting `plugin.preview` on selection. Allow one active request and correlate each reply by ID.

Compare both paths against the expected values above. Two identical replies can still contain the same mistake. Repeat with an omitted optional field and an unknown optional field.

## Failure cases

- Reject an expired preview token or stale item with `stale_view`. Reject undeclared actions before dispatch.
- Cancel a slow query while its handler is active. Check that the reader signals cancellation promptly, no late result appears and the next request can complete. Compare typed errors and cancellation on both paths.
- Stall a native preview, then type another character. Measure cancellation and queue time against the next query's deadline. Qualify the single request slot only if search remains responsive.
- An unknown method (`-32601`) or invalid parameters (`-32602`) leave the process able to answer the next properly framed call. Notifications receive no reply.
- A truncated request or a length above 8 MiB ends the process with an error. Start a fresh process for subsequent calls.

## Performance

Use the [benchmark protocol](../PERFORMANCE.md#benchmark-protocol) on a release build with one already-running Hello process, one outstanding request and the three fixed greetings. These targets include host serialization, transport and handler work. Report process startup and direct Rust calls separately.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Native `HOL` query | Start encoding `plugin.query` to decoding the complete single-row reply, including both pipes | < 1 ms |
| Query, preview and choose | Encode the same query through decoding the `plugin.run` outcome, including `plugin.preview` of `es` in between | < 3 ms |

### Local measurement

Measure the list query and the full interaction with previews separately. Verify the row, preview text and toast on each applicable iteration. Interleave an invalid preview token in a separate recovery run and check that the next valid reply still matches its request ID.
