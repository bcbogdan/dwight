# Deviations from the plan

Where the code differs from the specs or task cards, and why. One section per task, in task order.

## LAUNCH-02

No deviations.

**Gaps filled**

- **Fonts:** the spec asks for [pinned fonts](../performance.md#headless-comparisons-and-desktop-checks) but not how. Runs with `--scene` ignore installed fonts and use Rune's bundled ones. The normal window is unaffected. LAUNCH-03 must bundle any font its scenes show.
- **Image comparison:** the [card](core-ui-app-launcher.md#launch-02) asks for one named CI image. It is `macos-15` on Apple silicon, and an Apple silicon Mac on macOS 15 also compares images locally. Trees are compared on macOS and Linux.
- **Updating references:** the card asks for a documented way. `DWIGHT_UPDATE_SCENES=1` makes the scene tests rewrite references instead of comparing them, and CI refuses it. See the [guide](../../apps/dwight-ui/README.md#update-references).
- **Release builds:** Rune ignores `--scene` in release builds without `keys-overlay`, so scene tests stop with an error there instead of opening windows.

## LAUNCH-04

No deviations.

**Gaps filled**

- **Starting the overlay:** the [card](core-ui-app-launcher.md#launch-04) does not say how. `dwight-ui --overlay` starts it, so the plain command keeps the ordinary window LAUNCH-13 needs. LAUNCH-17 makes the overlay the default.
- **`rune-objc`:** choosing the [pointer's display](../ui.md#focus-recovery-and-accessibility) needs the pointer's position, which Rune's public API does not give. `dwight-ui` reads it through `rune-objc`, a crate Rune already builds, at the same revision and in one file, `src/overlay/display.rs`.
- **Shadow margin ([D5](core-ui-app-launcher.md#d5)):** 26 pt above, 34 at the sides and 42 below, worked out in code from `shadow_win`. The surface is at most 748 × 508 pt.
- **Window type ([D6](core-ui-app-launcher.md#d6)):** Rune's overlay, because its launcher panel passes clicks through for the whole window or not at all. While open, the overlay polls the pointer up to 120 times a second. Each opening rebuilds its drawable. Rune's source shows that changing rows neither resizes nor reallocates the surface; this is not yet checked on a Mac.
- **Clicks inside the panel:** Rune takes focus from the search field when a click lands on something that does not handle it. A layer behind the content handles those clicks, so typing continues. Content added later that takes focus on click, such as a button, needs `preserve_focus_on_press`.
- **Shortcut taken:** the development build logs the reason and exits, since nothing else can open it yet. LAUNCH-18 adds another way in and must change this.
- **Scene trees:** in a scripted overlay, Rune sometimes adds real elapsed time to the tree's `anim_t`, so two equal renders can differ there. Scene tests leave that field out and still compare everything else. A scripted scene that is mid-animation could still vary.
- **System settings in scenes:** headless overlays start with the system's Reduce Motion, Reduce Transparency, Increase Contrast and text size; ordinary windows do not. Every overlay script first sets the defaults, because Rune's `--prefer` can only turn settings on.
- **Second reference image:** LAUNCH-02 assumed one image per scene. GitHub's GPU rounds one shadow pixel of `overlay/one-row` differently, by one step, so that scene has a second exact reference. There is still no tolerance. The [README](../../apps/dwight-ui/README.md#second-reference-image) says when one is allowed.

**Known limit**

- **Rounded corners:** Rune's click regions are rectangles, so the transparent area outside each rounded corner still takes clicks: about 55 square points per corner, at most 7 pt from the curve.
