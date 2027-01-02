# Deviations from the plan

Where the code differs from the specs or task cards, and why. One section per task, in task order.

## LAUNCH-02

No deviations.

**Gaps filled**

- **Fonts:** the spec asks for [pinned fonts](../performance.md#headless-comparisons-and-desktop-checks) but not how. Runs with `--scene` ignore installed fonts and use Rune's bundled ones. The normal window is unaffected. LAUNCH-03 must bundle any font its scenes show.
- **Image comparison:** the [card](core-ui-app-launcher.md#launch-02) asks for one named CI image. It is `macos-15` on Apple silicon, and an Apple silicon Mac on macOS 15 also compares images locally. Trees are compared on macOS and Linux.
- **Updating references:** the card asks for a documented way. `DWIGHT_UPDATE_SCENES=1` makes the scene tests rewrite references instead of comparing them, and CI refuses it. See the [guide](../../apps/dwight-ui/README.md#update-references).
- **Release builds:** Rune ignores `--scene` in release builds without `keys-overlay`, so scene tests stop with an error there instead of opening windows.

## LAUNCH-03

No deviations.

**Gaps filled**

- **Blending:** the design gives translucent colors for [sRGB compositing](../../design/dwight-ui-design.md#25-contrast-pairs), but Rune blends in linear light by default and would draw them brighter. `Srgba::over` composites each token over its background first. Later screens must do the same for `hover`, `hairline`, `button` and the tints.
- **Window edge:** the design does not order [`window_rim` and `highlight_hi`](../../design/dwight-ui-design.md#51-layout-sizes), which share the top pixel row. The rim is drawn over the highlight; the other way round, the highlight would hide High-Contrast Light's solid edge.
- **Header details:** the tables omit the search icon and bar padding. The icon (`14px`, scaled) and header padding follow the [preview](../../design/dwight-ui-preview.html); the footer uses the header's `14px` sides and `8px` above and below. Selected text in the field uses `selection`.
- **Empty footer:** it keeps room for a scaled keycap, so it does not grow when LAUNCH-16 adds hints.

**Open gap: text size on macOS**

- **Spec:** the design says to [follow the OS text scale and support 100–200%](../../design/dwight-ui-design.md#3-typography-and-text-scale).
- **Finding:** we found no public macOS API that gives third-party apps the Text Size set under Accessibility → Display. Apple's [typography guidelines](https://developer.apple.com/design/human-interface-guidelines/typography) say "macOS doesn't support Dynamic Type", and the macOS 26.2 SDK headers for AppKit, Accessibility and CoreText declare no such value. Rune does ask macOS, through [`NSFont.preferredFont`](https://github.com/anomalyco/rune/blob/43e2e37e6f8414d668d487ba6b7d4f499924f653/crates/rune-host/src/platform/macos/text_scale.rs#L30-L51), but [developers report](https://stackoverflow.com/questions/77937271) that it returns a fixed size. On macOS 15.7.3 it gave 13 pt, which is 100%, with Text Size at its default. We did not change the setting to confirm.
- **Works now:** layout from 100 to 200%, covered by scenes with `--text-scale`. Starting the app with `RUNE_TEXT_SCALE=2` should also scale a real window, going by Rune's source, but it cannot change while the app runs. The system's own value should work on Linux.
- **Depends on this:** [LAUNCH-25](core-ui-app-launcher.md#launch-25), if the answer is a setting, and [LAUNCH-29](core-ui-app-launcher.md#launch-29), whose manual check changes the text size while the palette is open. The scale enters the view only in `TextScale::of_system`, so either source can replace it there.
