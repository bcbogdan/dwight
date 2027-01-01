# Snippets

The [Snippets spec](../SNIPPETS.md) covers turning reusable templates into plain text. See [Dwight terminology](../../domain.md) for desktop search and [Quicklinks](../quicklinks/domain.md) for templates that produce URLs.

## Language

**Snippet definition**:
A saved name, plain-text body and optional unique keyword. Editing the definition changes future uses.

**Snippet body**:
The reusable text of the definition. Only opted-in names and keywords can appear in desktop Root Search; the body stays private.

**Placeholder**:
A named gap in the body, such as `{name}` in `Hi {name}!`. A body with no placeholders is ready to use without a prompt.

**Field**:
The input for one distinct placeholder name during one use. In `Hi {name}. Is {name} correct?`, a single field supplies both occurrences.

**Expansion**:
The finished plain text for one use, such as `Hi Sam!`. Filling a field changes the expansion while leaving the saved definition intact.
