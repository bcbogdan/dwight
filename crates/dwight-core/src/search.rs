//! Ranks small catalogs at once and large ones on a worker.

use std::{
    mem,
    sync::{Arc, Mutex, MutexGuard, PoisonError, Weak},
};

use crate::{
    catalog::CatalogView,
    ranking::{Pass, Ranker, Ranking},
    worker::Worker,
};

/// The most rows ranked on the calling thread. Proposed in D11 of
/// `docs/implementation/core-ui-app-launcher.md`, to be calibrated on real hardware.
const INLINE_ROWS: usize = 2_000;

/// How many times a row is matched against a word before looking for a newer query. A batch is at
/// least one row.
const BATCH_MATCHES: usize = 16;

/// Where every session's large searches run. Separate from the worker that builds catalogs, so that
/// a build never delays a search.
#[derive(Clone)]
pub struct SearchWorker(Arc<Inner>);

struct Inner {
    worker: Box<dyn Worker>,
    /// Used only by jobs on the worker, which run one at a time.
    ranker: Mutex<Ranker>,
}

impl SearchWorker {
    pub fn new(worker: impl Worker + 'static) -> Self {
        Self(Arc::new(Inner {
            worker: Box::new(worker),
            ranker: Mutex::default(),
        }))
    }
}

type Done = Box<dyn FnOnce(Ranking) + Send>;

/// One session's searches. Only the newest matters, so at most one pass runs and one waits.
pub struct Search {
    worker: SearchWorker,
    ranker: Ranker,
    inline_rows: usize,
    slot: Arc<Mutex<Slot>>,
}

#[derive(Default)]
struct Slot {
    /// Counts searches. A running pass with an older number is obsolete.
    newest: u64,
    /// The pass to continue with. Empty while a batch of it runs.
    next: Option<Queued>,
    /// Whether a job is queued or running.
    scheduled: bool,
}

struct Queued {
    number: u64,
    pass: Pass,
    done: Done,
}

impl Search {
    pub fn new(worker: &SearchWorker) -> Self {
        Self::with_inline_rows(worker, INLINE_ROWS)
    }

    /// Lets tests and benchmarks force either path. Anything else uses [`new`](Self::new).
    #[doc(hidden)]
    pub fn with_inline_rows(worker: &SearchWorker, inline_rows: usize) -> Self {
        Self {
            worker: worker.clone(),
            ranker: Ranker::default(),
            inline_rows,
            slot: Arc::default(),
        }
    }

    /// Replaces any earlier search. Returns the ranking at once for a small catalog, and then never
    /// calls `done`. Otherwise returns `None`, and the worker calls `done` unless another search
    /// replaces this one first.
    ///
    /// `done` can still arrive just after a newer search started, so it must check that its result
    /// is wanted.
    pub fn start(
        &mut self,
        catalog: &CatalogView,
        query: &str,
        done: impl FnOnce(Ranking) + Send + 'static,
    ) -> Option<Ranking> {
        let Some(pass) = Pass::new(catalog, query) else {
            self.cancel();
            return Some(Ranking::default());
        };
        if pass.rows() <= self.inline_rows {
            self.cancel();
            return Some(pass.finish(&mut self.ranker));
        }
        let mut slot = lock(&self.slot);
        slot.newest += 1;
        let number = slot.newest;
        let replaced = slot.next.replace(Queued {
            number,
            pass,
            done: Box::new(done),
        });
        let idle = !mem::replace(&mut slot.scheduled, true);
        drop(slot);

        if idle {
            run_later(&self.worker.0, &self.slot);
        }
        drop(replaced);
        None
    }

    /// Drops the waiting pass and stops the running one at its next batch.
    pub fn cancel(&mut self) {
        let mut slot = lock(&self.slot);
        slot.newest += 1;
        let replaced = slot.next.take();
        drop(slot);
        drop(replaced);
    }
}

impl Drop for Search {
    fn drop(&mut self) {
        self.cancel();
    }
}

/// Queues one batch. Batches are separate jobs so that sessions take turns.
fn run_later(inner: &Arc<Inner>, slot: &Arc<Mutex<Slot>>) {
    // A job must not keep the worker that holds it alive.
    let worker = Arc::downgrade(inner);
    let slot = Arc::clone(slot);
    inner
        .worker
        .run(Box::new(move || run_batch(&worker, &slot)));
}

fn run_batch(worker: &Weak<Inner>, slot: &Arc<Mutex<Slot>>) {
    let Some(inner) = worker.upgrade() else {
        return;
    };
    let Some(mut queued) = take(slot) else {
        return;
    };
    let rows = (BATCH_MATCHES / queued.pass.words()).max(1);
    let ranking = queued.pass.advance(&mut lock(&inner.ranker), rows);
    let (after, more) = put_back(slot, queued, ranking);
    // Before running or dropping a callback, which could panic.
    if more {
        run_later(&inner, slot);
    }
    if let After::Finished(done, ranking) = after {
        done(ranking);
    }
}

fn take(slot: &Mutex<Slot>) -> Option<Queued> {
    let mut slot = lock(slot);
    let queued = slot.next.take();
    slot.scheduled = queued.is_some();
    queued
}

enum After {
    Continues,
    Finished(Done, Ranking),
    /// Returned so that the caller drops it without the lock.
    Obsolete {
        _pass: Queued,
    },
}

/// Also returns whether another batch is waiting.
fn put_back(slot: &Mutex<Slot>, queued: Queued, ranking: Option<Ranking>) -> (After, bool) {
    let mut slot = lock(slot);
    let after = if queued.number != slot.newest {
        After::Obsolete { _pass: queued }
    } else if let Some(ranking) = ranking {
        After::Finished(queued.done, ranking)
    } else {
        slot.next = Some(queued);
        After::Continues
    };
    slot.scheduled = slot.next.is_some();
    (after, slot.scheduled)
}

/// A panic leaves nothing half-changed in what these locks guard.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Core, registry::Origin, worker::Job};
    use dwight_sdk::{
        capability::Capability,
        publish::{PublishCatalog, SourceChanges},
        testing::demo,
    };

    struct Ignore;

    impl Worker for Ignore {
        fn run(&self, _: Job) {}
    }

    struct Inline;

    impl Worker for Inline {
        fn run(&self, job: Job) {
            job();
        }
    }

    /// The moment between taking a batch and putting it back, which no worker can pause at.
    #[test]
    fn a_batch_replaced_while_it_runs_goes_no_further() {
        let core = Core::new(Inline);
        let grants = [Capability::AppsRead, Capability::AppsLaunch].into();
        let publishers = core.enable(Origin::Linked, demo::app_launcher(), &grants);
        let scan = SourceChanges::default().begin_scan();
        drop(publishers.unwrap()[0].publish(demo::rows(), scan));
        let view = core.catalog();

        let mut ranker = Ranker::default();
        for rows in [1, usize::MAX] {
            let mut search = Search::with_inline_rows(&SearchWorker::new(Ignore), 0);
            assert!(search.start(&view, "e", drop).is_none());
            let mut running = take(&search.slot).unwrap();
            let ranking = running.pass.advance(&mut ranker, rows);
            assert!(search.start(&view, "term", drop).is_none());
            let (after, more) = put_back(&search.slot, running, ranking);
            assert!(matches!(after, After::Obsolete { .. }));
            assert!(more);
            assert_eq!(take(&search.slot).unwrap().number, 2);

            search.start(&view, "e", drop);
            let running = take(&search.slot).unwrap();
            search.cancel();
            let (after, more) = put_back(&search.slot, running, None);
            assert!(matches!(after, After::Obsolete { .. }));
            assert!(!more);
        }
    }
}
