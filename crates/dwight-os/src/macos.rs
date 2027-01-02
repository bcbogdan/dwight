mod bundle;
mod fsevents;
mod launch;
mod plist;
mod scan;
#[cfg(test)]
mod tests;
mod watch;
mod workspace;

use std::{
    env, io, path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, AtomicUsize, Ordering},
        mpsc,
    },
    thread,
};

use dwight_sdk::{
    BoxFuture,
    apps::{AppsError, AppsEvent, InstalledApp, InstalledApps, Subscription},
};
use tokio::sync::oneshot;

use self::{
    fsevents::Stream,
    launch::{Places, Workspace},
    scan::{Root, Scan, root_plan, roots, scan},
    watch::Plan,
    workspace::AppKit,
};

type OnEvent = Arc<dyn Fn(AppsEvent) + Send + Sync>;
type Watchers = Arc<Mutex<Vec<(u64, OnEvent)>>>;
type Job = Box<dyn FnOnce(&mut Worker) + Send>;

/// A scan repeats while it keeps finding links that are not watched yet.
const MAX_ATTEMPTS: usize = 4;

/// Finds, watches and launches installed apps.
///
/// Launching needs the main thread to run its run loop, as any app with a window does.
pub struct NativeApps {
    jobs: mpsc::Sender<Job>,
    watchers: Watchers,
    next: Arc<AtomicU64>,
    too_deep: Arc<AtomicUsize>,
    /// From the last complete listing. Launches find an app by its ID here, and verify it again.
    places: Arc<Mutex<Arc<Places>>>,
    workspace: Arc<dyn Workspace>,
}

/// Everything that touches the disk or FSEvents, on one thread, so no lock is held meanwhile.
struct Worker {
    roots: Vec<Root>,
    watchers: Watchers,
    watching: Option<(Stream, Plan)>,
    too_deep: Arc<AtomicUsize>,
    places: Arc<Mutex<Arc<Places>>>,
}

impl NativeApps {
    /// Development builds use the folders below `DWIGHT_APP_ROOTS` instead, if it is set. See
    /// `scripts/make-app-fixtures.sh` for the layout.
    pub fn new() -> io::Result<Self> {
        let prefix = if cfg!(debug_assertions) {
            env::var_os("DWIGHT_APP_ROOTS")
                .map(path::absolute)
                .transpose()?
        } else {
            None
        };
        Self::with(roots(prefix.as_deref()), Arc::new(AppKit))
    }

    fn with(roots: Vec<Root>, workspace: Arc<dyn Workspace>) -> io::Result<Self> {
        let (jobs, queue) = mpsc::channel::<Job>();
        let watchers = Watchers::default();
        let too_deep = Arc::<AtomicUsize>::default();
        let places = Arc::<Mutex<Arc<Places>>>::default();
        let mut worker = Worker {
            places: Arc::clone(&places),
            too_deep: Arc::clone(&too_deep),
            roots,
            watchers: Arc::clone(&watchers),
            watching: None,
        };
        thread::Builder::new()
            .name("dwight-apps".into())
            .spawn(move || {
                for job in queue {
                    job(&mut worker);
                }
            })?;
        Ok(Self {
            jobs,
            watchers,
            next: Arc::default(),
            too_deep,
            places,
            workspace,
        })
    }

    /// How many folders the last listing left out because they are too far below a linked folder.
    /// For diagnostics, which must not name them.
    pub fn folders_too_deep(&self) -> usize {
        self.too_deep.load(Ordering::Relaxed)
    }

    fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce(&mut Worker, &oneshot::Sender<Result<T, AppsError>>) -> Result<T, AppsError>
        + Send
        + 'static,
    ) -> BoxFuture<Result<T, AppsError>> {
        let (reply, result) = oneshot::channel();
        let job: Job = Box::new(move |worker| {
            if !reply.is_closed() {
                let result = work(worker, &reply);
                let _ = reply.send(result);
            }
        });
        let _ = self.jobs.send(job);
        Box::pin(async move { result.await.unwrap_or(Err(AppsError::Failed)) })
    }
}

impl InstalledApps for NativeApps {
    fn list(&self) -> BoxFuture<Result<Vec<InstalledApp>, AppsError>> {
        self.run(|worker, reply| {
            let scan = worker.list(&|| reply.is_closed())?;
            worker.too_deep.store(scan.too_deep, Ordering::Relaxed);
            *worker.places.lock().unwrap() = Arc::new(scan.places);
            Ok(scan.apps)
        })
    }

    fn watch(
        &self,
        on_event: Box<dyn Fn(AppsEvent) + Send + Sync>,
    ) -> BoxFuture<Result<Subscription, AppsError>> {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let guard = Unwatch {
            id,
            watchers: Arc::clone(&self.watchers),
            jobs: self.jobs.clone(),
        };
        self.run(move |worker, reply| {
            let is_first = worker.watching.is_none();
            if is_first {
                let plan = root_plan(&worker.roots).map_err(to_error)?;
                worker.watch(plan)?;
            }
            // Finds the links whose targets need watching too.
            if let Err(error) = worker.list(&|| reply.is_closed()) {
                if is_first {
                    worker.watching = None;
                }
                return Err(error);
            }
            worker
                .watchers
                .lock()
                .unwrap()
                .push((id, Arc::from(on_event)));
            Ok(Subscription::new(guard))
        })
    }
}

impl Worker {
    fn list(&mut self, cancelled: &dyn Fn() -> bool) -> Result<Scan, AppsError> {
        let languages = plist::preferred_languages();
        for _ in 0..MAX_ATTEMPTS {
            let scan = scan(&self.roots, &languages, cancelled).map_err(to_error)?;
            if self
                .watching
                .as_ref()
                .is_none_or(|(_, plan)| *plan == scan.plan)
            {
                return Ok(scan);
            }
            // The scan found links whose targets were not watched yet and may have changed since
            // it read them. Watch them, then look again.
            self.watch(scan.plan)?;
        }
        Err(AppsError::Failed)
    }

    fn watch(&mut self, plan: Plan) -> Result<(), AppsError> {
        let watchers = Arc::clone(&self.watchers);
        let filter = plan.clone();
        let stream = Stream::start(
            plan.paths(),
            move |path, anywhere_below| filter.is_relevant(path, anywhere_below),
            move |event| {
                let watchers: Vec<_> = watchers
                    .lock()
                    .unwrap()
                    .iter()
                    .map(|(_, f)| Arc::clone(f))
                    .collect();
                for on_event in watchers {
                    on_event(event);
                }
            },
        )
        .ok_or(AppsError::Failed)?;
        // The old stream stops only after the new one has started.
        self.watching = Some((stream, plan));
        Ok(())
    }
}

struct Unwatch {
    id: u64,
    watchers: Watchers,
    jobs: mpsc::Sender<Job>,
}

impl Drop for Unwatch {
    fn drop(&mut self) {
        // Freed after the lock is released, because the callback may own another subscription.
        let _callback = {
            let mut watchers = self.watchers.lock().unwrap();
            let index = watchers.iter().position(|(id, _)| *id == self.id);
            index.map(|index| watchers.remove(index))
        };
        let _ = self.jobs.send(Box::new(|worker| {
            if worker.watchers.lock().unwrap().is_empty() {
                worker.watching = None;
            }
        }));
    }
}

fn to_error(error: io::Error) -> AppsError {
    match error.kind() {
        io::ErrorKind::PermissionDenied => AppsError::PermissionDenied,
        _ => AppsError::Failed,
    }
}
