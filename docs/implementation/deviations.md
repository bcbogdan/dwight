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

## LAUNCH-11

No deviations.

**Gaps filled**

- **Scan timing.** The spec gave example ranges for the quiet window and its cap, and no retry delays or deadline. [Scan timing](../plugin-app-launcher.md#scan-timing) fixes them: 300 ms of quiet, a 2 s cap, retries from 1 s to 60 s and a 30 s deadline.
- **A refresh during a scan.** It restarts the scan, because the one in progress may have read a folder before the user fixed it. LAUNCH-15 offers this as Retry.
- **Invalid batches and unsupported systems.** Neither is retried on a timer. A refresh request tries again, and so does a change once the watch is running.
- **Duplicate names.** Only exactly equal names count as duplicates, matching what the adapter promises about locations.
- **What the host must supply.** The plugin is a future that needs a Tokio runtime with time enabled. LAUNCH-17 runs it, off the UI thread.
