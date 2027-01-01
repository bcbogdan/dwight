# Emoji and symbols

The [picker spec](../EMOJI-PICKER.md) covers finding characters and choosing which form to insert or copy. See [Dwight terminology](../../domain.md) for search routing and paste targets.

## Language

**Character**:
The complete text selected in the picker, such as 🚀 or 👍🏽. The **glyph** is how a font draws that text.

**Code point**:
One Unicode value in a character's sequence. 🚀 is `U+1F680`, while 👍🏽 combines `U+1F44D` and the tone modifier `U+1F3FD`.

**Shortcode**:
A text name wrapped in colons, such as `:rocket:`. The space in the Root Search query `: rocket` makes it a search trigger followed by a word.

**Variant**:
An alternative sequence for a character, such as 👍🏽 for 👍. A preferred skin tone applies only to characters with a matching variant, so 🚀 stays unchanged.

**Favorite**:
A character the user explicitly pins for reuse in the picker. Picking a character does not train Root Search ranking.
