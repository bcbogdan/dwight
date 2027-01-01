# Hello

[Plugin specs](README.md) · [Plugin terms](hello/domain.md) · Experimental SDK v1 · `example.hello`

Filter three greetings with `HOL`, preview **Hola**, then choose it. The [integration test](../../examples/hello/tests/plugin.rs) plays the role of the host. It checks that calling Rust directly and running an executable return identical data. No desktop session is needed.

```sh
cargo test -p dwight-plugin-hello --locked
```

## From query to action

The [manifest](../../examples/hello/plugin.toml) declares `greet`, defaults to `preview` and lists `list` and `compact` as supported layouts. It requests no permissions and disables MCP exposure. The current [implementation](../../examples/hello/src/lib.rs) always builds a preview view. Layout negotiation belongs to the [proposed SDK](../PLUGINS.md#view-model).

| Intended interaction | What the v1 host and plugin exchange |
|---|---|
| Open the picker | The host supplies `Context` with command `greet`, working directory and arguments. An empty `Query.text` matches Hello, Hola and Bonjour in that order. |
| Type `HOL` | `query` lowercases the filter and checks for a substring in each title. The only row is `es`, with title `Hola`, lazy preview token `es` and action `choose`. A miss returns an empty list. |
| Inspect the row | The host passes the token to `preview`. The plugin looks up the greeting and returns the text `Hola, Dwight!`. Previewing leaves the greeting unchosen. |
| Choose the greeting | `execute` validates `action_id = "choose"` and looks up `item_id = "es"`. The outcome contains data `"Hola"` and one `Toast` effect with message `Hola, Dwight!`. The test inspects the effect; it does not display a toast. |

Hello has no mutable session state. The same stable IDs (`en`, `es`, `fr`) work on each call. The token happens to equal the item ID here; hosts must treat preview tokens as opaque.

## Two ways to call Hello

![The test sends HOL directly to Rust and through the stdio adapter. Both return the Hola row, the same preview and the same action outcome.](../images/plugin-hello.svg)

**In-process:** pass `Context` and the request to the [Plugin trait](../../crates/dwight-sdk/src/lib.rs). The handler returns a typed result directly.

**Native:** the [executable](../../examples/hello/src/main.rs) calls `dwight_sdk::serve(Hello)`. The [stdio adapter](../../crates/dwight-sdk/src/stdio.rs) reads one request at a time. `plugin.version` returns `1`. The other three methods map to the handlers above. For example, the body of a query frame is:

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "plugin.query",
  "params": {
    "context": { "command": "greet", "cwd": ".", "args": null },
    "query": { "text": "HOL" }
  }
}
```

Prefix the UTF-8 body with its byte length as a four-byte big-endian integer. Read the reply the same way and match its `id`. Reserve stdout for frames. The [v1 protocol](../../crates/dwight-protocol/src/plugin.rs) has no `invoke`, host calls or cancellation. [Phase 2](../ROADMAP.md#phase-2-native-plugin-hosting-and-sdk-validation) adds a separate v2 example while retaining this fixture.

The [wire compatibility test](../../examples/hello/tests/plugin.rs) sends fixed JSON with `args` omitted and an unknown optional query field. It checks full query, preview and execution replies against literal examples, including omitted defaults. This catches changes that would otherwise affect both sides of the Rust comparison together.

## Failure cases

- Unknown tokens and items return `unknown greeting`; an unrecognized action returns `unknown action`. The adapter maps handler failures to `-32000`.
- An unknown method (`-32601`) or invalid parameters (`-32602`) leave the process able to answer the next properly framed call. Notifications receive no reply.
- A truncated request or a length above 8 MiB ends the process with an error. Start a fresh process for subsequent calls.

## Performance

Use the [benchmark protocol](../PERFORMANCE.md#benchmark-protocol) on a release build with one already-running Hello process, one outstanding request and the three fixed greetings. These targets include host serialization, transport and handler work. Report process startup and direct Rust calls separately.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Native `HOL` query | Start encoding `plugin.query` to decoding the complete single-row reply, including both pipes | < 1 ms |
| Query, preview and choose | Start encoding the same query to decoding the `plugin.execute` outcome, including a sequential `plugin.preview` of `es` in between | < 3 ms |

Verify the row, preview text and toast on every iteration. Interleave an invalid preview token in a separate recovery run and check that the next valid reply still matches its request ID.

### Local measurement

One headless Linux run at `8ecf343` used `cargo build --release --locked -p dwight-plugin-hello` (Rust 1.97.1, Ubuntu 26.04, x86-64 AMD EPYC-Rome, 15.2 GiB RAM). A Python 3.11 host used `time.monotonic_ns()` around the intervals above. After 100 warm-up cycles, it measured 1,000 cycles, checking all three replies each time.

| Interval | P50 | P95 | Failures |
|---|---|---|---|
| Query | 0.192 ms | 0.342 ms | 0 |
| Query through choose | 0.577 ms | 0.999 ms | 0 |

All 100 recovery pairs returned `-32000` for the missing token followed by the expected `es` preview. These observations cover v1 stdio on this machine only. They exclude startup, the core, desktop rendering and user input.
