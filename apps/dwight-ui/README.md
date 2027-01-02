# dwight-ui

Dwight's desktop app. So far it opens one window with a text field:

```sh
cargo run --locked -p dwight-ui
```

`--overlay` runs the resident overlay with placeholder rows instead. Nothing appears until you press `Ctrl+Option+Space`:

```sh
cargo run --locked -p dwight-ui -- --overlay
```

- `Escape`, the shortcut or a click in another app closes it. `Down` shows eight rows and `Up` one.
- To quit, press `Cmd+Q` in the overlay or `Ctrl+C` in the terminal.
- If another app has the shortcut, Dwight says so and exits.
- `--overlay-stats` instead of `--overlay` also logs the time from the shortcut until the overlay gets the keyboard, and the frames and surface configurations so far. It never logs typed text. Rune leaves frames drawn while hidden out of that count, so proving there are none takes a Metal System Trace.

Scenes are named states rendered without opening a window. They produce the images and recordings in PRs, and `cargo test` compares them with saved references.

## Render a scene

Run from the repository root:

```sh
cargo run --locked -p dwight-ui -- --scene shell/field --snap out.png --tree out.json --settle
cargo run --locked -p dwight-ui --features keys-overlay -- --scene shell/field --script apps/dwight-ui/scenes/term.json --video out.mp4 --keys
```

Overlay scenes also need `--overlay --window palette`, as in `-- --overlay --window palette --scene overlay/eight-rows --snap out.png`.

Unlike windows, overlays start with your Mac's accessibility settings. Add `--script apps/dwight-ui/scenes/overlay-system.json --at 0` to render with the defaults, as the tests do. A new overlay script needs the same first line.

The video command needs `ffmpeg` on your `PATH` (`brew install ffmpeg`). Add `-- --list-scenes` for the scene names or `-- --help` for every flag, such as `--theme light` and `--text-scale 2`.

`--scene` uses a virtual clock and bundled fonts, so the same build gives the same result on every run. Characters missing from the bundled fonts draw as boxes. Environment variables starting with `RUNE_` can change the result; the tests clear them and fix the locale.

Scripts are JSON lists of timed input. Recordings stop at the `end` mark. The caret blinks every half second after the last key, so put the mark within that time to keep it visible.

## Compare scenes

```sh
cargo test --locked -p dwight-ui --test scenes
```

Each case renders twice, must match itself, then must match `scenes/reference/<case>`:

| File | Compared on |
|---|---|
| `tree.json`: elements, positions and accessibility | macOS and Linux |
| `macos-15.png` | macOS 15 on Apple silicon, including CI's `macos-15` job. Each OS draws text differently. |
| `macos-15-github-runner.png`, only where [allowed](#second-reference-image) | The same. The image must equal one of the two exactly. |

On an image difference, `target/scenes/<case>` holds `expected.png` (the closest reference), `actual.png` and `difference.png`, which marks changed pixels in red. CI attaches the same folder to the run as `scenes-<system>`.

## Update references

1. Run `DWIGHT_UPDATE_SCENES=1 cargo test --locked -p dwight-ui --test scenes`. Without macOS 15 on Apple silicon this updates trees only.
2. If images still need updating, open a draft PR, since CI does not run on a branch alone. Download `scenes-macos-15` from the failed run and copy each `<case>/actual.png` to `apps/dwight-ui/scenes/reference/<case>/macos-15.png`.
3. Run `git status` to list changed and new references. Read the tree changes and open every image, since `git diff` does not show pixels.
4. Run the comparison again without the variable.

### Second reference image

A scene may have a `macos-15-github-runner.png` only when GitHub's GPU rounds a pixel differently from a real Mac's. Never add one to silence a change you cannot explain. In the PR, show:

- each pixel that differs, its channel and both values, which must be one step apart
- that the code and system settings are the same on both, and that a tiny change to the scene flips the same pixel on one Mac

Copy `<case>/actual.png` from the CI run's `scenes-macos-15` name the run in the commit, and list the scene in `GITHUB_IMAGE_SCENES` in `tests/scenes/render.rs`. When a scene's `macos-15.png` changes, its second reference is out of date: the update command deletes it, and you must delete it if you copied the image by hand. Then check the new image on both GPUs.

`overlay/one-row` has one: shadow pixel (433, 304) has alpha 56 on a real Mac and 55 on GitHub's. Lowering the shadow's opacity by one ten-millionth flips it on a real Mac.

## Add a scene

1. Add it to its group in `src/scenes/`, or add a group file and list it in `src/scenes.rs`.
2. Add a case to the matching file in `tests/scenes/`. List a new file in `tests/scenes/main.rs`.
3. Create its references as above.
