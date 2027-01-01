# Window Management

The [Window Management spec](../WINDOW-MANAGEMENT.md) covers positioning a window on one or more displays. See [Dwight terminology](../../domain.md) for the lifetime of a palette session.

## Language

**Target window**:
The exact window active before Dwight took focus. Choosing Left Half or Center changes the placement choice; another editor window with the same title remains a different target.

**Usable area**:
The part of a display available to windows after allowing for the dock, menu bar and other reserved space. Maximize fills this area.

**Bounds**:
A window's position and size in the display's logical coordinates. On a usable area of 1440 × 900, Left Half measures 720 × 900 even on a double-density screen.

**Placement**:
A choice of where the target window should go and how large it should be. A corner tile fills a quarter of the usable area, while Center keeps the window's size if it fits.

**Destination display**:
The specific screen chosen for a move. If that screen disappears after selection, Next Display cannot silently redirect the move to another screen.

**Restore point**:
The bounds of that same window just before its last successful change. Restore can fit them to a remaining display if the original one has since been disconnected.
