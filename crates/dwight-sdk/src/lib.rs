//! Implement [`Plugin`] once. Built-ins call the trait directly; a native binary calls [`serve`].

mod stdio;
pub mod ui;

/// Experimental declarations for the proposed v2 SDK.
pub mod v2 {
    pub use dwight_protocol::v2::SearchStrategy;
}

pub use async_trait::async_trait;
pub use dwight_protocol::{ActionOutcome, ActionRequest, Context, Query, ViewEffect};
pub use serde_json::{Value, json};
pub use stdio::serve;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

/// Handlers may be called directly by the core or through the stdio adapter.
/// Keep IDs stable across queries and report errors suitable for the caller to see.
#[async_trait]
pub trait Plugin: Send + Sync {
    async fn query(&self, ctx: &Context, query: Query) -> Result<ui::View>;

    /// Resolve a token previously attached to a row with `lazy_preview`.
    async fn preview(&self, _ctx: &Context, _token: &str) -> Result<ui::Preview> {
        Err("unknown preview token".into())
    }

    async fn execute(&self, _ctx: &Context, _action: ActionRequest) -> Result<ActionOutcome> {
        Err("unknown action".into())
    }
}
