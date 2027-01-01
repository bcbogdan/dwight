# File Manager

The [File Manager spec](../FILE-MANAGER.md) covers organizing files across folders and tabs. See [File Search](../file-search/domain.md) for directory entries and [Dwight terminology](../../domain.md) for action selection and confirmation.

## Language

### Choosing sources

**Manager tab**:
An independent place to browse within one File Manager view. For example, one tab can show Downloads while another shows Design.

**Mark**:
An entry chosen for a group operation in one tab and directory. A mark survives filtering the entry out of sight, while Open and Reveal still apply only to the highlighted entry.

**Staged sources**:
The exact files chosen for a copy or move, kept together across tabs until a destination is chosen and the operation is resolved or cleared. Staging leaves both the files and the clipboard untouched.

**Destination**:
The current directory when the user chooses Copy Here or Move Here. A highlighted subfolder becomes the destination only after the user enters it.

### Reviewing changes

**File plan**:
A proposal listing the operation, sources, destinations where applicable and any skipped entries. Changing a destination name creates a new proposal for review.

**Name conflict**:
A proposed destination name that would collide with another entry. If Design already contains `panel.png`, the incoming file can be skipped or given a different name such as `panel-v2.png`.

**Per-entry report**:
The outcome for each source in a batch. If the second copy fails, the first may already be complete and the third still unstarted; a skipped entry was deliberately left out.
