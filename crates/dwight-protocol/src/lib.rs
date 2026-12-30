//! Data shared by Dwight clients, the daemon, and native Rust plugins.

pub mod plugin;
pub mod view;

pub use plugin::*;

pub const MAX_FRAME_BYTES: usize = 8 * 1024 * 1024;
