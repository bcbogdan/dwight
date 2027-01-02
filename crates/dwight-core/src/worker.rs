//! Where the core does work that must not delay its caller.

use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::mpsc,
    thread,
};

pub type Job = Box<dyn FnOnce() + Send>;

/// Runs jobs off the calling thread, in the order they arrive.
///
/// The host supplies it, so the core depends on no async runtime and tests can run each job by
/// hand.
pub trait Worker: Send + Sync {
    /// Returns at once. The caller bounds how much it queues.
    fn run(&self, job: Job);
}

/// One thread that lives until its last job after this is dropped.
pub struct WorkerThread(mpsc::Sender<Job>);

impl WorkerThread {
    pub fn spawn(name: &str) -> std::io::Result<Self> {
        let (sender, jobs) = mpsc::channel::<Job>();
        thread::Builder::new().name(name.into()).spawn(move || {
            for job in jobs {
                // One bad job must not stop every source. The panic hook has reported it already.
                let _ = catch_unwind(AssertUnwindSafe(job));
            }
        })?;
        Ok(Self(sender))
    }
}

impl Worker for WorkerThread {
    fn run(&self, job: Job) {
        self.0.send(job).expect("the thread outlives its sender");
    }
}
