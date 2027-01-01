# Hello

[Plugin specs](README.md) · [Plugin terms](hello/domain.md) · Proposed SDK example · `example.hello`

Open **Choose Greeting**, filter three greetings with `HOL`, preview **Hola**, then choose it. The example tests whether the same plugin returns identical results when called directly and over stdio. A test host can compare both paths without a desktop session.

## From query to action

Register `greet` as a view command with the title **Choose Greeting**, no trigger, no permissions and no MCP exposure. Root Search matches its title locally. Only selecting the command opens the greeting list. Start with `list` in [Phase 2](../ROADMAP.md#phase-2-native-plugin-hosting-and-sdk-validation) and add a [lazy preview](../PLUGINS.md#view-model) in Phase 3.

| Intended interaction | What the host and plugin exchange |
|---|---|
| Open the picker | The host supplies `Context` for `greet` and a query with `scope = "command"`. Empty text matches Hello, Hola and Bonjour in that order. |
| Type `HOL` | `query` lowercases the filter and checks for a substring in each title. The only row is `es`, with title `Hola`, lazy preview token `es` and action `choose`. A miss returns an empty list. |
| Inspect the row | The host passes the token to `preview`. The plugin looks up the greeting and returns the text `Hola, Dwight!`. Previewing leaves the greeting unchosen. |
| Choose the greeting | The core validates the action binding. `execute` resolves `action_id = "choose"` and `item_id = "es"`. The outcome contains data `"Hola"` and one `Toast` effect with message `Hola, Dwight!`. |

Hello has no mutable session state. The same stable IDs (`en`, `es`, `fr`) work on each call. The token happens to equal the item ID here; hosts must treat preview tokens as opaque.

## Two ways to call Hello

![The test sends HOL directly to Rust and through the stdio adapter. Both return the Hola row, the same preview and the same action outcome.](../images/plugin-hello.svg)

**In-process:** pass `Context` and the request to the [`Plugin` handler](../PLUGINS.md#commands-views-and-host-operations). The handler returns a typed result directly.

**Native:** after trust approval and [initialization](../PLUGINS.md#native-transport-and-example), the host sends `plugin.query`, `plugin.preview` and `plugin.execute` as separate requests. The SDK maps each request to the same handler used in process. Correlate replies by request ID.

Compare both paths against the expected values above. Two identical replies can still contain the same mistake. Repeat with an omitted optional field and an unknown optional field.

## Failure cases

- Reject an expired preview token or stale item with `stale_view`. Reject undeclared actions before dispatch.
- An unknown method (`-32601`) or invalid parameters (`-32602`) leave the process able to answer the next properly framed call. Notifications receive no reply.
- A truncated request or a length above 8 MiB ends the process with an error. Start a fresh process for subsequent calls.

## Performance

Use the [benchmark protocol](../PERFORMANCE.md#benchmark-protocol) on a release build with one already-running Hello process, one outstanding request and the three fixed greetings. These targets include host serialization, transport and handler work. Report process startup and direct Rust calls separately.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Native `HOL` query | Start encoding `plugin.query` to decoding the complete single-row reply, including both pipes | < 1 ms |
| Query, preview and choose | Start encoding the same query to decoding the `plugin.execute` outcome, including a sequential `plugin.preview` of `es` in between | < 3 ms |

### Local measurement

Measure the list query in Phase 2 and the full interaction once previews are available. Verify the row, preview text and toast on each applicable iteration. Interleave an invalid preview token in a separate recovery run and check that the next valid reply still matches its request ID.
