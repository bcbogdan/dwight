# System Commands

[Dwight docs](README.md) · [Plugin SDK](plugins.md) · [Glossary](#glossary) · [Performance](#performance) · [Testing](#testing) · Planned · `@builtin/system-commands`

Change desktop settings, devices and power state from the palette.

Before joining a call, switch the audio output to your headphones. Type `> volume 40`, check the output and level on the result, then press `Enter`. You can also find **Set Volume** by name in Root Search. Open Audio Mixer to turn down just the music player if the desktop supports per-app volume.

| At a glance | |
|---|---|
| Power and session | Lock Screen, Sleep, Sleep Display, Screen Saver, Log Out, Restart, Shut Down, Hibernate. Destructive actions require [confirmation](#power-and-confirmation). |
| Audio and media | Play/Pause, Next Track, Previous Track, Mute, Unmute, Set Volume, Switch Audio Output, Switch Audio Input, per-app Audio Mixer with sliders where the OS supports them |
| Display and appearance | Toggle Dark/Light Mode, Do Not Disturb, Set Display Brightness, Night Shift |
| Maintenance and connectivity | Empty Trash (confirmed), Toggle Hidden Files, Eject Volumes, Toggle Wi-Fi, Toggle Bluetooth, Connect a paired Bluetooth device |
| Layouts | `compact` by default, inline in Root Search. `list` by default for the interactive hubs: Audio Mixer, Bluetooth Devices and Power Menu. `preview` is also supported. |
| [Capabilities](core.md#permissions) | `system:power`, `system:audio`, `system:display`, `system:storage`, `system:network`, and `fs:trash` to empty the trash |
| [CLI and MCP](#terminal-and-agent-access) | `dwight run system-commands:dark-mode toggle`. `dwight_system_command` is opt-in, with destructive power commands blocked by default. |

## Who controls the setting?

The OS owns the current volume, devices, appearance and power state. A result describes a proposed change. Typing, highlighting a row and opening a hub never apply it.

- **`dwight-ui`** owns layout, draft, selection, slider movement and desktop confirmation dialogs. It renders rows, controls and previews from the [SDK view model](plugins.md#view-model).
- **`dwight-core`** owns the catalog, session, action bindings and policy. It uses [injected adapters](architecture.md#os-ownership) for OS and desktop operations, keeping the core independent of platform code.
- **`plugins/system-commands`** is a linked plugin that interprets input and builds read-only views. It uses injected services for device and setting access. The core checks the live request, exact arguments, target, grants and confirmation before dispatch.

This built-in uses the [shared command and action model](plugins.md#commands-views-and-host-operations) in process. CLI and MCP use the [control API](protocol.md#connection-and-initialization).

**Open contract:** Define the [internal operations](plugins.md#typed-host-operations) for system reads and changes, including target identity, value ranges, capability mapping and acknowledgement types. The capabilities above are plugin-wide; assigning them to individual controls, as below, is proposed. A missing operation or grant leaves that control unavailable. Never run search text as a shell command.

## Find and apply a command

1. **Type `> volume 40` in Root Search.** Register `prefix = "> "` with the [command minimum](search.md#scheduling-a-command). The core [routes](search.md#routing-a-query) `volume 40` only to System Commands. Typing `volume` without the prefix can find **Set Volume** locally; select it to enter a level.
2. **Check the proposed setting.** Read-only `query` returns `Rows` showing the intended level and identifiable target, normally rendered in `compact`. For invalid or incomplete values, return a non-actionable `Message` explaining the accepted range. Publish the [snapshot](core.md#sessions-and-snapshots) and bindings only for the current request.
3. **Press `Enter` on the current row.** `Session::activate` selects the displayed action by identity. Require a [fresh press](ui.md#fast-typing-and-activation) once results arrive. Reject a stale target or value. Verify the target device, level or state without holding a lock, then [commit once](core.md#commit-at-most-once) before any mutation or destructive operation.
4. **Check the result.** Await acknowledgement and report only what the OS confirmed. For example, acceptance of a sleep request does not establish that the machine slept. Settle the operation once and apply [feedback or refresh](core.md#action-effects-and-navigation) only to the current view. A failed write returns an error and leaves the palette usable.

## Audio and media

- **Choose an input or output.** Open Switch Audio Input or Switch Audio Output. List permitted devices for that direction, mark the current one when known and select a specific device. Recheck its identity and direction under `system:audio`. If it disappears, refresh the list and ask for another selection. Never substitute the new default.
- **Control playback.** Choose Play/Pause, Next Track, Previous Track, Mute or Unmute. Resolve the supported media or audio target and send the selected operation once under `system:audio`. If the service cannot identify a target, leave the action unavailable.
- **Adjust one app.** Enter Audio Mixer locally in `list` by default. Load one row per controllable app with its current level asynchronously. Keep the app identity stable across reordering.
- **Commit or cancel.** Keep intermediate slider values local. Submit the committed level for validation against the bound app and its supported range under `system:audio`. `Escape` cancels an uncommitted edit. Re-read after success; on refusal show the error and retain the last confirmed value. If sliders are unavailable, use labeled rows for supported actions. Omit per-app changes if the OS offers only master volume.

Audio Mixer, Bluetooth Devices and Power Menu share the [layout rules](ui.md#layout-resolution). `Mod+L` cycles supported `compact`, `list` and `preview` layouts locally, preserving text and selection. Request only missing permitted details for the selected target. `Mod+[` returns to the previous query. Neither transition commits a control. If a device update changes a row's target or value, invalidate the old binding immediately.

## Display, connectivity and storage

| User action | Host behavior |
|---|---|
| Toggle Dark/Light Mode, Do Not Disturb or Night Shift | Check support for the specific setting and `system:display`. Identify the intended change; refresh if the displayed state changed before activation. |
| Set Display Brightness | Identify the display, check the supported range and apply the committed level under `system:display`. Cancel if that display disappears. |
| Toggle Wi-Fi or Bluetooth | Check `system:network` and the selected radio. Report the resulting state when available. Enabling Bluetooth does not also connect a device. |
| Open Bluetooth Devices and select Connect | Read paired devices under `system:network`. Bind Connect to the chosen paired device and recheck availability. A lost pairing requires the user to pair outside Dwight. |
| Toggle Hidden Files | Request the platform's visibility setting under `system:storage`. This changes how files are shown; it grants no access to their contents. |
| Eject Volumes | List eligible volumes under `system:storage`. Revalidate the chosen volume before ejecting. On a busy volume, report the refusal and let the user close files before trying again. |
| Empty Trash | Require `fs:trash` and fresh confirmation for the resolved scope. Show what will be emptied. Cancellation leaves the trash untouched. |

## Power and confirmation

![For Restart, check policy first. Require fresh approval, then recheck the target before dispatching once.](images/plugin-system.svg)

A CLI request that needs approval [returns `confirmation_required`](core.md#confirmation).

1. **Open Power Menu** or search for a command directly. Offer supported Lock Screen, Sleep, Sleep Display, Screen Saver, Log Out, Restart, Shut Down and Hibernate operations under `system:power`.
2. **Choose the exact action.** For destructive actions such as Restart, the core creates a single-use confirmation bound to caller, operation, target and arguments. Show the resolved details, focus Cancel first and assign no default destructive accelerator. The plugin cannot supply approval.
3. **Cancel or confirm.** The core requests desktop confirmation before dispatch. `Escape` returns `cancelled`; a missing surface returns `confirmation_required`. Recheck policy and target on approval. Expiry, requester cancellation or disconnection invalidates the prompt. A changed operation needs fresh approval.

## Terminal and agent access

- **CLI:** `dwight run system-commands:dark-mode toggle` expands to `@builtin/system-commands:dark-mode`. For an explicit output use `dwight run @builtin/system-commands:audio-output --args-json '{"device":"AirPods Pro"}'`. Resolve a unique device before changing it. Reject missing or ambiguous matches.
- **Dispatch:** Add a fixed resident method before exposing each supported operation. Validate arguments and results, authorize the exact action and reject interactive-only commands. Return data without palette effects or implicit UI startup. [CLI calls](cli.md#arguments-output-and-confirmation) requiring approval return `confirmation_required` without dispatch, including on a terminal.
- **MCP:** `dwight_system_command` is off by default. Require explicit exposure of the operation, tool and action grants, and underlying permissions. The [default policy](configuration.md#example-configuration) denies `system:power` and `fs:trash` even with the tool enabled. A denial cannot be confirmed away. An otherwise permitted destructive operation needs fresh [desktop confirmation](mcp.md#authorization-and-confirmation). No surface means `confirmation_required`; declining returns `cancelled`.

## Availability and recovery

Probe each control separately on macOS, each Linux desktop and eventually Windows. Omit unsupported actions (`unsupported_platform` on direct request). A denied grant or missing OS consent returns `permission_denied`. A required desktop step without an eligible desktop returns `ui_unavailable`. Keep independent controls available when one service fails.

External requests require the resident app. If it is absent, return `service_unavailable`. Honor cancellation before committing a change. If an adapter times out or an external caller loses the reply after dispatch, report [`outcome_unknown`](core.md#action-validation-and-errors) when completion is uncertain. Read current state when possible and let the user decide whether to act again. Never replay a toggle, track skip or power request.

## Glossary

**Proposed setting**:
The specific target and change shown before the user acts. For `> volume 40`, the proposal includes both the output device and the requested level; the current level can still be different.

**Hub**:
A view grouping related controls or devices, such as Audio Mixer or Power Menu. Opening Power Menu leaves the machine's power state unchanged.

**Audio direction**:
The role of a selected device as an input or output. Switching playback to a headset leaves the choice of microphone separate.

**Audio Mixer**:
The hub for changing individual apps' volume on supported desktops. Turning down a music player there leaves the master level alone.

**Paired device**:
A device the desktop already knows how to connect to over Bluetooth. Enabling Bluetooth, pairing a device and connecting to a paired device are separate steps.

**Empty Trash**:
Removal of items already in the specified Trash. [File Manager](plugin-file-manager.md#glossary) offers a different operation, Move to Trash, which puts selected entries there.

Also used here: [Trigger prefix](search.md#glossary) (`> ` in Root Search), [Confirmation](core.md#glossary) for destructive actions, and [Unknown outcome](core.md#glossary) for a change whose reply was lost.

## Performance

Proposed targets, unmeasured. Follow the [shared budgets](ui.md#performance) and [benchmark protocol](performance.md#benchmark-protocol) with a warm desktop app, fixed grants and deterministic adapters. Use instant fixture replies for presentation tests. Record real OS request-to-acknowledgement time separately per platform; exclude human confirmation time.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Find Mute among 500 app and command entries | Core receives query → local catalog results ready for display, including queueing | Meets the [local ranking target](search.md#performance) |
| Type the final `0` in `> volume 40`, one available output | Input commit → first presented frame with the current proposed level | Meets the [presentation target](ui.md#performance) |
| Commit one level in a 32-app mixer | Core receives `Session::activate` → authorized adapter dispatch, before OS work | Meets the [adapter dispatch target](core.md#performance) |
| Refresh that mixer after a successful change, 60 Hz | Core receives acknowledgement → first presented frame with the confirmed level | < 35 ms |

Delay the mixer read by 500 ms, pop the view and search for Mute. The local search must retain its budget. The late mixer reply must neither replace results nor issue a write.

## Testing

Use [isolated test adapters](architecture.md#shared-code-and-native-adapters) for mutations, especially power and trash. Include the [shared recovery checks](core.md#testing).

| Scenario | Expected result |
|---|---|
| Type `> volume 40`, press `Enter` before results, then activate the current row | No early change. Exactly one authorized write for the displayed output and level. |
| Drag an app slider, cancel, then repeat and commit after the app exits | No write to the app or master volume. The stale row is removed. |
| Disconnect headphones after selection or unplug a display before setting brightness | Cancel the stale action. No fallback device changes. |
| Cancel Restart, then confirm a separate Empty Trash request | Only the confirmed trash operation runs. Reusing the approval fails. |
| Pipe a destructive CLI call; enable only the MCP tool and request the same change | CLI returns `confirmation_required`. MCP denies before prompting. Neither reaches the OS. |
| Lose the reply after a toggle reaches the adapter | Show `outcome_unknown`. Refreshing the state never toggles a second time. |
