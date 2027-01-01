# System Commands

The [System Commands spec](../SYSTEM-COMMANDS.md) covers changes to desktop settings, devices and power state. See [Dwight terminology](../../domain.md) for permissions and confirmation.

## Language

**Proposed setting**:
The specific target and change shown before the user acts. For `> volume 40`, the proposal includes both the output device and the requested level; the current level can still be different.

**Hub**:
A view grouping related controls or devices, such as Audio Mixer or Power Menu. Opening Power Menu leaves the machine's power state unchanged.

**Audio direction**:
The role of a selected device as an input or output. Switching playback to a headset leaves the choice of microphone separate.

**Audio Mixer**:
The hub for changing individual apps' volume on supported desktops. Turning down a music player there leaves the master level alone.

**Paired device**:
A device the desktop already knows how to connect to over Bluetooth. Enabling Bluetooth, pairing a device and connecting to a paired device are separate steps.

**Empty Trash**:
Removal of items already in the specified Trash. [File Manager](../file-manager/domain.md) offers a different operation, Move to Trash, which puts selected entries there.
