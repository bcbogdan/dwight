use std::fmt;

/// The core's single-use permission to make one change.
///
/// The adapter redeems it on the thread that makes the OS call, as the last step before that call.
/// Time spent queueing for that thread is therefore still cancellable. Dropping the permit means
/// the change was never made.
///
/// Redeeming only asks. The core alone decides, inside its serialized step. To cancel, the core
/// first closes the operation so that the permit is refused, and only then drops the future;
/// dropping it alone may leave queued work running.
pub struct CommitPermit(Box<dyn FnOnce() -> bool + Send>);

impl CommitPermit {
    /// `commit` is the core's serialized step. It runs on the OS thread, so it may wait for nothing
    /// but the core's short state lock: no I/O, no other lock and no other thread.
    pub fn new(commit: impl FnOnce() -> bool + Send + 'static) -> Self {
        Self(Box::new(commit))
    }

    /// Call the OS only on `Ok`. Hold no lock while calling this, because the core takes its own.
    pub fn commit(self) -> Result<(), NotCommitted> {
        if (self.0)() {
            Ok(())
        } else {
            Err(NotCommitted)
        }
    }
}

/// The operation was cancelled, withdrawn or timed out first, so it must not run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotCommitted;

impl fmt::Display for NotCommitted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the operation was closed before it ran")
    }
}

impl std::error::Error for NotCommitted {}
