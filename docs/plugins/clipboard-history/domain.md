# Clipboard History

The [Clipboard History spec](../CLIPBOARD-HISTORY.md) covers finding text copied earlier in the current desktop login. See [Dwight terminology](../../domain.md) for palette sessions and ranking history.

## Language

**Capture**:
Opt-in monitoring of eligible plain text copied on this desktop, even while the palette is closed. Enabling the plugin alone leaves capture off.

**App exclusion**:
A choice to omit copies from a particular application. Capture pauses if Dwight cannot enforce that exclusion.

**Entry**:
One retained piece of plain text. Copying identical text again brings the same entry to the front, preserving its pin.

**History buffer**:
The temporary collection of entries for one graphical login, separate from the current system clipboard. Closing the palette keeps it; disabling capture, withdrawing consent or ending the desktop session clears it.

**Pin**:
Protection against removal to make room for a newer entry. Pins expire with the buffer.

**Pause Capture**:
A break in collection that leaves existing entries searchable. Copies made during the pause stay out of history after capture resumes.

**Clear All**:
Removal of the entire history buffer, including entries hidden by the current filter and, after confirmation, pins. The system clipboard stays unchanged and capture can continue.
