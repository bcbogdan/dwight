//! Listing and watching installed apps.

use std::fmt;

use crate::{BoxFuture, row::ItemId};

/// One installation, stable across restarts and in-place updates.
pub type AppId = ItemId;

/// The exact state of an installation when it was observed. Replacing or updating the bundle
/// changes it.
///
/// A digest, so that the native path and file identity that go into it cannot be read back.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct InstallVersion([u8; 32]);

impl InstallVersion {
    pub fn from_digest(digest: [u8; 32]) -> Self {
        Self(digest)
    }
}

/// Prints the first 8 hex digits, enough to see in a test or trace that a version changed.
impl fmt::Debug for InstallVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [a, b, c, d, ..] = self.0;
        write!(f, "InstallVersion({a:02x}{b:02x}{c:02x}{d:02x})")
    }
}

/// An installation at the version that was listed. This is exactly what a launch is bound to.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AppTarget {
    pub id: AppId,
    pub version: InstallVersion,
}

#[derive(Clone, PartialEq, Eq)]
pub struct InstalledApp {
    pub target: AppTarget,
    pub name: String,
    /// Other terms that should find this app.
    pub keywords: Vec<String>,
    /// The folder to show for this copy, with the home folder as `~`. Distinct between copies with
    /// the same name. Display text only: never use it to find, check or launch anything. `Debug`
    /// leaves it out.
    pub location: String,
}

impl fmt::Debug for InstalledApp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InstalledApp")
            .field("target", &self.target)
            .finish_non_exhaustive()
    }
}

pub trait InstalledApps: Send + Sync {
    /// Lists every installation the user can access, or fails.
    ///
    /// A missing root is empty, and a subfolder the user has no permission to open is skipped. An
    /// unreadable root or any other I/O error is a failure.
    fn list(&self) -> BoxFuture<Result<Vec<InstalledApp>, AppsError>>;

    /// Reports changes until the returned [`Subscription`] is dropped.
    ///
    /// Every relevant change after the future resolves is reported, so subscribe before listing.
    /// `on_event` may run on any thread, also just after the subscription is dropped. It must
    /// return at once. The adapter filters out churn inside bundles, because only it sees paths,
    /// and leaves debouncing to the caller.
    fn watch(
        &self,
        on_event: Box<dyn Fn(AppsEvent) + Send + Sync>,
    ) -> BoxFuture<Result<Subscription, AppsError>>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppsEvent {
    /// An installation may have been added, removed or replaced.
    Changed,
    /// Events were lost. Only a new listing is trustworthy.
    Overflow,
}

/// Keeps a watch alive until dropped.
///
/// It may be dropped on any thread, including inside `on_event`, so the adapter must not wait there
/// for a running callback to finish.
#[must_use = "dropping the subscription stops the watch"]
pub struct Subscription(#[expect(dead_code, reason = "held for its destructor")] Box<dyn Send>);

impl Subscription {
    pub fn new(guard: impl Send + 'static) -> Self {
        Self(Box::new(guard))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppsError {
    UnsupportedPlatform,
    PermissionDenied,
    Failed,
}

impl fmt::Display for AppsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::UnsupportedPlatform => "finding apps is not supported on this system",
            Self::PermissionDenied => "the system denied access to the app folders",
            Self::Failed => "the app folders could not be read",
        })
    }
}

impl std::error::Error for AppsError {}
