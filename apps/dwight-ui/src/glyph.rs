//! Keyboard symbols and icons as vector paths, so they never depend on an installed font.

use rune::{El, Icon, icon};

macro_rules! stroked {
    ($name:literal, $path:literal) => {
        Icon::svg(
            $name,
            concat!(
                r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d=""#,
                $path,
                r#""/></svg>"#
            ),
        )
    };
}

pub static COMMAND: Icon = stroked!(
    "command",
    "M8.5 8.5V6A2.5 2.5 0 1 0 6 8.5H18A2.5 2.5 0 1 0 15.5 6V18A2.5 2.5 0 1 0 18 15.5H6A2.5 2.5 0 1 0 8.5 18Z"
);
pub static CONTROL: Icon = stroked!("control", "M5.5 12.5L12 6L18.5 12.5");
pub static OPTION: Icon = stroked!("option", "M3 6H8.5L15.5 18H21M14.5 6H21");
pub static SHIFT: Icon = stroked!("shift", "M12 3.5L3.5 12.5H8V20H16V12.5H20.5Z");
pub static RETURN: Icon = stroked!("return", "M20 5V11A3 3 0 0 1 17 14H4.5M9 9.5L4.5 14L9 18.5");
pub static SEARCH: Icon = stroked!(
    "search",
    "M18 11A7 7 0 1 1 4 11A7 7 0 1 1 18 11ZM20 20L16.2 16.2"
);

/// Hidden from screen readers: the text beside a glyph says what it means.
pub fn glyph(image: &'static Icon, size: f32) -> El {
    icon(image, size).a11y_hidden()
}
