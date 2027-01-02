use rune::tok::{self, type_};
use rune::{Cx, El, TextEdit, col, text_input};

pub struct State {
    query: TextEdit,
}

impl State {
    pub fn new() -> Self {
        let mut query = TextEdit::default();
        // Rune's `autofocus` only works in modals, so the field starts focused through its state.
        query.focused = true;
        Self { query }
    }
}

pub fn view(state: &State, _: &mut Cx<State>) -> El {
    let theme = tok::theme(true);
    let field = text_input(&state.query, type_::BODY.lh(26.0))
        .key("query")
        .label("Search")
        .placeholder("Search", theme.text_secondary)
        .color(theme.text)
        .single_line()
        .w_full()
        .on_edit(|state: &mut State| &mut state.query);
    col()
        .key("palette")
        .w_full()
        .h_full()
        .padding(24.0)
        .fill(theme.bg)
        .child(field)
}
