use std::{
    collections::VecDeque,
    pin::pin,
    sync::{Arc, Mutex},
    task::{Context, Poll, Wake, Waker},
    thread::{self, Thread},
};

use dwight_core::{
    Core,
    registry::Origin,
    worker::{Job, Worker},
};
use dwight_sdk::{
    BoxFuture,
    capability::Capability,
    publish::{PublishCatalog, SourceChanges},
    row::Row,
    testing::demo,
};

/// Runs nothing until told to.
#[derive(Clone, Default)]
pub struct ManualWorker(Arc<Mutex<VecDeque<Job>>>);

impl Worker for ManualWorker {
    fn run(&self, job: Job) {
        self.0.lock().unwrap().push_back(job);
    }
}

#[allow(dead_code, reason = "each test and example uses some of these")]
impl ManualWorker {
    pub fn queued(&self) -> usize {
        self.0.lock().unwrap().len()
    }

    pub fn step(&self) -> bool {
        let job = self.0.lock().unwrap().pop_front();
        job.map(|job| job()).is_some()
    }

    pub fn finish(&self) {
        while self.step() {}
    }
}

/// App Launcher has published `rows`.
#[allow(dead_code, reason = "each test and example uses some of these")]
pub fn core_with(rows: Vec<Row>) -> Core {
    core_with_sources([("@builtin/app-launcher", rows)])
}

/// Each plugin is a copy of App Launcher and has published its rows.
#[allow(dead_code, reason = "each test and example uses some of these")]
pub fn core_with_sources<const N: usize>(sources: [(&str, Vec<Row>); N]) -> Core {
    let worker = ManualWorker::default();
    let core = Core::new(worker.clone());
    for (id, rows) in sources {
        let mut plugin = demo::app_launcher();
        plugin.id = id.parse().expect("the ID is valid");
        let grants = [Capability::AppsRead, Capability::AppsLaunch].into();
        let publishers = core
            .enable(Origin::Linked, plugin, &grants)
            .expect("the demo plugin is valid");
        let mut reply = publishers[0].publish(rows, SourceChanges::default().begin_scan());
        worker.finish();
        assert_eq!(poll(&mut reply), Some(Ok(())));
    }
    core
}

#[allow(dead_code, reason = "each test and example uses some of these")]
pub fn poll<T>(future: &mut BoxFuture<T>) -> Option<T> {
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(value) => Some(value),
        Poll::Pending => None,
    }
}

#[allow(dead_code, reason = "each test and example uses some of these")]
pub fn block_on<T>(future: impl Future<Output = T>) -> T {
    struct Unpark(Thread);
    impl Wake for Unpark {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut future = pin!(future);
    loop {
        match future.as_mut().poll(&mut Context::from_waker(&waker)) {
            Poll::Ready(value) => return value,
            Poll::Pending => thread::park(),
        }
    }
}
