use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayoutMode {
    Compact,
    List,
    Preview,
    Miller,
    Grid,
}

/// A complete view snapshot. `parent` supplies the left column in Miller mode.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct View {
    pub layout: LayoutMode,
    pub items: Vec<Item>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parent: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    /// Stable within the command, even when filtering or reordering results.
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub icon: Option<String>,
    pub has_children: bool,
    pub preview: Option<PreviewRef>,
    /// The first two entries are the primary and secondary actions.
    pub actions: Vec<Action>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Action {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum PreviewRef {
    Inline(Preview),
    Lazy(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Preview {
    Text {
        content: String,
    },
    Code {
        content: String,
        language: String,
    },
    Markdown {
        content: String,
    },
    Metadata {
        title: String,
        fields: Vec<(String, String)>,
    },
}
