use std::sync::{Arc, Mutex};

use super::gate::Gate;
use crate::{
    BoxFuture,
    apps::{AppsError, AppsEvent, InstalledApp, InstalledApps, Subscription},
};

type OnEvent = Arc<dyn Fn(AppsEvent) + Send + Sync>;

pub struct FakeApps {
    pub list: Gate<Result<Vec<InstalledApp>, AppsError>>,
    /// A held watch misses every event until it is released.
    pub watch: Gate<Result<(), AppsError>>,
    watchers: Arc<Mutex<Vec<OnEvent>>>,
}

impl FakeApps {
    pub fn new(apps: Vec<InstalledApp>) -> Self {
        Self {
            list: Gate::new(Ok(apps)),
            watch: Gate::new(Ok(())),
            watchers: Arc::default(),
        }
    }

    /// Calls every watcher on the current thread.
    pub fn emit(&self, event: AppsEvent) {
        let watchers = self.watchers.lock().unwrap().clone();
        for on_event in watchers {
            on_event(event);
        }
    }

    pub fn watchers(&self) -> usize {
        self.watchers.lock().unwrap().len()
    }
}

impl InstalledApps for FakeApps {
    fn list(&self) -> BoxFuture<Result<Vec<InstalledApp>, AppsError>> {
        let list = self.list.clone();
        Box::pin(async move { list.pass().await })
    }

    fn watch(
        &self,
        on_event: Box<dyn Fn(AppsEvent) + Send + Sync>,
    ) -> BoxFuture<Result<Subscription, AppsError>> {
        let watch = self.watch.clone();
        let watchers = Arc::clone(&self.watchers);
        Box::pin(async move {
            watch.pass().await?;
            let on_event: OnEvent = Arc::from(on_event);
            watchers.lock().unwrap().push(Arc::clone(&on_event));
            Ok(Subscription::new(Unwatch { watchers, on_event }))
        })
    }
}

struct Unwatch {
    watchers: Arc<Mutex<Vec<OnEvent>>>,
    on_event: OnEvent,
}

impl Drop for Unwatch {
    fn drop(&mut self) {
        self.watchers
            .lock()
            .unwrap()
            .retain(|other| !Arc::ptr_eq(other, &self.on_event));
    }
}
