//! Construct declarative views without a window, GPU, or Rune dependency.
//!
//! ```
//! use dwight_sdk::ui::{action, preview, row, text};
//! let view = preview([row("readme", "README.md")
//!     .preview(text("Project notes"))
//!     .action(action("open", "Open"))]);
//! assert_eq!(view.items[0].actions[0].id, "open");
//! ```

pub use dwight_protocol::view::{Action, Item, LayoutMode, Preview, PreviewRef, View};

pub fn action(id: impl Into<String>, title: impl Into<String>) -> Action {
    Action {
        id: id.into(),
        title: title.into(),
    }
}

pub fn text(content: impl Into<String>) -> Preview {
    Preview::Text {
        content: content.into(),
    }
}

#[must_use]
pub struct Row(Item);

pub fn row(id: impl Into<String>, title: impl Into<String>) -> Row {
    Row(Item {
        id: id.into(),
        title: title.into(),
        subtitle: None,
        icon: None,
        has_children: false,
        preview: None,
        actions: Vec::new(),
    })
}

impl Row {
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.0.subtitle = Some(subtitle.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.0.icon = Some(icon.into());
        self
    }

    pub fn has_children(mut self, value: bool) -> Self {
        self.0.has_children = value;
        self
    }

    pub fn preview(mut self, preview: Preview) -> Self {
        self.0.preview = Some(PreviewRef::Inline(preview));
        self
    }

    pub fn lazy_preview(mut self, token: impl Into<String>) -> Self {
        self.0.preview = Some(PreviewRef::Lazy(token.into()));
        self
    }

    pub fn action(mut self, action: Action) -> Self {
        self.0.actions.push(action);
        self
    }
}

fn items(rows: impl IntoIterator<Item = Row>) -> Vec<Item> {
    rows.into_iter().map(|row| row.0).collect()
}

fn view(layout: LayoutMode, rows: impl IntoIterator<Item = Row>) -> View {
    View {
        layout,
        items: items(rows),
        parent: Vec::new(),
    }
}

pub fn compact(rows: impl IntoIterator<Item = Row>) -> View {
    view(LayoutMode::Compact, rows)
}

pub fn list(rows: impl IntoIterator<Item = Row>) -> View {
    view(LayoutMode::List, rows)
}

pub fn preview(rows: impl IntoIterator<Item = Row>) -> View {
    view(LayoutMode::Preview, rows)
}

pub fn miller(parent: impl IntoIterator<Item = Row>, rows: impl IntoIterator<Item = Row>) -> View {
    View {
        parent: items(parent),
        ..view(LayoutMode::Miller, rows)
    }
}

pub fn grid(rows: impl IntoIterator<Item = Row>) -> View {
    view(LayoutMode::Grid, rows)
}
