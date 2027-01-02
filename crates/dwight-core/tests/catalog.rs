mod support;

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    task::{Context, Wake, Waker},
    thread,
};

use dwight_core::{
    Core,
    catalog::{LoadError, Publisher, SourceState},
    registry::{Origin, RegistrationId},
    worker::{Worker, WorkerThread},
};
use dwight_sdk::{
    BoxFuture, PluginId,
    apps::AppsError,
    capability::Capability::{self, AppsLaunch, AppsRead},
    declaration::PluginDeclaration,
    publish::{InvalidRows, PublishCatalog, PublishError, SourceChanges, SourceRequest},
    row::Row,
    testing::demo,
};
use support::{ManualWorker, block_on, poll};

fn all() -> BTreeSet<Capability> {
    BTreeSet::from([AppsRead, AppsLaunch])
}

fn launcher() -> PluginId {
    demo::app_launcher().id
}

fn other_plugin() -> PluginDeclaration {
    let mut plugin = demo::app_launcher();
    plugin.id = "com.example.apps".parse().unwrap();
    plugin
}

fn enable(core: &Core, plugin: PluginDeclaration) -> Publisher {
    core.enable(Origin::Linked, plugin, &all())
        .unwrap()
        .remove(0)
}

fn setup() -> (Core, ManualWorker, Publisher) {
    let worker = ManualWorker::default();
    let core = Core::new(worker.clone());
    let publisher = enable(&core, demo::app_launcher());
    (core, worker, publisher)
}

fn publish(publisher: &Publisher, rows: Vec<Row>) -> BoxFuture<Result<(), PublishError>> {
    publisher.publish(rows, SourceChanges::default().begin_scan())
}

fn state(core: &Core, id: RegistrationId) -> Option<SourceState> {
    let view = core.catalog();
    let source = view
        .sources
        .into_iter()
        .find(|source| source.registration.id() == id)?;
    Some(source.state)
}

/// `None` unless the source is live and ready.
fn rows(core: &Core, publisher: &Publisher) -> Option<Vec<Row>> {
    match state(core, publisher.registration().id())? {
        SourceState::Ready(snapshot) => Some(snapshot.rows().to_vec()),
        SourceState::Indexing | SourceState::Failed(_) => None,
    }
}

fn failure(core: &Core, publisher: &Publisher) -> Option<LoadError> {
    match state(core, publisher.registration().id())? {
        SourceState::Failed(error) => Some(error),
        SourceState::Indexing | SourceState::Ready(_) => None,
    }
}

fn duplicate_rows() -> Vec<Row> {
    let mut rows = demo::rows();
    rows.push(rows[0].clone());
    rows
}

#[test]
fn indexing_a_failed_first_load_and_an_empty_catalog_are_distinct() {
    let (core, worker, publisher) = setup();
    assert_eq!(rows(&core, &publisher), None);
    assert_eq!(failure(&core, &publisher), None);

    publisher.fail(AppsError::PermissionDenied);
    let denied = LoadError::Scan(AppsError::PermissionDenied);
    assert_eq!(failure(&core, &publisher), Some(denied));

    let _reply = publish(&publisher, Vec::new());
    assert_eq!(failure(&core, &publisher), None, "a retry is under way");
    worker.finish();
    assert_eq!(rows(&core, &publisher), Some(Vec::new()));
}

#[test]
fn an_invalid_first_batch_is_a_failed_load() {
    let (core, worker, publisher) = setup();
    let mut reply = publish(&publisher, duplicate_rows());
    worker.finish();
    let error = InvalidRows::DuplicateItem;
    assert_eq!(poll(&mut reply), Some(Err(PublishError::Invalid(error))));
    assert_eq!(failure(&core, &publisher), Some(LoadError::Invalid(error)));
}

#[test]
fn a_failed_refresh_keeps_the_last_rows() {
    let (core, worker, publisher) = setup();
    let _reply = publish(&publisher, demo::rows());
    worker.finish();
    let generation = core.catalog().generation;

    publisher.fail(AppsError::Failed);
    let _reply = publish(&publisher, duplicate_rows());
    worker.finish();

    assert_eq!(rows(&core, &publisher), Some(demo::rows()));
    assert_eq!(core.catalog().generation, generation);
}

#[test]
fn identical_rows_change_nothing() {
    let (core, worker, publisher) = setup();
    let _reply = publish(&publisher, demo::rows());
    worker.finish();
    let generation = core.catalog().generation;

    let mut reply = publish(&publisher, demo::rows());
    worker.finish();
    assert_eq!(poll(&mut reply), Some(Ok(())));
    assert_eq!(core.catalog().generation, generation);
}

#[test]
fn sources_with_the_same_item_ids_are_independent() {
    let (core, worker, first) = setup();
    let second = enable(&core, other_plugin());
    let _replies = [
        publish(&first, demo::rows()),
        publish(&second, demo::rows()),
    ];
    worker.finish();

    core.disable(&launcher());
    assert_eq!(rows(&core, &first), None);
    assert_eq!(rows(&core, &second), Some(demo::rows()));
}

#[test]
fn losing_read_withdraws_at_once_and_losing_launch_does_not() {
    let (core, worker, publisher) = setup();
    let _reply = publish(&publisher, demo::rows());
    worker.finish();

    core.revoke(&launcher(), AppsLaunch);
    assert_eq!(rows(&core, &publisher), Some(demo::rows()));
    core.revoke(&launcher(), AppsRead);
    assert!(core.catalog().sources.is_empty());
}

#[test]
fn nothing_from_before_a_disable_returns() {
    let (core, worker, old) = setup();
    let mut building = publish(&old, demo::rows());
    worker.step();
    let mut pending = publish(&old, demo::rows());
    core.disable(&launcher());
    let new = enable(&core, demo::app_launcher());
    worker.finish();

    let mut late = publish(&old, demo::rows());
    worker.finish();
    for reply in [&mut building, &mut pending, &mut late] {
        assert_eq!(poll(reply), Some(Err(PublishError::Retired)));
    }
    assert!(state(&core, old.registration().id()).is_none());
    assert_eq!(rows(&core, &new), None);
}

#[test]
fn a_burst_keeps_one_build_and_one_replacement() {
    let (core, worker, publisher) = setup();
    let mut building = publish(&publisher, demo::rows());
    worker.step();
    let mut replies: Vec<_> = (0..100)
        .map(|count| {
            let reply = publish(&publisher, demo::rows()[..count % 6].to_vec());
            assert_eq!(worker.queued(), 1);
            reply
        })
        .collect();

    let mut last = replies.pop().unwrap();
    let superseded = Some(Err(PublishError::Superseded));
    assert!(replies.iter_mut().all(|reply| poll(reply) == superseded));
    assert_eq!(poll(&mut building), None);
    assert_eq!(poll(&mut last), None);

    worker.finish();
    assert_eq!(poll(&mut building), superseded, "a newer batch was waiting");
    assert_eq!(poll(&mut last), Some(Ok(())));
    assert_eq!(
        rows(&core, &publisher),
        Some(demo::rows()[..99 % 6].to_vec())
    );
}

#[test]
fn disabling_frees_a_batch_that_has_not_been_built() {
    let (core, worker, mut publisher) = setup();
    for _ in 0..100 {
        let mut reply = publish(&publisher, demo::rows());
        core.disable(&launcher());
        assert_eq!(poll(&mut reply), Some(Err(PublishError::Retired)));
        publisher = enable(&core, demo::app_launcher());
    }
    let mut reply = publish(&publisher, demo::rows());
    worker.finish();
    assert_eq!(poll(&mut reply), Some(Ok(())));
}

#[test]
fn a_dropped_core_answers_everyone_without_its_worker() {
    for steps in 0..2 {
        let (core, worker, publisher) = setup();
        let mut building = publish(&publisher, demo::rows());
        (0..steps).for_each(|_| assert!(worker.step()));
        let mut pending = publish(&publisher, demo::rows());
        let mut request = publisher.next_request();
        assert_eq!(poll(&mut request), None);

        drop(core);
        assert_eq!(poll(&mut request), Some(SourceRequest::Stop));
        assert_eq!(poll(&mut pending), Some(Err(PublishError::Retired)));
        worker.finish();
        assert!(matches!(poll(&mut building), Some(Err(_))));
    }
}

/// The waker runs inside the core's own job, while that job still holds the shared state.
#[test]
fn a_core_dropped_from_a_reply_stops_its_publisher() {
    struct DropCore {
        core: Mutex<Option<Core>>,
        publisher: Publisher,
        request: Mutex<Option<SourceRequest>>,
    }
    impl Wake for DropCore {
        fn wake(self: Arc<Self>) {
            drop(self.core.lock().unwrap().take());
            *self.request.lock().unwrap() = poll(&mut self.publisher.next_request());
        }
    }

    let (core, worker, publisher) = setup();
    let mut reply = publish(&publisher, demo::rows());
    core.request_refresh(publisher.registration().id());
    let dropper = Arc::new(DropCore {
        core: Mutex::new(Some(core)),
        publisher,
        request: Mutex::default(),
    });
    let waker = Waker::from(Arc::clone(&dropper));
    let waiting = reply.as_mut().poll(&mut Context::from_waker(&waker));
    assert!(waiting.is_pending());

    worker.finish();
    assert_eq!(poll(&mut reply), Some(Ok(())));
    let request = *dropper.request.lock().unwrap();
    assert_eq!(request, Some(SourceRequest::Stop));
}

#[test]
fn an_old_batch_never_overwrites_a_newer_failure_or_refresh() {
    let (core, worker, publisher) = setup();
    let _reply = publish(&publisher, duplicate_rows());
    worker.step();
    publisher.fail(AppsError::PermissionDenied);
    worker.finish();
    let denied = LoadError::Scan(AppsError::PermissionDenied);
    assert_eq!(failure(&core, &publisher), Some(denied));

    let _reply = publish(&publisher, duplicate_rows());
    core.request_refresh(publisher.registration().id());
    worker.finish();
    assert_eq!(failure(&core, &publisher), None);
}

#[test]
fn a_panicking_job_does_not_stop_the_worker() {
    let worker = WorkerThread::spawn("test-worker").unwrap();
    worker.run(Box::new(|| std::panic::resume_unwind(Box::new("test"))));
    let core = Core::new(worker);
    let publisher = enable(&core, demo::app_launcher());
    assert_eq!(block_on(publish(&publisher, demo::rows())), Ok(()));
}

#[test]
fn a_replaced_snapshot_lives_only_as_long_as_its_readers() {
    let (core, worker, publisher) = setup();
    let id = publisher.registration().id();
    let _reply = publish(&publisher, demo::rows());
    worker.finish();
    let Some(SourceState::Ready(reader)) = state(&core, id) else {
        panic!("expected rows");
    };
    let old = Arc::downgrade(&reader);

    let _reply = publish(&publisher, Vec::new());
    worker.finish();
    assert_eq!(reader.rows(), demo::rows());
    drop(reader);
    assert!(old.upgrade().is_none());
}

#[test]
fn refresh_requests_merge_and_retirement_stops_the_source() {
    let (core, _worker, publisher) = setup();
    let id = publisher.registration().id();
    publisher.fail(AppsError::Failed);

    let mut waiting = publisher.next_request();
    assert_eq!(poll(&mut waiting), None);
    core.request_refresh(id);
    core.request_refresh(id);
    assert_eq!(failure(&core, &publisher), None);
    assert_eq!(poll(&mut waiting), Some(SourceRequest::Refresh));

    let mut waiting = publisher.next_request();
    assert_eq!(poll(&mut waiting), None);
    core.request_refresh(id);
    core.disable(&launcher());
    assert_eq!(poll(&mut waiting), Some(SourceRequest::Stop));
    assert_eq!(
        poll(&mut publisher.next_request()),
        Some(SourceRequest::Stop)
    );
}

#[test]
fn a_waiting_source_is_woken() {
    let core = Core::new(ManualWorker::default());
    let publisher = enable(&core, demo::app_launcher());
    thread::scope(|scope| {
        let waiting = scope.spawn(|| block_on(publisher.next_request()));
        core.request_refresh(publisher.registration().id());
        assert_eq!(waiting.join().unwrap(), SourceRequest::Refresh);

        let waiting = scope.spawn(|| block_on(publisher.next_request()));
        drop(core);
        assert_eq!(waiting.join().unwrap(), SourceRequest::Stop);
    });
}

/// A publisher may call back into the core as soon as it hears about its batch.
#[test]
fn replies_and_requests_arrive_after_the_lock_is_released() {
    struct Reenter(Arc<Core>, AtomicUsize);
    impl Wake for Reenter {
        fn wake(self: Arc<Self>) {
            self.0.catalog();
            self.1.fetch_add(1, Ordering::SeqCst);
        }
    }

    let worker = ManualWorker::default();
    let core = Arc::new(Core::new(worker.clone()));
    let publisher = enable(&core, demo::app_launcher());
    let waker = Arc::new(Reenter(Arc::clone(&core), AtomicUsize::new(0)));
    fn listen<T>(waker: &Arc<Reenter>, mut future: BoxFuture<T>) -> BoxFuture<T> {
        let waker = Waker::from(Arc::clone(waker));
        assert!(
            future
                .as_mut()
                .poll(&mut Context::from_waker(&waker))
                .is_pending()
        );
        future
    }

    let _refreshed = listen(&waker, publisher.next_request());
    core.request_refresh(publisher.registration().id());
    let mut refreshed = publisher.next_request();
    assert_eq!(poll(&mut refreshed), Some(SourceRequest::Refresh));
    drop(listen(&waker, publisher.next_request()));
    let _stopped = listen(&waker, publisher.next_request());
    let _shown = listen(&waker, publish(&publisher, demo::rows()));
    worker.finish();
    let _building = listen(&waker, publish(&publisher, Vec::new()));
    worker.step();
    let _superseded = listen(&waker, publish(&publisher, Vec::new()));
    let _retired = listen(&waker, publish(&publisher, Vec::new()));
    core.disable(&launcher());
    worker.finish();
    assert_eq!(waker.1.load(Ordering::SeqCst), 6);
}

struct Random(u64);

impl Random {
    fn below(&mut self, limit: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % limit
    }
}

struct Submitted {
    source: RegistrationId,
    number: usize,
    changes_seen: usize,
    rows: Vec<Row>,
    valid: bool,
    reports_seen: usize,
    reply: BoxFuture<Result<(), PublishError>>,
}

/// Interleaves every operation with the two steps of every build, then holds each reply and the
/// readable rows to what the publication rules allow at that moment.
#[test]
fn random_orders_never_show_a_batch_that_was_overtaken() {
    let mut outcomes = BTreeMap::new();
    for seed in 1..=400 {
        let mut random = Random(seed);
        let worker = ManualWorker::default();
        let core = Core::new(worker.clone());
        let mut publisher = enable(&core, demo::app_launcher());
        let bystander = enable(&core, other_plugin());
        let _reply = publish(&bystander, demo::rows());
        worker.finish();

        let changes = SourceChanges::default();
        let mut change_count = 0;
        let mut scan = (changes.begin_scan(), 0);
        let mut submissions: BTreeMap<RegistrationId, usize> = BTreeMap::new();
        let mut waiting: Vec<Submitted> = Vec::new();
        let mut shown: Option<Vec<Row>> = None;
        let mut failed: Option<LoadError> = None;
        let mut reports = 0;
        let mut generation = core.catalog().generation;

        for step in 0.. {
            let live = publisher.registration().id();
            let operation = match step {
                0..120 => random.below(16),
                _ if worker.queued() == 0 => break,
                _ => u64::MAX,
            };
            match operation {
                0..=3 => {
                    let valid = random.below(6) != 0;
                    let mut rows = demo::rows();
                    rows[0].title = format!("batch {}", random.below(3));
                    if !valid {
                        rows.push(rows[1].clone());
                    }
                    let (token, changes_seen) =
                        std::mem::replace(&mut scan, (changes.begin_scan(), change_count));
                    let number = submissions.entry(live).or_default();
                    *number += 1;
                    waiting.push(Submitted {
                        source: live,
                        number: *number,
                        changes_seen,
                        reply: publisher.publish(rows.clone(), token),
                        rows,
                        valid,
                        reports_seen: reports,
                    });
                }
                4 => {
                    changes.record();
                    change_count += 1;
                }
                5 => scan = (changes.begin_scan(), change_count),
                6 => {
                    if random.below(2) == 0 {
                        core.disable(&launcher());
                    } else {
                        core.revoke(&launcher(), AppsRead);
                    }
                    generation += u64::from(shown.take().is_some());
                    failed = None;
                    assert!(state(&core, live).is_none(), "seed {seed} step {step}");
                    publisher = enable(&core, demo::app_launcher());
                }
                7 => core.revoke(&launcher(), AppsLaunch),
                8 => {
                    publisher.fail(AppsError::Failed);
                    failed = Some(LoadError::Scan(AppsError::Failed));
                    reports += 1;
                }
                9 => {
                    core.request_refresh(live);
                    failed = None;
                    reports += 1;
                }
                _ => {
                    worker.step();
                }
            }

            let live = publisher.registration().id();
            waiting.retain_mut(|batch| {
                let Some(result) = poll(&mut batch.reply) else {
                    return true;
                };
                let expected = if batch.source != live {
                    Err(PublishError::Retired)
                } else if batch.number != submissions[&live] {
                    Err(PublishError::Superseded)
                } else if batch.changes_seen != change_count {
                    Err(PublishError::Dirty)
                } else if !batch.valid {
                    Err(PublishError::Invalid(InvalidRows::DuplicateItem))
                } else {
                    Ok(())
                };
                assert_eq!(result, expected, "seed {seed} step {step}");
                *outcomes.entry(format!("{result:?}")).or_insert(0) += 1;
                match result {
                    Ok(()) => {
                        let rows = Some(std::mem::take(&mut batch.rows));
                        generation += u64::from(shown != rows);
                        shown = rows;
                        failed = None;
                    }
                    Err(PublishError::Invalid(error)) if batch.reports_seen == reports => {
                        failed = Some(LoadError::Invalid(error));
                    }
                    Err(_) => {}
                }
                false
            });
            assert_eq!(rows(&core, &publisher), shown, "seed {seed} step {step}");
            assert_eq!(rows(&core, &bystander), Some(demo::rows()));
            let under_way = waiting.iter().any(|batch| batch.source == live);
            let visible = failed.filter(|_| shown.is_none() && !under_way);
            let failure = failure(&core, &publisher);
            assert_eq!(failure, visible, "seed {seed} step {step}");
            assert_eq!(core.catalog().generation, generation, "seed {seed}");
        }

        assert!(waiting.is_empty(), "seed {seed}");

        let mut last = publisher.publish(demo::rows(), changes.begin_scan());
        worker.finish();
        assert_eq!(poll(&mut last), Some(Ok(())), "seed {seed}");
    }
    assert_eq!(outcomes.len(), 5, "every outcome occurs: {outcomes:?}");
}

/// Every row of batch `n` carries `n`, and its size follows from `n`, so a mix would show.
#[test]
fn concurrent_readers_see_whole_batches() {
    fn size(batch: usize) -> usize {
        1 + batch * 37 % 300
    }
    let batch_rows = |batch: usize| {
        (0..size(batch))
            .map(|item| {
                let mut row = demo::rows().remove(0);
                row.id = format!("row-{item}").parse().unwrap();
                row.title = batch.to_string();
                row.actions.clear();
                row
            })
            .collect::<Vec<_>>()
    };

    let core = Core::new(WorkerThread::spawn("test-worker").unwrap());
    let mut publisher = enable(&core, demo::app_launcher());
    let done = AtomicBool::new(false);
    let seen = AtomicUsize::new(0);
    thread::scope(|scope| {
        for _ in 0..3 {
            scope.spawn(|| {
                while !done.load(Ordering::SeqCst) {
                    for source in core.catalog().sources {
                        if let SourceState::Ready(snapshot) = source.state {
                            let batch: usize = snapshot.rows()[0].title.parse().unwrap();
                            assert_eq!(snapshot.rows().len(), size(batch));
                            let title = batch.to_string();
                            assert!(snapshot.rows().iter().all(|row| row.title == title));
                            seen.fetch_add(1, Ordering::SeqCst);
                        }
                    }
                }
            });
        }
        for batch in 0..400 {
            let reply = publish(&publisher, batch_rows(batch));
            if batch % 3 == 0 {
                assert_eq!(block_on(reply), Ok(()));
            }
            if batch % 50 == 49 {
                core.disable(&launcher());
                assert!(core.catalog().sources.is_empty());
                publisher = enable(&core, demo::app_launcher());
            }
        }
        done.store(true, Ordering::SeqCst);
    });
    assert!(seen.load(Ordering::SeqCst) > 0);
}
