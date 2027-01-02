use crate::render::check;

fn overlay(name: &str, args: &[&str]) {
    check(
        name,
        &[&["--overlay", "--window", "palette"], args].concat(),
    );
}

#[test]
fn one_row() {
    overlay("overlay/one-row", &["--scene", "overlay/one-row"]);
}

#[test]
fn eight_rows() {
    overlay("overlay/eight-rows", &["--scene", "overlay/eight-rows"]);
}

/// One frame after the key, the panel already has its full height and the surface has not changed.
#[test]
fn rows_change_without_animation() {
    overlay(
        "overlay/rows-changed",
        &[
            "--scene",
            "overlay/one-row",
            "--script",
            "scenes/overlay-rows.json",
            "--at",
            "mark:eight",
        ],
    );
}
