use crate::render::check;

#[test]
fn field() {
    check("shell/field", &["--scene", "shell/field"]);
}

/// The app starts with the field focused, so the script types without focusing it first.
#[test]
fn field_after_typing() {
    check(
        "shell/field-term",
        &[
            "--scene",
            "shell/field",
            "--script",
            "scenes/term.json",
            "--at",
            "mark:end",
        ],
    );
}
