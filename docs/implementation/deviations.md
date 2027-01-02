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

## LAUNCH-10

No deviations.

**Gaps filled**

- **App ID normalization.** [macOS catalog](../plugin-app-launcher.md#macos-catalog) gave the hash but left normalization open. Paths are NFC with their case kept, the home root is hashed as `~` (awaiting the maintainer's confirmation, needed before LAUNCH-24), a missing bundle ID is an empty string and aliases have a fixed precedence. The [rules](../plugin-app-launcher.md#app-id) and test vectors are fixed once ranking history (LAUNCH-24) stores an ID.
- **When an ID can still change.** The spec says updates keep the ID. That holds only while the bundle identifier stays the same, because it is part of the hash. An app reached only through links can also change ID when a preferred link appears or disappears. In both cases the app loses its learned ranking and starts again as new. It can never cause a wrong launch: a result bound to the old ID is refused as changed.
- **Observed file identity.** `InstallVersion` covers the bundle folder and the inode, size and modification time of three files inside it. LAUNCH-12 must derive it the same way to check a launch, and must prove with the runnable stub that launching an app leaves it unchanged. Otherwise a second launch would be refused.
- **Which bundles count as apps.** Only `LSBackgroundOnly` bundles are excluded; menu bar apps are listed. A bundle must name an executable. An app inside a bundle is listed only if the user links to it from an app folder.
- **Search depth.** Real folders in a root are searched at any depth, but only five levels below a linked folder, so a link to a whole disk is not walked. The adapter reports how many folders that left out. LAUNCH-30 can add the count to its traces.
- **iPhone and iPad apps.** They are listed through their `WrappedBundle` link. Launching one is for LAUNCH-12 to check.
- **Watching links.** The folder behind each link and the folder holding it are watched too, unless that folder contains a root.
- **Names and locations.** Localized names, keywords and the location text follow [macOS catalog](../plugin-app-launcher.md#macos-catalog). LAUNCH-11 shows them.
- **`DWIGHT_APP_ROOTS` layout.** The folder stands in for `/`, so fixture IDs are the same on every machine.

## LAUNCH-12

### A translocated app is not reported as a failed launch

*Provisional, awaiting the maintainer's confirmation.*

- **Spec:** [Launch handoff](../plugin-app-launcher.md#launch-handoff) said to “compare the completed instance's bundle URL with the selected installation. Report a mismatch as a late failure and do not train on it.”
- **Built:** A launch is `Unobservable` if the opened path has an `AppTranslocation` component and its bundle has the requested name. Every other mismatch is still a late failure.
- **Why:** macOS runs some quarantined apps, and reportedly every iPhone and iPad app, from a randomized copy. Its path never matches, so the old rule would report a failure for an app that most likely opened.
- **Affects:** These launches show no failure notice, and such apps never earn learned ranking (LAUNCH-23). If macOS opened a translocated copy of the wrong installation with the same name, nobody would be told.

**Gaps filled**

- **When copies are ambiguous.** Dwight turns off macOS's substitution of running copies, so it can normally open the exact one. It refuses only when another copy is installed and a running instance has no known location.
- **Main thread.** LAUNCH-17 must run a main run loop, or launches stay queued until their deadline.
- **Listing first.** A launch is checked against the last complete listing, so none can succeed before the first listing.
- **iPhone and iPad apps.** Nothing confirms how launching them behaves. See [the limits in LAUNCH-10](#launch-10).
