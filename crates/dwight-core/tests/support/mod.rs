use std::{
    collections::VecDeque,
    pin::pin,
    sync::{Arc, Mutex},
    task::{Context, Poll, Wake, Waker},
    thread::{self, Thread},
};

use dwight_core::worker::{Job, Worker};
use dwight_sdk::BoxFuture;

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
