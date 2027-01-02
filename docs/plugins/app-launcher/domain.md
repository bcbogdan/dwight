# App Launcher

The [App Launcher spec](../APP-LAUNCHER.md) describes how Dwight finds and opens a particular copy of an app. See [Dwight terminology](../../domain.md) for the stages of a launch.

## Language

**Installation**:
One copy of an app on the computer. Two copies of Ghostty with the same name can appear as separate results with different locations.

**App ID**:
The identity of a particular installation. On macOS, two copies can share a bundle identifier while having different app IDs, and moving a copy gives it a new app ID.
_Avoid_: Bundle ID

**Installation version**:
The file identity and release observed at an installation’s location. An in-place update can keep the app ID while invalidating a launch selected before the update.

**Running indicator**:
A badge for a verified running instance. Changing the badge preserves the selection. A missing badge can mean the state is unknown.

**Open/Focus**:
A request to open the selected installation or bring its running instance forward. [Submission, opening and focus](../APP-LAUNCHER.md#launch-handoff) are separate events.
