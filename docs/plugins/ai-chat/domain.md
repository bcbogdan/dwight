# AI Chat

The [AI Chat spec](../AI-CHAT.md) covers asking a model a question and reading its reply in the palette. See [Dwight terminology](../../domain.md) for search providers and request lifetimes.

## Language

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
