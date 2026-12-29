# Phase 0: Can Dwight replace Spotlight on macOS?

**Decision:** Can a warm Rune window reliably accept the first keystroke, execute a command and leave focus in the correct app? This experiment gates the launcher. Use the [desktop ownership rules](../../spec.md#22-daemon--transport-specification-dwightd) and [measurement protocol](../../spec.md#8-performance-budgets--non-functional-targets).

## Build the smallest working path

1. Pick a reference Mac. Record OS, CPU/GPU, RAM, display refresh rate and scale. Pin the Rune revision. Keep global shortcuts, focus and clipboard calls behind the desktop bridge.
2. Start a single hidden window and a local fixture service. Use a fixed catalog of 500 apps and commands, a known calculation, and a delayed response. Measure local RPC separately from rendering.
3. Begin with Spotlight bound to `Cmd+Space`. Show the conflict, explain how to release the binding, and let the user retry, remap or skip. Leave Spotlight indexing enabled. Test a second launch and a restart after successful registration.
4. Capture the frontmost window, open on its display, then send committed text through the fixture service. Record shortcut receipt, input readiness, first query, first matching frame submission and presentation when available.
5. Test a launch and a copy. Inspect the accessibility tree and compare fixed-input headless renders against the same fixtures.

## Desktop test matrix

| Setup | Action | Required observation |
|---|---|---|
| Editor on a secondary display | Toggle and immediately type `term` | Overlay appears on that display and receives all four characters. |
| Full-screen Space | Open Terminal from results | Terminal keeps focus after dismissal. |
| Editor with selected text | Copy `32% of 540` | Clipboard contains `172.8`; editor regains focus and its selection survives. |
| Permission dialog or app switch | Dismiss or switch away | An owned dialog keeps the session alive; an intentional switch keeps the new target focused. |
| IME, VoiceOver, reduced motion | Compose, navigate and cancel | No premature activation, selection is announced, motion preference is respected. |
| Large virtualized list | Resize and scroll | Input stays anchored; record missed frames and memory after dismissal. |

## Decision record

Run 100 warm iterations per latency case in release mode. Report P50, P95, failures, cold start and idle footprint separately. Mark unavailable measurements explicitly. Run `cargo test -p dwight-plugin-hello --locked` to preserve the SDK baseline.

For each blocker record reproduction steps, the affected OS/Rune version, a workaround or upstream dependency, and a go/no-go decision. Record Windows foreground activation and Wayland portal risks separately. Proceed to Phase 1 only when launch and copy both preserve the intended focus behavior.
