# App Launcher

The [App Launcher spec](../APP-LAUNCHER.md) describes how Dwight finds and opens a particular copy of an app. See [Dwight terminology](../../domain.md) for the stages of a launch.

## Language

**Installation**:
One copy of an app on the computer. Two copies of Ghostty with the same name can appear as separate results with different locations.

**App ID**:
The identity of a particular installation. On macOS, two copies can share a bundle identifier while having different app IDs, and moving a copy gives it a new app ID.
_Avoid_: Bundle ID

**Installation version**:
The particular copy and release observed at an installation's location. An update in place can keep the app ID but invalidate a launch chosen before the update.

**Running indicator**:
A mark showing that the desktop can associate a running app with this installation. A missing mark can mean the running state is unknown.

**Open/Focus**:
A request to open the selected installation or bring its running instance forward. The desktop may accept the launch without giving the app keyboard focus.
