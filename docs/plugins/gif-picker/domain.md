# GIF Picker

The [GIF Picker spec](../GIF-PICKER.md) covers finding and sharing GIFs from local files or an approved online source. See [Dwight terminology](../../domain.md) for desktop access and paste targets.

## Language

### Sources

**Local collection**:
The GIF files in a folder the user has chosen. Searching `wave` matches filenames there without contacting a service.

**GIF provider**:
An approved online service that supplies search results and media. Its terms determine the credit shown beside results and which sharing options are available.

**Search Online**:
The explicit request to send a search term to the selected GIF provider. Choosing Online and typing `wave` only prepares the request.

**Favorite**:
A saved reference to a GIF at its source. An online favorite can appear by name offline, but loading the animation still requires access to the provider.

### Forms of a GIF

**Poster**:
The still image shown on a tile. Quick Preview can play the selected animation or keep it still under reduced motion.

**Original**:
The full GIF that Copy GIF or Paste GIF transfers unchanged. The receiving app decides whether to animate it.

**Share link**:
A permanent HTTPS address the provider allows the user to share. Copy Link puts that address on the clipboard, separately from the GIF itself.
