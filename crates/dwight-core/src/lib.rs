//! Decides what a search shows, what the user may run and whether it runs.
//!
//! Builds without a UI, OS adapters or any plugin. `scripts/check-boundaries.sh` enforces that.

mod action_id;
pub mod catalog;
mod core;
mod match_text;
pub mod ranking;
pub mod registry;
pub mod search;
pub mod worker;

pub use action_id::ActionId;
pub use core::Core;
