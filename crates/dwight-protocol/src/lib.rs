//! Data shared by Dwight clients, the daemon, and native Rust plugins.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;

pub mod view;
use view::LayoutMode;

pub const PLUGIN_PROTOCOL_VERSION: u32 = 1;
pub const MAX_FRAME_BYTES: usize = 8 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Context {
    pub command: String,
    pub cwd: PathBuf,
    #[serde(default)]
    pub args: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Query {
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionRequest {
    pub item_id: String,
    pub action_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "method", content = "params")]
pub enum PluginCall {
    #[serde(rename = "plugin.version")]
    Version {},
    #[serde(rename = "plugin.query")]
    Query { context: Context, query: Query },
    #[serde(rename = "plugin.preview")]
    Preview { context: Context, token: String },
    #[serde(rename = "plugin.execute")]
    Execute {
        context: Context,
        action: ActionRequest,
    },
}

/// Headless clients consume `data`; an interactive client can also apply `effects` in order.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ActionOutcome {
    pub data: Value,
    pub effects: Vec<ViewEffect>,
}

impl ActionOutcome {
    pub fn new(data: impl Into<Value>) -> Self {
        Self {
            data: data.into(),
            effects: Vec::new(),
        }
    }

    #[must_use]
    pub fn effect(mut self, effect: ViewEffect) -> Self {
        self.effects.push(effect);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "effect", rename_all = "snake_case")]
pub enum ViewEffect {
    Toast {
        message: String,
    },
    SetLayout {
        layout: LayoutMode,
    },
    PushView {
        plugin_id: String,
        command: String,
        args: Value,
        layout: Option<LayoutMode>,
    },
    PopView,
    Refresh,
    CloseOverlay,
}
