# Deviations from the plan

Where the code differs from the specs or task cards, and why. One section per task, in task order.

## LAUNCH-02

No deviations.

**Gaps filled**

- **Fonts:** the spec asks for [pinned fonts](../performance.md#headless-comparisons-and-desktop-checks) but not how. Runs with `--scene` ignore installed fonts and use Rune's bundled ones. The normal window is unaffected. LAUNCH-03 must bundle any font its scenes show.
- **Image comparison:** the [card](core-ui-app-launcher.md#launch-02) asks for one named CI image. It is `macos-15` on Apple silicon, and an Apple silicon Mac on macOS 15 also compares images locally. Trees are compared on macOS and Linux.
- **Updating references:** the card asks for a documented way. `DWIGHT_UPDATE_SCENES=1` makes the scene tests rewrite references instead of comparing them, and CI refuses it. See the [guide](../../apps/dwight-ui/README.md#update-references).
- **Release builds:** Rune ignores `--scene` in release builds without `keys-overlay`, so scene tests stop with an error there instead of opening windows.
