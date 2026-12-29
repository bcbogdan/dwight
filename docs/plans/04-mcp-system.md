# Phase 4: Expose selected commands through MCP

**Prerequisites:** Headless invocation, typed host operations, action metadata and file scopes from Phases 1–3. Follow the [MCP policy](../../spec.md#33-mcp-server-adapter-dwight-mcp--dwight-mcp) and [configuration defaults](../../spec.md#7-dotfile-friendly-configuration-configtoml).

## Policy and dispatch

1. Start `dwight-mcp` over stdio on explicit launch. Keep HTTP disabled. Use one global MCP policy across adapter clients. State in settings that these controls govern Dwight's exposed tools and resources; native programs retain their OS privileges.
2. Construct the catalog from eligible commands with valid input and output schemas. Intersect enabled plugins, explicit tool grants, capabilities, resource limits and OS consent. Apply denials first. Granting trust to an executable never publishes its commands automatically.
3. Apply the same decision before root provider fan-out, direct calls, resource reads, preview fetches and follow-up actions. Filter counts and metadata too. Recheck when grants change and invalidate affected cursors, results and preview tokens.
4. Validate arguments and resolve an exact target before dispatch. For protected changes, obtain a fresh desktop confirmation bound to caller, operation, arguments and target. Missing UI, cancellation or changed arguments must prevent the operation.
5. Return validated data and typed failures. Keep private content and tool arguments out of diagnostics and personal history. Never retry a mutation after an uncertain result.

## Verification matrix

Use temporary directories, synthetic records and a fake OS bridge that counts invocations.

| Policy | Test | Expected |
|---|---|---|
| Defaults | List tools and search | Calculation, installed app names/IDs and scoped root search only. |
| Filename search for one directory | Request file content or a preview | Both denied; filename results remain available within scope. |
| Preview grant revoked | Reuse a previous preview reference | No content, cached metadata or counts returned. |
| System tool granted, action denied | Request a power operation | Denied before any prompt or host call. |
| Protected operation explicitly eligible | Cancel, lose UI, then separately approve a fresh request | Zero calls for the first two; one for the approval. |

Start with reversible, platform-supported controls such as audio selection. Keep destructive tests on the fake bridge. Gate optional HTTP separately on loopback binding, authentication and origin checks.
