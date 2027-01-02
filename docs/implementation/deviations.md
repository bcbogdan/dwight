# Deviations from the plan

[Dwight docs](../README.md) · [Implementation stack](core-ui-app-launcher.md)

What was built differently from the specs as they stood when implementation started, at commit `683247c`, and why. Each task adds its own section, in task order. **Gaps filled** lists rules the specs left open that later tasks or stored data depend on.

## LAUNCH-01

No deviations.

**Gaps filled**

- **ID grammar.** [Command and action IDs](../cli.md#command-and-action-ids) fixed the separators but not the characters, case or length. Names are lowercase ASCII words joined by hyphens, and a plugin ID is `@builtin/name`, `@core/name` or dotted. Grants and ranking history store these IDs, so the grammar can be relaxed later but not narrowed.

## LAUNCH-05

### `InstallVersion` is a digest

- **Spec:** [macOS catalog](../plugin-app-launcher.md#macos-catalog) said to “store the resolved canonical target, observed file identity and bundle version in `InstallVersion`”.
- **Built:** `InstallVersion` holds a 32-byte digest of those three values. The adapter derives it again to check a launch.
- **Why:** The version travels through the plugin and the core, while [the core spec](../core.md#what-the-core-owns) keeps native locators inside the adapters. Storing the target in it would break that rule.
- **Affects:** LAUNCH-10 computes the digest and LAUNCH-12 compares it. Neither can read a path back from it. It is never saved.

### Commands declare no title yet

- **Spec:** [Command registration](../plugins.md#command-registration) groups a name, title, aliases, prefix and more in each registration.
- **Built:** A command declares its name, capabilities and actions.
- **Why:** App Launcher's only command is a publisher whose title must not be searchable, so nothing in this stack would read one.
- **Affects:** The first searchable command adds the title, along with its alias rank ([D10](core-ui-app-launcher.md#d10)).

### Rows carry no icon reference

- **Spec:** [Catalog publication](../plugin-app-launcher.md#catalog-publication) listed an “icon reference” among the contents of each row.
- **Built:** `Row` has no icon, and that phrase was removed from the spec.
- **Why:** [D9](core-ui-app-launcher.md#d9) shows initials until there is a design for real app icons.
- **Affects:** A later icon task adds the field and its loading together.

**Gaps filled**

- **How adapters are called.** The specs required work off the input path but named no interface. Traits return boxed futures that never block, and the SDK needs no async runtime. See [Typed host operations](../plugins.md#typed-host-operations).
- **What a complete app list means.** A missing root is empty and a subfolder the user has no permission to open is skipped. An unreadable root or any other I/O error fails the scan and keeps the published rows. A root that vanishes or a folder that becomes unreadable by permission does withdraw its apps. LAUNCH-10 implements this.
- **Who redeems the `CommitPermit`.** [Commit at most once](../core.md#commit-at-most-once) says an adapter still queued when an operation closes cannot start it. The adapter therefore redeems the permit on the OS-calling thread, just before the call. Redeeming only asks: the core alone decides, in one step under its short state lock, and nothing else may block the OS thread there.
- **`LaunchApp` as three stages.** Target check, submission and completion are separate calls, matching the stages in [Launch handoff](../plugin-app-launcher.md#launch-handoff).
- **The publisher handle.** `publish` takes a token from the start of the scan. The core compares it with a change counter in the step that makes rows visible, which serializes the final dirty check with publication without running plugin code under the core's lock. `fail` reports a failed scan, so the core can tell a [failed first load](../core.md#app-catalog) from an empty one. `next_request` delivers the coalesced refresh from [D8](core-ui-app-launcher.md#d8), and tells the source to stop when it is retired.
- **Item IDs.** They were only “opaque”. They are now 1 to 128 ASCII letters, digits, `.`, `_` or `-`, so they cannot contain a path separator. Ranking history stores them, so this too can only be relaxed.
- **Missing read grant.** A plugin is not registered while a publisher lacks a read grant it needs, matching what happens when the grant is lost later.

## LAUNCH-06

No deviations.

**Gaps filled**

- **Where builds run.** The specs asked for a bounded worker. The core takes a `Worker` from the host that runs one job after another, and includes one backed by a thread. A live source has at most one job queued, and its waiting batch stays in the source, so disabling frees it at once. A batch already prepared is freed when its job next runs, which then does nothing else. A build is two jobs: validate and prepare without the lock, then recheck and swap.
- **What the swap rechecks.** That the source is still live, that the batch is the latest submitted and that its scan is clean. Losing the read grant retires the source in the same step, so the first check covers both.
- **Publication limits.** [D14](core-ui-app-launcher.md#d14) as proposed: 5,000 rows and 4 MiB of text per source, and 64 KiB per field.
- **Invalid first batch.** It counts as a failed first load, so it cannot look like indexing that never ends. A refresh request clears the failure.

## LAUNCH-07

No deviations.

**Gaps filled**, now in [Matching a large catalog](../search.md#matching-a-large-catalog)

- **Queries with several words (a choice for the maintainer).** The specs did not say how words combine. Every word must match the same title or keyword, in any order, and their scores add up. As one pattern, a typed space would have to exist in the title, so `text edit` would miss TextEdit. Requiring one field keeps the single “matched field” in [Explaining a ranking](../search.md#explaining-a-ranking). `Query` in `match_text.rs` is the only place that splits.
- **Titles against keywords.** They count the same. The best single field gives the score, and nothing is highlighted when that is a keyword.
- **Combining marks.** The matcher sees only the first character of a grapheme cluster, so decomposed file names in Japanese or Korean would not match typed text. Text and query are composed first. Accents are ignored in both, so `café` also finds Cafe. The library drops the accent of `č` but not of `Č`, so such capitals are replaced with the plain letter before matching. About 55 rare letter pairs missing from its case table, such as Ⱥ and ⱥ, match only in the case they are written in.
- **Total matches.** Ranking returns at most 50 rows and the number that matched, so that the UI can announce a true count.
- **Whitespace and order keys.** Extra, leading and trailing whitespace changes nothing. Accents and case are folded in subtitles as in titles, so “X” and “x” tie and the key decides.
- **Query length.** A query over 2,048 grapheme clusters, not counting whitespace, matches nothing, because one longer word could overflow the matcher's 16-bit score. Sums use 32 bits.
- **One-letter queries on titles with non-ASCII text.** `nucleo-matcher` 0.3.1 remembers the wrong preceding character here, so a later word can miss its word-start bonus: `e` scores 26 instead of 36 at the É in “Café Économie”. The row still matches but can rank lower. Left as it is rather than reimplementing the scoring; it should be fixed in the library.

## LAUNCH-07A

No deviations. The threshold is [D11](core-ui-app-launcher.md#d11) as proposed: up to 2,000 rows inline, counted over all sources.

**Gaps filled**

- **Which worker.** Searches take their own `Worker`, apart from the one that builds catalogs, so a build never delays a search. All sessions share it and take turns after each batch.
- **Batch size.** 16 rows for one word and fewer for several, so that a batch does about the same work. A newer query waits for at most one batch of the old pass. One row is never interrupted.
- **Forcing a path.** The card asked for a test-only way. `Search::with_inline_rows` is hidden from the documentation but still compiled into release builds, because integration tests, the example and the benchmark need it. Sessions use `Search::new`.
- **Late results.** A finished pass can report just after a newer query started. The session checks its `RequestStamp` before publishing, as [Running a query](../core.md#running-a-query) already requires.

**For LAUNCH-30 and 31: row count alone does not bound the cost.** Long, repetitive text is slow to match. These are preliminary figures from a busy Apple M4 Max, all within the publication limits, with every field one repeated letter:

| 2,000 rows, each with | Query | Time |
|---|---|---|
| An 89-character title and four 500-character keywords | 4 letters | 38 ms inline |
| The same | 150 letters | 731–795 ms inline |
| A 40-character title and four 500-character keywords | 4 letters | At most 0.36 ms for one batch |
| The same | 150 letters | At most 6.0 ms for one batch |

No plugin publishes such rows. If one does, the threshold may need to consider text size as well.
