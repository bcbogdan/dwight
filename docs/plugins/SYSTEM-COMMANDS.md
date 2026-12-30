# System Commands

[Plugin specs](README.md) · Planned · `@builtin/system-commands` · [Product summary](../UTILITIES.md#system-commands)

Before joining a call, switch the audio output to your headphones. Type `volume 40`, check the output and level on the result, then press `Enter`. Open Audio Mixer to turn down just the music player if the desktop supports per-app volume.

## Who controls the setting?

The OS owns the current volume, devices, appearance and power state. A result describes a proposed change. Typing, highlighting a row and opening a hub never apply it.

- **`dwight-ui`** owns the draft, selection, slider movement and desktop confirmation dialogs. It renders rows, controls and previews from the [SDK view model](../PLUGINS.md#view-model).
- **`dwightd`** owns the catalog, session, action bindings and policy. It runs system controls through `dwight-os`, delegating only steps that need a window or compositor connection over the originating UI's [bidirectional channel](../ARCHITECTURE.md#os-ownership).
- **`plugins/system-commands`** links into `dwightd` as a Rust `Plugin`. It interprets input, builds read-only views and requests privileged work through `ctx.host.call`. The daemon checks the live request, exact arguments, target, grants and confirmation before dispatch.

This [Phase 4](../ROADMAP.md#phase-4-mcp-and-system-integrations) design uses [proposed SDK v2 handlers](../PLUGINS.md#commands-views-and-host-operations) in process. Clients use the separately versioned [client protocol v1](../PROTOCOL.md#connection-and-initialization). The experimental native plugin v1 example implements neither these controls nor headless invocation.

**Open contract:** The [host operation table](../PLUGINS.md#typed-host-operations) still needs typed system reads and changes, including target identity, value ranges, capability mapping and acknowledgement types. The flows below specify required behavior. The grant groupings are proposed where the summary lists only plugin-wide capabilities. A missing operation or grant leaves that control unavailable. Never run search text as a shell command.

## Find and apply a command

1. **Type `volume 40` in Root Search.** After `session.open`, the UI sends committed edits via `session.query`. The daemon can match static titles locally. Parsing an unprefixed value requires an enabled, opted-in live provider. With `> volume 40`, [routing](../SEARCH.md#root-search) sends only `volume 40` to System Commands. A blocked prefix never falls through.
2. **Check the proposed setting.** `query` with `scope = "root"` uses the resolved layout, normally `compact`. Show the intended level and identifiable target. For invalid or incomplete values, explain the accepted range and withhold the change. The daemon merges the read-only `View` into the current [snapshot or ordered patches](../PROTOCOL.md#session-state-and-streaming). Discard late revisions.
3. **Press `Enter` on the current row.** The UI sends `action.execute` with session, view, revision, stable item key, generation and declared action ID. No system action qualifies for [pending Enter](../PALETTE.md#fast-typing-and-activation). The daemon rejects a stale target or value before calling `execute`; the host checks the resolved device again before changing it.
4. **Check the result.** Await the host acknowledgement before returning `ActionOutcome`. Report only what the OS confirmed. For example, acceptance of a sleep request does not establish that the machine slept. Deliver validated feedback or a refreshed view once through [`session.effects`](../PROTOCOL.md#action-effects-and-navigation). A failed write returns an error and leaves the palette usable.

## Audio and media

- **Choose an input or output.** Open Switch Audio Input or Switch Audio Output. List permitted devices for that direction, mark the current one when known and select a specific device. Recheck its identity and direction under `system:audio`. If it disappears, refresh the list and ask for another selection. Never substitute the new default.
- **Control playback.** Choose Play/Pause, Next Track, Previous Track, Mute or Unmute. Resolve the supported media or audio target and send the selected operation once under `system:audio`. If the service cannot identify a target, leave the action unavailable.
- **Adjust one app.** Opening Audio Mixer requests `PushView`; `dwightd` resolves the default `list` layout and calls `query` with `scope = "command"`. Return one row per controllable app with its current level. Keep the app identity stable across reordering.
- **Commit or cancel.** With negotiated sliders, the UI keeps intermediate values local. A commit sends validated control input through `execute` for that app under `system:audio`. `Escape` cancels an uncommitted edit. Re-read after success; on refusal show the error and retain the last confirmed value. If sliders are unavailable, use labeled rows for supported actions. Omit per-app changes if the OS offers only master volume.

Audio Mixer, Bluetooth Devices and Power Menu share the [layout rules](../PALETTE.md#layout-resolution). `Mod+L` cycles supported `compact`, `list` and `preview` layouts. Preview can show permitted details for the selected target. `Mod+[` returns to the previous query. Neither transition commits a control. If a device update changes a row's target or value, increment its generation. On a missing patch suspend actions until `session.snapshot` restores the current state.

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

![For Restart, check policy first. Require fresh approval in the desktop or interactive terminal, then recheck the target before dispatching once.](../images/plugin-system.svg)

1. **Open Power Menu** or search for a command directly. Offer supported Lock Screen, Sleep, Sleep Display, Screen Saver, Log Out, Restart, Shut Down and Hibernate operations under `system:power`.
2. **Choose the exact action.** For destructive actions such as Restart, the daemon creates a single-use confirmation bound to caller, operation, target and arguments. Show the resolved details, focus Cancel first and assign no default destructive accelerator. The plugin cannot supply approval.
3. **Cancel or confirm.** `Escape` closes the dialog without executing. On approval recheck policy and target before dispatch. A changed operation needs fresh approval. Loss of the confirmation surface before approval fails with `confirmation_required`.

## Terminal and agent access

- **CLI:** `dwight run system-commands:dark-mode toggle` expands to `@builtin/system-commands:dark-mode`. For an explicit output use `dwight run @builtin/system-commands:audio-output --args-json '{"device":"AirPods Pro"}'`. Resolve a unique device before changing it. Reject missing or ambiguous matches.
- **Dispatch:** Both clients use `command.invoke` with canonical IDs and schema-validated arguments. A mutation requires a declared headless `invoke_action` authorized before `invoke`. View-only commands return `not_invokable`. Return validated `ActionOutcome.data` without effects or implicit UI startup. [CLI `--json`](../CLI.md#arguments-output-and-confirmation) writes data to stdout; errors go to stderr with nonzero exit. Destructive calls require fresh interactive terminal confirmation; piped calls fail closed.
- **MCP:** `dwight_system_command` is off by default. Require an eligible invokable command with `expose_to_mcp = true`, explicit tool and action grants, and underlying permissions. The [default policy](../CONFIGURATION.md#example-configuration) denies `system:power` and `fs:trash` even with the tool enabled. A denial cannot be confirmed away. An otherwise permitted destructive operation needs fresh [desktop confirmation](../MCP.md#authorization-and-confirmation); without it return `confirmation_required`.

## Availability and recovery

Probe each control separately on macOS, each Linux desktop and eventually Windows. Omit unsupported actions (`unsupported_platform` on direct request). A denied grant or missing OS consent returns `permission_denied`. A required desktop step without the matching bridge returns `ui_unavailable`. Keep independent controls available when one service fails.

On `service_unavailable`, offer to retry the read. Honor cancellation before committing a change. If a connection drops during a mutation, report [`outcome_unknown`](../PROTOCOL.md#action-validation-and-errors). Reconnect, read current state when possible and let the user decide whether to act again. Never replay a toggle, track skip or power request.

## Performance

Proposed targets only. Follow the [shared budgets](../PERFORMANCE.md#latency-and-resource-targets) and [benchmark protocol](../PERFORMANCE.md#benchmark-protocol) with a warm daemon and UI, 100 or more trials per case, fixed grants and deterministic adapters. Use instant fixture replies for presentation tests. Record real OS request-to-acknowledgement time separately per platform; exclude human confirmation time.

| Workload | Measurement | Proposed P95 |
|---|---|---|
| Find Mute among 500 app and command entries | Daemon receives decoded query → local catalog results ready to serialize, including queueing | < 5 ms |
| Type the final `0` in `> volume 40`, one available output | Input commit → first presented frame with the current proposed level | < 35 ms at 60 Hz; < 25 ms at 120 Hz |
| Commit one level in a 32-app mixer | Daemon receives decoded `action.execute` → authorized adapter dispatch, before OS work | < 5 ms |
| Refresh that mixer after a successful change, 60 Hz | Daemon receives acknowledgement → first presented frame with the confirmed level | < 35 ms |

Delay the mixer read by 500 ms, pop the view and search for Mute. The local search must retain its budget. The late mixer reply must neither replace results nor issue a write.

## Acceptance cases

Use [isolated test adapters](../ARCHITECTURE.md#shared-code-and-native-adapters) for mutations, especially power and trash. Include the [shared recovery checks](../PERFORMANCE.md#acceptance-tests).

| Scenario | Expected result |
|---|---|
| Type `> volume 40`, press `Enter` before results, then activate the current row | No early change. Exactly one authorized write for the displayed output and level. |
| Drag an app slider, cancel, then repeat and commit after the app exits | No write to the app or master volume. The stale row is removed. |
| Disconnect headphones after selection or unplug a display before setting brightness | Cancel the stale action. No fallback device changes. |
| Cancel Restart, then confirm a separate Empty Trash request | Only the confirmed trash operation runs. Reusing the approval fails. |
| Pipe a destructive CLI call; enable only the MCP tool and request the same change | CLI returns `confirmation_required`. MCP denies before prompting. Neither reaches the OS. |
| Lose the reply after a toggle reaches the adapter | Show `outcome_unknown`. Reconnecting never toggles a second time. |
