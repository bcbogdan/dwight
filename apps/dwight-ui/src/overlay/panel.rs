//! The overlay's content: a search field and placeholder rows until the palette moves in.

use std::rc::Rc;

use rune::tok::{self, type_};
use rune::{
    AppHandle, Availability, Color, Cx, El, Key, KeyEvent, OverlayHandle, TextEdit, Tx, col, el,
    row, text, text_input,
};

use super::Shell;
use super::placement::{MARGIN, SHADOWS};
use super::visibility::Visibility;

const PADDING: f32 = 12.0;
const SEARCH_HEIGHT: f32 = 58.0;
const ROW_HEIGHT: f32 = 40.0;

pub struct Panel {
    pub query: TextEdit,
    pub rows: usize,
    visibility: Rc<Visibility>,
    app: AppHandle<Shell>,
    /// Set right after creation, since the handle does not exist before the panel.
    pub window: Option<OverlayHandle<Panel>>,
}

impl Panel {
    pub fn new(visibility: Rc<Visibility>, app: AppHandle<Shell>) -> Self {
        Self {
            query: TextEdit::default(),
            rows: 1,
            visibility,
            app,
            window: None,
        }
    }

    /// Runs while hiding, so the next opening has nothing to change before it takes keys.
    fn reset(&mut self, tx: &mut Tx) {
        self.query = TextEdit::default();
        self.rows = 1;
        tx.instant();
        self.focus_search(tx);
    }

    /// Rune's `autofocus` only works in modals. This waits, if needed, until the field exists.
    pub fn focus_search(&self, tx: &mut Tx) {
        tx.focus_when_shown("query", false);
    }

    fn close(&self) {
        if let Some(window) = &self.window {
            self.visibility.close(window);
        }
    }
}

pub fn view(panel: &Panel, cx: &mut Cx<Panel>) -> El {
    let theme = tok::theme(true);
    let (width, height) = cx.window_size();
    let field = text_input(&panel.query, type_::BODY.lh(26.0))
        .key("query")
        .label("Search")
        .placeholder("Search", theme.text_secondary)
        .color(theme.text)
        .single_line()
        .w_full()
        .on_edit(|panel: &mut Panel| &mut panel.query);
    let rows = (1..=panel.rows).map(|n| {
        row()
            .key(format!("row-{n}"))
            .h(ROW_HEIGHT)
            .items_center()
            .child(text(format!("Placeholder {n}")).color(theme.text))
    });
    let drawn = SEARCH_HEIGHT + ROW_HEIGHT * panel.rows as f32 + 2.0 * PADDING;
    let mut palette = col()
        .key("panel")
        // The only part that takes clicks. The rest of the surface lets them through.
        .hit()
        .w(width - 2.0 * MARGIN.side)
        .h(drawn.min(height - MARGIN.top - MARGIN.bottom))
        .pin(Some(MARGIN.side), Some(MARGIN.top), None, None)
        .padding(PADDING)
        .radius(16.0)
        .fill(theme.bg)
        // A focused field keeps `Escape` and the arrows from `on_key`.
        .on_key_preview(key)
        .child(focus_shield())
        .child(row().h(SEARCH_HEIGHT).items_center().child(field))
        .children(rows);
    for (offset, blur, opacity) in SHADOWS {
        palette = palette.shadow(offset, blur, Color::BLACK.alpha(opacity));
    }
    el().w_full().h_full().child(palette)
}

/// Keeps the keyboard with the search field when a click lands on anything else. Rune treats a
/// click that no element handles as a click away from the field, so this handles it, behind the
/// content. Rune's dialogs do the same.
fn focus_shield() -> El {
    el().key("focus-shield")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .role("none")
        .a11y_hidden()
        .focusable(false)
        .preserve_focus_on_press(true)
        .on_press(|_: &mut Panel, tx: &mut Tx| tx.live_only())
}

fn key(panel: &mut Panel, event: &KeyEvent, tx: &mut Tx) -> bool {
    // Rune still delivers keys typed just before closing, which would show at the next opening.
    if !panel.visibility.is_open() {
        return true;
    }
    match event.key {
        Key::Escape => panel.close(),
        Key::Down | Key::Up => {
            panel.rows = if event.key == Key::Down { 8 } else { 1 };
            tx.instant();
        }
        // Dwight has no menu bar item yet. Rune drops `Tx::quit` from an overlay's key handler.
        _ if event.is_command('q') => panel.app.quit(),
        _ => return false,
    }
    true
}

pub fn focus(panel: &mut Panel, focused: bool, tx: &mut Tx) {
    if focused {
        if let Some(timing) = panel.visibility.keyboard_gained() {
            eprintln!("{timing}");
        }
    } else {
        panel.close();
        panel.reset(tx);
    }
    if let Some(window) = panel
        .window
        .as_ref()
        .filter(|_| panel.visibility.logs_stats())
    {
        let totals = window.surface_stats().totals;
        eprintln!(
            "dwight: overlay {}: {} frames and {} surface configurations so far",
            if focused { "opened" } else { "closed" },
            totals.presents,
            totals.configures
        );
    }
}

pub fn availability(panel: &mut Panel, availability: Availability, _: &mut Tx) {
    if availability == Availability::Unavailable
        && let Some(window) = &panel.window
    {
        panel.visibility.unavailable(window);
    }
}
