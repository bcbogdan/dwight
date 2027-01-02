//! How a linked plugin feeds its rows to the local catalog.

use std::{
    fmt,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use crate::{BoxFuture, apps::AppsError, row::Row};

/// One enablement of one publishing command. After it is retired, every call is refused forever.
pub trait PublishCatalog: Send + Sync {
    /// Replaces all of this source's rows, or none of them.
    ///
    /// The core checks `scan` in the same step that makes the rows visible, and discards them if the
    /// source has changed since the scan began.
    ///
    /// The batch takes its place in line when this is called, not when the future is polled, and a
    /// later call supersedes it. The future reports what became of the batch; dropping it does not
    /// withdraw the batch.
    fn publish(&self, rows: Vec<Row>, scan: ScanToken) -> BoxFuture<Result<(), PublishError>>;

    /// Reports that a scan failed. Rows already published stay.
    fn fail(&self, error: AppsError);

    /// Waits for the core to ask something of the source. Repeated refresh requests merge into one.
    fn next_request(&self) -> BoxFuture<SourceRequest>;
}

/// Counts changes to whatever a source scans, so that a scan overtaken by one is never published.
#[derive(Clone, Default)]
pub struct SourceChanges(Arc<AtomicU64>);

impl SourceChanges {
    /// Makes every scan begun so far dirty. Cheap enough to call from a watcher's callback.
    pub fn record(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }

    /// Call before reading anything.
    pub fn begin_scan(&self) -> ScanToken {
        ScanToken {
            begun_at: self.0.load(Ordering::SeqCst),
            changes: self.clone(),
        }
    }
}

/// Plain data rather than a callback, because the core reads it while holding its lock.
pub struct ScanToken {
    begun_at: u64,
    changes: SourceChanges,
}

impl ScanToken {
    pub fn is_clean(&self) -> bool {
        self.changes.0.load(Ordering::SeqCst) == self.begun_at
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceRequest {
    /// The user asked for another scan.
    Refresh,
    /// The source is retired. Stop watching and scanning.
    Stop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PublishError {
    /// The command was disabled or lost read access. Only a new registration can publish.
    Retired,
    /// A later batch replaced this one before it was shown.
    Superseded,
    /// The source changed after it was scanned, according to its [`ScanToken`]. Scan again.
    Dirty,
    Invalid(InvalidRows),
}

impl fmt::Display for PublishError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Retired => f.write_str("the source is no longer registered"),
            Self::Superseded => f.write_str("a later batch replaced this one"),
            Self::Dirty => f.write_str("the source changed after it was scanned"),
            Self::Invalid(reason) => write!(f, "the batch is invalid: {reason}"),
        }
    }
}

impl std::error::Error for PublishError {}

/// Why a whole batch was rejected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvalidRows {
    DuplicateItem,
    UndeclaredAction,
    RepeatedAction,
    /// A row would launch a different app from the one it identifies.
    MismatchedTarget,
    /// There are too many rows, or too much text in one field or in all of them.
    LimitExceeded,
}

impl fmt::Display for InvalidRows {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::DuplicateItem => "two rows have the same item ID",
            Self::UndeclaredAction => "a row offers an action its command did not declare",
            Self::RepeatedAction => "a row offers the same action twice",
            Self::MismatchedTarget => "a row would launch a different app",
            Self::LimitExceeded => "the batch has too many rows or too much text",
        })
    }
}

impl std::error::Error for InvalidRows {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_dirties_only_the_scans_begun_before_it() {
        let changes = SourceChanges::default();
        changes.record();
        let first = changes.begin_scan();
        assert!(first.is_clean());

        let watcher = changes.clone();
        std::thread::spawn(move || watcher.record()).join().unwrap();
        let second = changes.begin_scan();
        assert!(!first.is_clean());
        assert!(second.is_clean());
    }
}
