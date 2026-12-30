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

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    /// Stable within the command, even when filtering or reordering results.
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub has_children: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview: Option<PreviewRef>,
    /// The first two entries are the primary and secondary actions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    #[test]
    fn item_omits_defaults_and_ignores_unknown_optional_fields() {
        let minimal = json!({
            "id": "term",
            "title": "Terminal",
            "future_badge": "v2"
        });
        let item: Item = serde_json::from_value(minimal).unwrap();
        assert_eq!(
            item,
            Item {
                id: "term".into(),
                title: "Terminal".into(),
                subtitle: None,
                icon: None,
                has_children: false,
                preview: None,
                actions: Vec::new(),
            }
        );

        let serialized: Value = serde_json::to_value(&item).unwrap();
        assert_eq!(serialized, json!({ "id": "term", "title": "Terminal" }));
    }
}
