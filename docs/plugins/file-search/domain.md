# File Search

The [File Search spec](../FILE-SEARCH.md) covers finding names, reading contents and browsing folders. See [Dwight terminology](../../domain.md) for how matches appear in Root Search.

## Language

### Finding files

**Search root**:
An approved directory that bounds the search, such as `~/projects`. Exclusions narrow that area, and a link inside it cannot extend access beyond it.

**Filename index**:
A searchable collection of names and relative paths under approved roots. The portable index belongs to File Search; the optional system index supplies candidates from a desktop service such as Spotlight.

**Filename search**:
Matching against indexed names and paths without reading file contents. **Search Files** or `fs LayoutEngine` can find `LayoutEngine.rs`.

**Folder search**:
An indexed name search restricted to directories. **Search Folders** finds matching folders across approved roots; browsing opens one directory at a time.

**Content search**:
An explicit search inside permitted files. **Search File Contents** can find `LayoutEngine` in `layout.rs` even when the name gives no clue.

**Traversal**:
Browsing a directory one level at a time. In Miller columns the filter applies to the current directory, while the other columns show its parent and a preview.

### Acting on a match

**Directory entry**:
A particular name in a particular folder and the object it refers to. Replacing a file at the same path makes the old choice stale; two hard links to the same file remain distinct entries.

**Open in File Manager**:
A handoff of one entry to [Dwight's File Manager](../file-manager/domain.md) for organizing files. Reveal selects the entry in the system file manager instead.

**Copy File**:
Putting a file on the clipboard in a format that supports files. Copy Path puts only the path text there.
