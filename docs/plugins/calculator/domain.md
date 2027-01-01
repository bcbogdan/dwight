# Calculator

The [Calculator spec](../CALCULATOR.md) covers expressions, answers and conversions. See [Dwight terminology](../../domain.md) for how a displayed answer becomes the value copied.

## Language

**Expression**:
The calculation being entered. In `= 32% of 540`, the expression is `32% of 540`; the leading `= ` directs the query to Calculator. In `12 +`, both the number and operator belong to the expression.

**Input guidance**:
A message from Calculator explaining what to enter next. For `12 +`, the message is “Enter a number to add”. A hint has no value to copy.

**Pure calculation**:
A calculation that needs no saved data, network or desktop access. The CLI can evaluate `32% of 540` with Dwight closed.

**Relative percentage**:
A percentage added to or subtracted from the base amount. `120 + 18%` gives `141.6`, while `18% of 120` gives just the increase, `21.6`.

**Displayed value**:
The answer as shown and copied by Copy Result. Rounding applies to the final answer, so `1 / 3` displays `0.333333333333` while `(1 / 3) * 3` gives `1`.

**Full expression**:
The original expression together with its answer. For a numeric answer, Copy Raw Value gives just the number.

**Cached rate**:
A previously obtained exchange rate with a timestamp. An offline conversion can use it and show its age; a missing rate leaves that conversion unavailable.

**Calculator history**:
A private collection of past calculations for review, separate from search preferences and copied text. A breakdown explains a calculation, for example `540 × 0.32 = 172.8`.
