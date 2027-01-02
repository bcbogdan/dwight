//! The palette's panel: fill, corners and edge. Whoever places it in a window adds the size,
//! the shadow (`Theme::shadow_win`) and the room that needs.

use rune::{El, col, el};

use crate::theme::Theme;

pub const RADIUS: f32 = 16.0;
const EDGE: f32 = 1.0;

/// An empty panel that fills its parent and stacks its children vertically.
pub fn panel(theme: &Theme) -> El {
    // The rim goes over the highlight, so that High Contrast keeps its solid edge at the top.
    let rim = theme.window_rim.over(theme.background);
    let top_rim = theme
        .window_rim
        .over(theme.highlight_hi.over(theme.background));
    let top_edge = el()
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .radius(RADIUS)
        .border_sides([EDGE, 0.0, 0.0, 0.0], top_rim.into());
    col()
        .w_full()
        .h_full()
        .radius(RADIUS)
        .fill(theme.background.into())
        .border(EDGE, rim.into())
        .child(top_edge)
}
