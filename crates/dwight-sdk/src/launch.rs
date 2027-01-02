//! Launching one exact installation, in three separately observable stages.
//!
//! 1. [`AppLauncher::check`] verifies the installation on disk. It changes nothing.
//! 2. [`CheckedApp::submit`] redeems the [`CommitPermit`] and hands the launch to the OS.
//! 3. The [`Completion`] it returns reports, perhaps much later, what the OS did.

use std::fmt;

use crate::{BoxFuture, apps::AppTarget, commit::CommitPermit};

pub trait AppLauncher: Send + Sync {
    /// Resolves the installation and compares it with the requested version.
    fn check(&self, app: AppTarget) -> BoxFuture<Result<Box<dyn CheckedApp>, CheckError>>;
}

/// An installation that matched, together with whatever native handle the adapter needs to open it.
pub trait CheckedApp: Send {
    /// Opens the app, or brings it forward if it is already running.
    ///
    /// The adapter redeems the permit on the OS-calling thread, immediately before the OS call, and
    /// makes that call only if the core allows it. Nothing may come between the two.
    ///
    /// Resolves as soon as the OS call returns, without waiting for the app to start. Once the
    /// permit is redeemed, dropping the future no longer prevents the launch.
    fn submit(self: Box<Self>, permit: CommitPermit) -> BoxFuture<Result<Completion, SubmitError>>;
}

/// Resolves once. Dropping it stops observing the launch and does not undo it. If the OS callback is
/// discarded without being called, this resolves to [`LaunchOutcome::Unobservable`].
pub type Completion = BoxFuture<LaunchOutcome>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchOutcome {
    /// The requested installation is running, whether it was started or already open.
    Opened,
    /// The OS refused, or opened a different copy.
    Failed,
    /// The OS will not say.
    Unobservable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckError {
    UnsupportedPlatform,
    /// The installation is gone or no longer the requested version.
    Stale,
    /// It cannot be launched, or cannot be told apart from another copy.
    NotLaunchable,
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::UnsupportedPlatform => "launching apps is not supported on this system",
            Self::Stale => "the app changed since it was listed",
            Self::NotLaunchable => "the app cannot be opened",
        })
    }
}

impl std::error::Error for CheckError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubmitError {
    /// The permit was refused, or the adapter failed before redeeming it. No OS call was made.
    NotCommitted,
    /// The OS refused immediately. Nothing was launched.
    Refused,
    /// The permit was redeemed but the result was lost. The app may or may not have opened.
    Unknown,
}

impl fmt::Display for SubmitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotCommitted => "the launch was closed before it ran",
            Self::Refused => "the system refused to open the app",
            Self::Unknown => "the app may or may not have opened",
        })
    }
}

impl std::error::Error for SubmitError {}
