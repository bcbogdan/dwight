use crate::render::{check, render};

/// Unlike windows, headless overlays start with the system's accessibility settings. Rune's flags
/// can only turn those on, so each overlay script first sets them to their defaults.
const SYSTEM: &str = "scenes/overlay-system.json";

fn args<'a>(scene: &'a str, script: &'a str, at: &'a str) -> Vec<&'a str> {
    let overlay = ["--overlay", "--window", "palette", "--theme", "dark"];
    [
        &overlay[..],
        &["--scene", scene, "--script", script, "--at", at],
    ]
    .concat()
}

#[test]
fn one_row() {
    check("overlay/one-row", &args("overlay/one-row", SYSTEM, "0"));
}

#[test]
fn eight_rows() {
    check(
        "overlay/eight-rows",
        &args("overlay/eight-rows", SYSTEM, "0"),
    );
}

/// One frame after the key, the panel already has its full height and the surface has not changed.
#[test]
fn rows_change_without_animation() {
    let args = args("overlay/one-row", "scenes/overlay-rows.json", "mark:eight");
    check("overlay/rows-changed", &args);
}

/// The flags stand in for a Mac with these settings on.
#[test]
fn system_settings_do_not_reach_scenes() {
    let settings = [
        "--prefer",
        "reduce-motion,reduce-transparency,increase-contrast",
        "--text-scale",
        "2",
    ];
    for (script, at) in [(SYSTEM, "0"), ("scenes/overlay-rows.json", "mark:eight")] {
        let mut args = args("overlay/one-row", script, at);
        let expected = render(&args);
        args.extend(settings);
        let actual = render(&args);
        assert!(actual.tree == expected.tree, "{script}: the tree changed");
        assert!(actual.png == expected.png, "{script}: the image changed");
    }
}
