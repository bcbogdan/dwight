# Hello

[Hello](../HELLO.md) is the working SDK v1 example. It illustrates the difference between inspecting a greeting and choosing it without needing the planned [Dwight palette](../../domain.md).

## Language

**Greeting**:
One of three choices: Hello, Hola or Bonjour. The filter `HOL` matches the title `Hola` regardless of letter case.

**Greeting preview**:
The greeting addressed to Dwight, such as `Hola, Dwight!`. Inspecting it leaves the choice open.

**Choose greeting**:
The action that returns the greeting itself, such as `Hola`. The longer `Hola, Dwight!` is the requested notification message, which the example checks without displaying it.
