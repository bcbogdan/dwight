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

**Gaps filled**

- **How adapters are called.** The specs required work off the input path but named no interface. Traits return boxed futures that never block, and the SDK needs no async runtime. See [Typed host operations](../plugins.md#typed-host-operations).
- **What a complete app list means.** A missing root is empty and a subfolder the user has no permission to open is skipped. An unreadable root or any other I/O error fails the scan and keeps the published rows. A root that vanishes or a folder that becomes unreadable by permission does withdraw its apps. LAUNCH-10 implements this.
- **Who redeems the `CommitPermit`.** [Commit at most once](../core.md#commit-at-most-once) says an adapter still queued when an operation closes cannot start it. The adapter therefore redeems the permit on the OS-calling thread, just before the call. Redeeming only asks: the core alone decides, in one step under its short state lock, and nothing else may block the OS thread there.
- **`LaunchApp` as three stages.** Target check, submission and completion are separate calls, matching the stages in [Launch handoff](../plugin-app-launcher.md#launch-handoff).
- **The publisher handle.** `publish` takes a token from the start of the scan. The core compares it with a change counter in the step that makes rows visible, which serializes the final dirty check with publication without running plugin code under the core's lock. `fail` reports a failed scan, so the core can tell a [failed first load](../core.md#app-catalog) from an empty one. `next_request` delivers the coalesced refresh from [D8](core-ui-app-launcher.md#d8), and tells the source to stop when it is retired.
- **Item IDs.** They were only “opaque”. They are now 1 to 128 ASCII letters, digits, `.`, `_` or `-`, so they cannot contain a path separator. Ranking history stores them, so this too can only be relaxed.
- **Missing read grant.** A plugin is not registered while a publisher lacks a read grant it needs, matching what happens when the grant is lost later.
