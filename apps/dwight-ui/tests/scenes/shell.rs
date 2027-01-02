use crate::render::check;

fn check_empty(name: &str, appearance: &[&str]) {
    check(name, &[&["--scene", "shell/empty"], appearance].concat());
}

#[test]
fn empty_obsidian() {
    check_empty("shell/empty-obsidian", &[]);
}

#[test]
fn empty_paper() {
    check_empty("shell/empty-paper", &["--theme", "light"]);
}

#[test]
fn empty_high_contrast_dark() {
    check_empty(
        "shell/empty-high-contrast-dark",
        &["--prefer", "increase-contrast"],
    );
}

#[test]
fn empty_high_contrast_light() {
    let appearance = ["--theme", "light", "--prefer", "increase-contrast"];
    check_empty("shell/empty-high-contrast-light", &appearance);
}

#[test]
fn empty_obsidian_at_200_percent() {
    check_empty("shell/empty-obsidian-200", &["--text-scale", "2"]);
}

#[test]
fn empty_paper_at_200_percent() {
    check_empty(
        "shell/empty-paper-200",
        &["--theme", "light", "--text-scale", "2"],
    );
}

#[test]
fn glyphs() {
    check("shell/glyphs", &["--scene", "shell/glyphs"]);
}

/// The app starts with the field focused, so the script types without focusing it first.
#[test]
fn typing() {
    check(
        "shell/typing",
        &[
            "--scene",
            "shell/empty",
            "--script",
            "scenes/term.json",
            "--at",
            "mark:end",
        ],
    );
}
