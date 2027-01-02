//! The palette's view: header, body and footer inside the panel. It fills the size it is given.

use rune::{Cx, El, Icon, TextEdit, el, row, spacer, text, text_input};

use crate::frame;
use crate::glyph::{self, glyph};
use crate::theme::Theme;
use crate::typography::{self, TextScale};

/// Space between the panel's edge and the header's and footer's content.
const INSET: f32 = 14.0;
const HEADER_HEIGHT: f32 = 46.0;
const FOOTER_HEIGHT: f32 = 36.0;

/// A key and what it does, shown in the footer.
pub struct Hint {
    pub key: &'static Icon,
    pub label: &'static str,
}

pub struct State {
    query: TextEdit,
    pub hints: Vec<Hint>,
}

impl State {
    pub fn new() -> Self {
        let mut query = TextEdit::default();
        // Rune's `autofocus` only works in modals, so the field starts focused through its state.
        query.focused = true;
        Self {
            query,
            hints: Vec::new(),
        }
    }
}

pub fn view(state: &State, cx: &mut Cx<State>) -> El {
    let theme = Theme::of_system(cx);
    let scale = TextScale::of_system(cx);
    frame::panel(theme)
        .key("palette")
        .child(header(state, theme, scale, cx.is_reduced_motion()))
        .child(spacer())
        .child(footer(state, theme, scale))
}

fn header(state: &State, theme: &Theme, scale: TextScale, reduced_motion: bool) -> El {
    const FIELD_PADDING: f32 = 3.0;
    const UNDERLINE: f32 = 2.0;

    let field_height = scale.line(typography::INPUT) + 2.0 * FIELD_PADDING;
    let input = text_input(&state.query, scale.style(typography::INPUT))
        .key("query")
        .label("Search")
        .placeholder("Search", theme.text_dim.into())
        .color(theme.text.into())
        .caret(theme.gold.into(), theme.selection.into())
        .caret_blink(!reduced_motion)
        .no_focus_ring()
        .single_line()
        .w_full()
        .on_edit(|state: &mut State| &mut state.query);
    // Without the minimum, a long query would widen the field past the panel.
    let mut field = row()
        .grow(1.0)
        .min_w(0.0)
        .h(field_height)
        .items_center()
        .child(input);
    if state.query.focused {
        let underline = el()
            .absolute(0.0, field_height)
            .w_full()
            .h(UNDERLINE)
            .radius(1.0)
            .fill(theme.focus.into());
        field = field.child(underline);
    }
    row()
        .key("header")
        .w_full()
        .min_h(HEADER_HEIGHT)
        .px(INSET)
        .py(8.0)
        .gap(9.0)
        .items_center()
        .child(
            glyph(&glyph::SEARCH, scale.size(14.0))
                .key("search-icon")
                .color(theme.text_dim.into()),
        )
        .child(field)
}

fn footer(state: &State, theme: &Theme, scale: TextScale) -> El {
    /// The tallest thing a footer holds, so the bar does not grow when hints appear.
    const KEYCAP_HEIGHT: f32 = 20.0;
    const PADDING: f32 = (FOOTER_HEIGHT - KEYCAP_HEIGHT) / 2.0;

    let hints = state.hints.iter().map(|hint| {
        row()
            .gap(6.0)
            .items_center()
            .child(glyph(hint.key, scale.size(11.0)).color(theme.text_dim.into()))
            .child(
                text(hint.label)
                    .font(scale.style(typography::LABEL))
                    .color(theme.text_dim.into()),
            )
    });
    row()
        .key("footer")
        .w_full()
        .h(scale.size(KEYCAP_HEIGHT) + 2.0 * PADDING)
        .px(INSET)
        .gap(13.0)
        .items_center()
        .children(hints)
}

#[cfg(test)]
mod tests {
    use rune::{App, AppSpec, Color, ElementInfo, Env, Runtime};

    use super::*;
    use crate::theme::{HIGH_CONTRAST_DARK, HIGH_CONTRAST_LIGHT, OBSIDIAN, PAPER};

    fn palette() -> Runtime<State> {
        let size = (680.0, 440.0);
        let mut palette = App::new(AppSpec::new("", size, State::new, view))
            .headless_runtime(size, Env::default());
        settle(&mut palette);
        palette
    }

    /// Runs one second, long enough for color and layout springs to finish.
    fn settle(palette: &mut Runtime<State>) {
        for _ in 0..60 {
            palette.frame(1.0 / 60.0);
        }
    }

    fn element(palette: &Runtime<State>, key: &str) -> ElementInfo {
        let mut elements = palette.elements().into_iter();
        elements
            .find(|element| element.key.as_deref() == Some(key))
            .unwrap()
    }

    #[test]
    fn follows_the_system_appearance_while_running() {
        let mut palette = palette();
        for (dark, increased_contrast, theme) in [
            (true, false, &OBSIDIAN),
            (false, false, &PAPER),
            (false, true, &HIGH_CONTRAST_LIGHT),
            (true, true, &HIGH_CONTRAST_DARK),
            (true, false, &OBSIDIAN),
        ] {
            palette.set_system_dark(dark);
            palette.set_system_increased_contrast(increased_contrast);
            settle(&mut palette);
            assert_eq!(
                element(&palette, "palette").fill,
                Color::from(theme.background)
            );
            assert!(element(&palette, "query").focused);
        }
    }

    #[test]
    fn text_scale_grows_sizes_but_not_spacing_or_radii() {
        let mut palette = palette();
        let measure = |palette: &Runtime<State>| {
            ["palette", "header", "search-icon", "query", "footer"].map(|key| element(palette, key))
        };
        let [panel, header, icon, field, footer] = measure(&palette);
        assert_eq!(
            (header.rect[3], footer.rect[3]),
            (HEADER_HEIGHT, FOOTER_HEIGHT)
        );

        palette.set_system_text_scale(2.0);
        settle(&mut palette);
        let [big_panel, big_header, big_icon, big_field, big_footer] = measure(&palette);
        assert_eq!(big_field.rect[3], 2.0 * field.rect[3]);
        assert_eq!(big_icon.rect[2], 2.0 * icon.rect[2]);
        assert!(big_header.rect[3] > header.rect[3]);
        assert!(big_footer.rect[3] > footer.rect[3]);
        let gap =
            |icon: &ElementInfo, field: &ElementInfo| field.rect[0] - icon.rect[0] - icon.rect[2];
        assert_eq!(gap(&big_icon, &big_field), gap(&icon, &field));
        assert_eq!(big_icon.rect[0], icon.rect[0]);
        assert_eq!(big_panel.radius, panel.radius);

        palette.set_system_text_scale(3.0);
        settle(&mut palette);
        assert_eq!(
            element(&palette, "query").rect,
            big_field.rect,
            "200% is the limit"
        );
    }

    #[test]
    fn long_queries_stay_inside_the_panel() {
        for scale in [1.0, 2.0] {
            let mut palette = palette();
            let empty = element(&palette, "query").rect;
            palette.set_system_text_scale(scale);
            palette.state.query.insert(&"W".repeat(200));
            palette.invalidate();
            settle(&mut palette);
            let field = element(&palette, "query").rect;
            assert_eq!(field[0] + field[2], empty[0] + empty[2], "at scale {scale}");
        }
    }
}
