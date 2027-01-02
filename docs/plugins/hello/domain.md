# Hello

[Hello](../HELLO.md) tests the same greeting picker in process and over stdio, independently of the [Dwight palette](../../domain.md).

## Language

**Greeting**:
One of three choices: Hello, Hola or Bonjour. The filter `HOL` matches the title `Hola` regardless of letter case.

**Greeting preview**:
From Phase 3, the greeting addressed to Dwight, such as `Hola, Dwight!`. Inspecting it leaves the choice open.

**Choose greeting**:
Hello looks up the selected greeting (`Hola`) and composes a notification (`Hola, Dwight!`).
