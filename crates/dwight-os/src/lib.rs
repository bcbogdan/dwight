//! Native implementations of the adapter traits in `dwight-sdk`.
//!
//! Native paths never leave this crate, except worded for display in `InstalledApp::location`.

#[cfg(any(target_os = "macos", test))]
mod app_id;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(target_os = "macos"))]
mod unsupported;

#[cfg(target_os = "macos")]
pub use macos::NativeApps;
#[cfg(not(target_os = "macos"))]
pub use unsupported::NativeApps;
