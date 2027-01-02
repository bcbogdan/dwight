use std::sync::{Arc, Mutex};

use super::gate::Gate;
use crate::{
    BoxFuture,
    apps::AppTarget,
    commit::CommitPermit,
    launch::{AppLauncher, CheckError, CheckedApp, Completion, LaunchOutcome, SubmitError},
};

/// Records launches instead of performing them. Each stage can be held on its own.
#[derive(Clone)]
pub struct FakeLauncher {
    pub check: Gate<Result<(), CheckError>>,
    /// Waiting for the OS thread, before the permit is redeemed.
    pub queue: Gate<()>,
    /// The reply to the OS call, after the permit is redeemed and the launch recorded.
    pub submission: Gate<OsReply>,
    pub completion: Gate<LaunchOutcome>,
    launched: Arc<Mutex<Vec<AppTarget>>>,
}

/// What the OS call itself reports. By then the launch can no longer be `NotCommitted`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OsReply {
    Accepted,
    Refused,
    Lost,
}

impl Default for FakeLauncher {
    fn default() -> Self {
        Self {
            check: Gate::new(Ok(())),
            queue: Gate::new(()),
            submission: Gate::new(OsReply::Accepted),
            completion: Gate::new(LaunchOutcome::Opened),
            launched: Arc::default(),
        }
    }
}

impl FakeLauncher {
    /// Every OS call that would have been made, in order.
    pub fn launched(&self) -> Vec<AppTarget> {
        self.launched.lock().unwrap().clone()
    }
}

impl AppLauncher for FakeLauncher {
    fn check(&self, app: AppTarget) -> BoxFuture<Result<Box<dyn CheckedApp>, CheckError>> {
        let launcher = self.clone();
        Box::pin(async move {
            launcher.check.pass().await?;
            Ok(Box::new(FakeCheckedApp { launcher, app }) as Box<dyn CheckedApp>)
        })
    }
}

struct FakeCheckedApp {
    launcher: FakeLauncher,
    app: AppTarget,
}

impl CheckedApp for FakeCheckedApp {
    fn submit(self: Box<Self>, permit: CommitPermit) -> BoxFuture<Result<Completion, SubmitError>> {
        let Self { launcher, app } = *self;
        Box::pin(async move {
            launcher.queue.pass().await;
            permit.commit().map_err(|_| SubmitError::NotCommitted)?;
            launcher.launched.lock().unwrap().push(app);
            match launcher.submission.pass().await {
                OsReply::Accepted => {}
                OsReply::Refused => return Err(SubmitError::Refused),
                OsReply::Lost => return Err(SubmitError::Unknown),
            }
            let completion = launcher.completion;
            Ok(Box::pin(async move { completion.pass().await }) as Completion)
        })
    }
}
