use std::{
    collections::HashMap,
    fs, io,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

use dispatch2::{DispatchQoS, DispatchQueue, GlobalQueueIdentifier};
use dwight_sdk::{
    BoxFuture,
    apps::{AppId, AppTarget},
    commit::CommitPermit,
    launch::{AppLauncher, CheckError, CheckedApp, Completion, LaunchOutcome, SubmitError},
};
use tokio::sync::oneshot;

use super::{
    NativeApps,
    bundle::{self, ok},
    watch::resolve,
};
use crate::app_id;

/// What macOS reported about a launch.
pub enum Reply {
    /// An instance is running from this bundle, if macOS names one.
    Opened(Option<PathBuf>),
    Refused,
}

pub type OnReply = Box<dyn FnOnce(Reply) + Send>;

/// Everything that needs a desktop, so that the rest can be tested without one.
pub trait Workspace: Send + Sync {
    /// The bundles of running apps with this bundle ID. `None` for one macOS cannot place.
    fn running(&self, bundle_id: &str) -> Vec<Option<PathBuf>>;

    fn on_main_thread(&self, job: Box<dyn FnOnce() + Send>);

    /// Gets everything ready on the main thread, so that the returned closure only calls the OS.
    fn prepare(&self, app: &Path, on_reply: OnReply) -> Option<Box<dyn FnOnce()>>;
}

/// Where the last listing found an installation.
#[derive(Clone)]
pub struct Place {
    /// As it went into the ID.
    pub name: String,
    pub root: PathBuf,
    /// The path below `root`, empty for a root that is itself a bundle. Its links are unresolved, so
    /// that a retargeted one is noticed.
    pub below_root: PathBuf,
    pub bundle_id: String,
}

pub type Places = HashMap<AppId, Place>;

impl AppLauncher for NativeApps {
    fn check(&self, app: AppTarget) -> BoxFuture<Result<Box<dyn CheckedApp>, CheckError>> {
        let (reply, result) = oneshot::channel();
        let places = Arc::clone(&self.places);
        let workspace = Arc::clone(&self.workspace);
        // Not on the scanning thread, so that Enter never waits for a scan, and not on one thread of
        // its own, so that a check stuck on a dead volume does not block the next.
        let queue = DispatchQueue::global_queue(GlobalQueueIdentifier::QualityOfService(
            DispatchQoS::UserInitiated,
        ));
        queue.exec_async(move || {
            if !reply.is_closed() {
                let _ = reply.send(check(&app, &places, workspace));
            }
        });
        Box::pin(async move {
            let app = result.await.unwrap_or(Err(CheckError::NotLaunchable))?;
            Ok(Box::new(app) as Box<dyn CheckedApp>)
        })
    }
}

fn check(
    app: &AppTarget,
    places: &Mutex<Arc<Places>>,
    workspace: Arc<dyn Workspace>,
) -> Result<Checked, CheckError> {
    let places = Arc::clone(&places.lock().unwrap());
    let place = places.get(&app.id).ok_or(CheckError::Stale)?;
    // A disk fault does not show that the app changed.
    let fault = |_| CheckError::NotLaunchable;
    if !is_spelled_as_listed(place).map_err(fault)? {
        return Err(CheckError::Stale);
    }
    // Joining an empty path would add a slash.
    let listed: PathBuf = place
        .root
        .components()
        .chain(place.below_root.components())
        .collect();
    let (path, _) = ok(resolve(&listed))
        .map_err(fault)?
        .ok_or(CheckError::Stale)?;
    let found = ok(bundle::inspect(&path))
        .map_err(fault)?
        .flatten()
        .ok_or(CheckError::Stale)?;
    if found.version != app.version || app_id::derive(&found.id, &place.name) != app.id {
        return Err(CheckError::Stale);
    }
    let can_run = ok(fs::metadata(&found.executable))
        .map_err(fault)?
        .is_some_and(|file| file.is_file() && file.permissions().mode() & 0o111 != 0);
    if !can_run {
        return Err(CheckError::NotLaunchable);
    }
    // The launch names an exact bundle, but macOS cannot compare it with an instance it cannot place.
    let copies = places
        .values()
        .filter(|other| other.bundle_id == found.id)
        .count();
    if copies > 1 && !found.id.is_empty() && workspace.running(&found.id).contains(&None) {
        return Err(CheckError::NotLaunchable);
    }
    let identity = identity(&path).ok_or(CheckError::Stale)?;
    Ok(Checked {
        bundle: Requested {
            path,
            listed,
            identity,
        },
        workspace,
    })
}

/// Most disks ignore case, so a renamed app is still found under the old spelling. It has a new ID.
fn is_spelled_as_listed(place: &Place) -> io::Result<bool> {
    let mut folder = place.root.clone();
    for name in &place.below_root {
        let Some(entries) = ok(fs::read_dir(&folder))? else {
            return Ok(false);
        };
        let mut is_there = false;
        for entry in entries {
            is_there |= entry?.file_name() == name;
        }
        if !is_there {
            return Ok(false);
        }
        folder.push(name);
    }
    Ok(true)
}

struct Requested {
    path: PathBuf,
    /// Differs from `path` if the user chose a link. macOS may report either.
    listed: PathBuf,
    /// As checked, so that a later change cannot make another bundle look like this one.
    identity: (u64, u64),
}

struct Checked {
    bundle: Requested,
    workspace: Arc<dyn Workspace>,
}

impl CheckedApp for Checked {
    fn submit(self: Box<Self>, permit: CommitPermit) -> BoxFuture<Result<Completion, SubmitError>> {
        let (reply, result) = oneshot::channel();
        let committed = Arc::new(AtomicBool::new(false));
        let has_committed = Arc::clone(&committed);
        let Self { bundle, workspace } = *self;
        let main = Arc::clone(&workspace);
        main.on_main_thread(Box::new(move || {
            if !reply.is_closed() {
                let result = open(bundle, &*workspace, permit, &committed);
                let _ = reply.send(result);
            }
        }));
        Box::pin(async move {
            match result.await {
                Ok(result) => result,
                // The job was lost, so only what it had reached is known.
                Err(_) if has_committed.load(Ordering::SeqCst) => Err(SubmitError::Unknown),
                Err(_) => Err(SubmitError::NotCommitted),
            }
        })
    }
}

/// Runs on the main thread. `docs/core.md#desktop-adapters` schedules OS calls there, and Apple
/// documents neither a required thread nor thread safety for `NSWorkspace`.
fn open(
    requested: Requested,
    workspace: &dyn Workspace,
    permit: CommitPermit,
    committed: &AtomicBool,
) -> Result<Completion, SubmitError> {
    let (reply, mut completion) = oneshot::channel();
    let path = requested.path.clone();
    let call = workspace.prepare(
        &path,
        Box::new(move |answer| {
            // Compared here rather than when polled, because it reads the disk.
            let _ = reply.send(match answer {
                Reply::Refused => None,
                Reply::Opened(bundle) => Some(outcome(&requested, bundle.as_deref())),
            });
        }),
    );
    let call = call.ok_or(SubmitError::NotCommitted)?;
    permit.commit().map_err(|_| SubmitError::NotCommitted)?;
    committed.store(true, Ordering::SeqCst);
    call();
    let early = completion.try_recv();
    if matches!(early, Ok(None)) {
        return Err(SubmitError::Refused);
    }
    Ok(Box::pin(async move {
        let reply = match early {
            Ok(reply) => Ok(reply),
            Err(_) => completion.await,
        };
        match reply {
            Ok(outcome) => outcome.unwrap_or(LaunchOutcome::Failed),
            Err(_) => LaunchOutcome::Unobservable,
        }
    }))
}

/// Of the path itself, not of what it links to.
fn identity(path: &Path) -> Option<(u64, u64)> {
    let meta = fs::symlink_metadata(path).ok()?;
    Some((meta.dev(), meta.ino()))
}

fn outcome(requested: &Requested, opened: Option<&Path>) -> LaunchOutcome {
    let Some(opened) = opened else {
        return LaunchOutcome::Unobservable;
    };
    // Without a trailing slash, which would follow a link.
    let opened: PathBuf = opened.components().collect();
    // Firmlinks give one bundle two paths.
    if opened == requested.path
        || opened == requested.listed
        || identity(&opened) == Some(requested.identity)
    {
        return LaunchOutcome::Opened;
    }
    // macOS runs some downloaded apps from a randomized copy under the same name. Its path does not
    // show which original it came from.
    let translocated = opened
        .components()
        .any(|part| part.as_os_str() == "AppTranslocation");
    if translocated && opened.file_name() == requested.path.file_name() {
        return LaunchOutcome::Unobservable;
    }
    LaunchOutcome::Failed
}
