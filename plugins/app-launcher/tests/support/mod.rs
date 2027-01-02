#![allow(dead_code, reason = "the example uses only some of these")]

use std::{
    collections::{BTreeSet, VecDeque},
    sync::{Arc, Mutex},
    time::Duration,
};

use dwight_core::{
    Core,
    catalog::{Publisher, SourceState},
    registry::{Origin, RegistrationId},
    worker::{Job, Worker},
};
use dwight_sdk::{
    BoxFuture,
    apps::{AppsError, InstalledApps},
    capability::Capability,
    publish::{PublishCatalog, PublishError, ScanToken, SourceRequest},
    row::Row,
    testing::{apps::FakeApps, demo},
};
use tokio::{task::JoinHandle, time::sleep};

/// Runs the core's jobs at once, or keeps them while held.
#[derive(Clone, Default)]
pub struct TestWorker(Arc<Mutex<Queue>>);

#[derive(Default)]
struct Queue {
    held: bool,
    jobs: VecDeque<Job>,
}

impl Worker for TestWorker {
    fn run(&self, job: Job) {
        let mut queue = self.0.lock().unwrap();
        if queue.held {
            queue.jobs.push_back(job);
        } else {
            drop(queue);
            job();
        }
    }
}

impl TestWorker {
    pub fn hold(&self) {
        self.0.lock().unwrap().held = true;
    }

    /// Runs one held job, and holds any job it queues.
    pub fn step(&self) -> bool {
        let job = self.0.lock().unwrap().jobs.pop_front();
        job.map(|job| job()).is_some()
    }

    pub fn release(&self) {
        while self.step() {}
        self.0.lock().unwrap().held = false;
    }
}

/// What the plugin told the core, and what came of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Call {
    Publish { rows: usize },
    Reply(Result<(), PublishError>),
    Fail(AppsError),
}

/// Passes everything on to the core's own publisher.
struct Recorder {
    publisher: Publisher,
    calls: Arc<Mutex<Vec<Call>>>,
}

impl PublishCatalog for Recorder {
    fn publish(&self, rows: Vec<Row>, scan: ScanToken) -> BoxFuture<Result<(), PublishError>> {
        let calls = Arc::clone(&self.calls);
        calls
            .lock()
            .unwrap()
            .push(Call::Publish { rows: rows.len() });
        let reply = self.publisher.publish(rows, scan);
        Box::pin(async move {
            let reply = reply.await;
            calls.lock().unwrap().push(Call::Reply(reply));
            reply
        })
    }

    fn fail(&self, error: AppsError) {
        self.calls.lock().unwrap().push(Call::Fail(error));
        self.publisher.fail(error);
    }

    fn next_request(&self) -> BoxFuture<SourceRequest> {
        self.publisher.next_request()
    }
}

pub struct Host {
    pub core: Core,
    pub worker: TestWorker,
    pub apps: Arc<FakeApps>,
}

/// One enablement of App Launcher.
pub struct Plugin {
    pub id: RegistrationId,
    pub task: JoinHandle<()>,
    calls: Arc<Mutex<Vec<Call>>>,
}

impl Host {
    pub fn new() -> Self {
        let worker = TestWorker::default();
        Self {
            core: Core::new(worker.clone()),
            worker,
            apps: Arc::new(FakeApps::new(demo::apps())),
        }
    }

    pub fn enable(&self) -> Plugin {
        self.enable_with(self.apps.clone())
    }

    pub fn enable_with(&self, apps: Arc<dyn InstalledApps>) -> Plugin {
        let grants = BTreeSet::from([Capability::AppsRead, Capability::AppsLaunch]);
        let publisher = self
            .core
            .enable(Origin::Linked, dwight_app_launcher::declaration(), &grants)
            .expect("the plugin is valid")
            .remove(0);
        let id = publisher.registration().id();
        let calls = Arc::default();
        let recorder = Recorder {
            publisher,
            calls: Arc::clone(&calls),
        };
        let task = tokio::spawn(dwight_app_launcher::run(apps, recorder));
        Plugin { id, task, calls }
    }

    pub fn disable(&self) {
        self.core.disable(&dwight_app_launcher::declaration().id);
    }

    pub fn state(&self) -> Option<SourceState> {
        let view = self.core.catalog();
        assert!(view.sources.len() <= 1);
        Some(view.sources.into_iter().next()?.state)
    }

    /// `None` unless the source is live and ready.
    pub fn rows(&self) -> Option<Vec<Row>> {
        match self.state()? {
            SourceState::Ready(snapshot) => Some(snapshot.rows().to_vec()),
            SourceState::Indexing | SourceState::Failed(_) => None,
        }
    }

    pub fn scans(&self) -> usize {
        self.apps.list.calls()
    }
}

impl Plugin {
    pub fn calls(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }

    pub fn published(&self) -> usize {
        let calls = self.calls.lock().unwrap();
        calls
            .iter()
            .filter(|call| **call == Call::Reply(Ok(())))
            .count()
    }

    pub fn submitted(&self) -> usize {
        let calls = self.calls.lock().unwrap();
        calls
            .iter()
            .filter(|call| matches!(call, Call::Publish { .. }))
            .count()
    }
}

/// Moves the paused clock, letting every task run at each timer on the way.
pub async fn pass(millis: u64) {
    sleep(Duration::from_millis(millis)).await;
}
