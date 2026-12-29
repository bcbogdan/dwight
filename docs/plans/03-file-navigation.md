# Phase 3: Search files and navigate without losing context

**Prerequisites:** Phase 1 session identity and Phase 2 feature negotiation, cancellation and scoped host calls. See [File Search](../../spec.md#52-file-search-pluginsfile-search--builtinfile-search) and [layout resolution](../../spec.md#43-plugin-controlled-layout-resolution).

## Data path

1. Define permitted roots and exclusions. Merge Spotlight metadata with an ignore-aware background walk. Deduplicate results, reconcile filesystem events and schedule a rescan after watcher overflow. Apply scope checks to resolved paths before indexing, previewing or opening.
2. Keep filename search on the local index. Require `fs:read` for content search and previews. Search file contents on demand with bounded workers and cancellation. Return the matching line and highlight location. A revoked root immediately loses its rows, cursors and cached previews.
3. Bind directory cursors to caller scope, query, sort order and directory generation. Restart invalidated paging while preserving the nearest valid selection. Test insertions, removals and renames between page requests.

## Interaction

`f ` selects File Search. In `preview`, show results beside the selected item's content. With results focused, right arrow on a folder enters `miller`; left arrow returns to its parent. With input focused, arrows move the caret. Preserve the active filter, draft and selected key when switching layouts.

Resolve layout before querying. Each transition issues a new activation. For Miller, request parent context and current rows together. Apply buffered text once to the destination and refuse old updates. A committed file-type filter increments the revision and invalidates previous pages.

After a 25 ms dwell, fetch lazy content. Match each chunk to the selection, request and revision. Cancel obsolete work. Bound decoding and show metadata for unsupported media or content over the configured limit. Keep file operations separate from preview reads; recheck targets and permissions before rename or trash.

## Evidence required before SDK review

- [ ] Benchmark 100,000 indexed paths and 64 KiB local text previews. Include dwell in the 75 ms P95 target.
- [ ] Change selection while a preview is delayed, drop a chunk, delete a file and revoke a directory. Stale content never replaces the active preview.
- [ ] Switch layouts mid-query. Restore the selected key on return and verify a single filter update per commit.
- [ ] Run the filter in a separately built native plugin and a built-in. Verify older clients receive a usable fallback.

Only review SDK stability after these paths work. Leave unexercised controls and media extensions experimental.
