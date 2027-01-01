//! Experimental v2 declarations. The native plugin transport still speaks v1.

use serde::{Deserialize, Serialize};

/// How a command supplies items to Root Search. This grants no access to queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchStrategy {
    /// Dwight matches items published ahead of time.
    Catalog,
    /// The plugin answers an eligible query, possibly using its own index.
    Live,
    /// Dwight matches published items and merges a live reply for the same command.
    Hybrid,
}
