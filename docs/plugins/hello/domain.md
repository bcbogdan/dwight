# Hello

[Hello](../HELLO.md) illustrates how a plugin can preview a greeting and then return the user's choice. The proposed SDK checks can run independently of the [Dwight palette](../../domain.md).

## Language

**Greeting**:
One of three choices: Hello, Hola or Bonjour. The filter `HOL` matches the title `Hola` regardless of letter case.

**Greeting preview**:
The greeting addressed to Dwight, such as `Hola, Dwight!`. Inspecting it leaves the choice open.

**Choose greeting**:
The action that returns the greeting itself, such as `Hola`. The longer `Hola, Dwight!` is the requested notification message.
