//! Runs the plugin against the real core with fake apps. The clock is paused, so delays are exact.

mod support;

use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::Duration,
};

use dwight_core::catalog::{LoadError, SourceState};
use dwight_sdk::{
    BoxFuture,
    apps::{AppsError, AppsEvent, InstalledApp, InstalledApps, Subscription},
    publish::{InvalidRows, PublishCatalog, PublishError, ScanToken, SourceRequest},
    row::Row,
    testing::{apps::FakeApps, demo},
};
use support::{Call, Host, Plugin, pass};

fn fewer_apps() -> Vec<InstalledApp> {
    demo::apps()[..4].to_vec()
}

/// A host whose first scan has been published, with its clock 1 ms after it.
async fn ready() -> (Host, Plugin) {
    let host = Host::new();
    let plugin = host.enable();
    pass(1).await;
    assert_eq!(host.rows(), Some(demo::rows()));
    assert_eq!((host.scans(), plugin.published()), (1, 1));
    (host, plugin)
}

/// Checks that disabling ends the task without waiting for any timer or reply.
async fn assert_stops(host: &Host, plugin: Plugin) {
    let scans = host.scans();
    let calls = plugin.calls();
    host.disable();
    pass(1).await;
    assert!(plugin.task.is_finished());
    assert_eq!(host.apps.watchers(), 0);
    pass(120_000).await;
    assert_eq!(host.scans(), scans);
    assert_eq!(plugin.calls(), calls);
    assert!(host.state().is_none());
}

#[tokio::test(start_paused = true)]
async fn listing_waits_for_the_watch() {
    let host = Host::new();
    host.apps.watch.hold();
    let plugin = host.enable();
    pass(100).await;
    assert_eq!((host.apps.watch.calls(), host.scans()), (1, 0));

    host.apps.watch.release(0, Ok(()));
    pass(1).await;
    assert_eq!((host.scans(), plugin.published()), (1, 1));
    assert_eq!(host.rows(), Some(demo::rows()));
}

#[tokio::test(start_paused = true)]
async fn a_burst_and_an_overflow_during_a_scan_cause_one_rescan_and_one_publication() {
    let host = Host::new();
    host.apps.list.hold();
    let plugin = host.enable();
    pass(10).await;
    for _ in 0..50 {
        host.apps.emit(AppsEvent::Changed);
        pass(5).await;
    }
    host.apps.emit(AppsEvent::Overflow);
    pass(299).await;
    assert_eq!(host.scans(), 1);
    pass(2).await;
    assert_eq!(host.scans(), 2);

    // What the first scan read before the changes must not appear, however late it arrives.
    host.apps.list.release(0, Ok(fewer_apps()));
    pass(1).await;
    assert_eq!(plugin.submitted(), 0);

    host.apps.list.release(1, Ok(demo::apps()));
    pass(10_000).await;
    assert_eq!(host.rows(), Some(demo::rows()));
    assert_eq!((host.scans(), plugin.submitted()), (2, 1));
    assert_eq!(plugin.published(), 1);
}

#[tokio::test(start_paused = true)]
async fn installs_moves_and_removals_during_a_scan_publish_only_the_final_list() {
    let (host, plugin) = ready().await;
    host.apps.list.hold();
    host.apps.emit(AppsEvent::Changed);

    let mut apps = demo::apps();
    let installed = apps.pop().unwrap();
    let steps = [
        apps.clone(),
        [apps.clone(), vec![installed.clone()]].concat(),
        {
            let mut moved = installed;
            moved.target.id = "demo-editor-moved".parse().unwrap();
            moved.location = "~/Applications/Tools".into();
            [apps.clone(), vec![moved]].concat()
        },
    ];
    for (scan, outdated) in (1..).zip(steps) {
        pass(301).await;
        assert_eq!(host.scans(), scan + 1);
        // The reply and the change arrive together, before the plugin sees either.
        host.apps.list.release(scan, Ok(outdated));
        host.apps.emit(AppsEvent::Changed);
        pass(1).await;
        assert_eq!(host.rows(), Some(demo::rows()));
    }
    pass(301).await;
    host.apps.list.release(4, Ok(fewer_apps()));
    pass(1).await;
    assert_eq!(host.rows().unwrap().len(), 4);
    assert_eq!(plugin.published(), 2);
    assert_eq!(host.core.catalog().generation, 2);
}

#[tokio::test(start_paused = true)]
async fn a_burst_while_idle_causes_one_scan_once_it_ends() {
    let (host, plugin) = ready().await;
    host.apps.list.reply_with(Ok(fewer_apps()));
    for _ in 0..10 {
        host.apps.emit(AppsEvent::Changed);
        pass(100).await;
    }
    pass(199).await;
    assert_eq!(host.scans(), 1);
    pass(2).await;
    assert_eq!((host.scans(), plugin.published()), (2, 2));
    assert_eq!(host.rows().unwrap().len(), 4);
    pass(60_000).await;
    assert_eq!(host.scans(), 2);
}

#[tokio::test(start_paused = true)]
async fn continuous_churn_never_publishes_a_dirty_scan_and_scans_at_a_bounded_rate() {
    let (host, plugin) = ready().await;
    host.apps.list.hold();
    host.apps.emit(AppsEvent::Changed);
    for _ in 0..19 {
        pass(100).await;
        host.apps.emit(AppsEvent::Changed);
    }
    pass(99).await;
    assert_eq!(host.scans(), 1);
    pass(2).await;
    assert_eq!(
        host.scans(),
        2,
        "the cap starts a scan 2 s after the first event"
    );

    // A scan outlives the 100 ms between events, so each one is overtaken.
    for _ in 0..600 {
        host.apps.emit(AppsEvent::Changed);
        pass(100).await;
    }
    let scans = host.scans();
    assert!((28..=32).contains(&scans), "{scans} scans in 62 s");
    assert_eq!(plugin.submitted(), 1);
    assert_eq!(host.rows(), Some(demo::rows()));

    host.apps.list.reply_with(Ok(fewer_apps()));
    pass(2_000).await;
    let last = host.scans() - 1;
    assert_eq!(last, scans);
    host.apps.list.release(last, Ok(fewer_apps()));
    pass(10_000).await;
    assert_eq!((host.scans(), plugin.submitted()), (scans + 1, 2));
    assert_eq!(host.rows().unwrap().len(), 4);
}

#[tokio::test(start_paused = true)]
async fn a_change_between_submitting_and_the_swap_discards_the_batch() {
    for prepared in [false, true] {
        let (host, plugin) = ready().await;
        host.worker.hold();
        host.apps.list.reply_with(Ok(fewer_apps()));
        host.apps.emit(AppsEvent::Changed);
        pass(301).await;
        assert_eq!(plugin.submitted(), 2);
        if prepared {
            assert!(host.worker.step());
        }

        // No await between the event and the swap, so the plugin cannot have reacted yet.
        host.apps.emit(AppsEvent::Changed);
        host.worker.release();
        assert_eq!(host.rows(), Some(demo::rows()));

        pass(301).await;
        assert_eq!((host.scans(), plugin.submitted()), (3, 3));
        assert_eq!(host.rows().unwrap().len(), 4);
    }
}

#[tokio::test(start_paused = true)]
async fn disabling_ends_the_task_and_the_watch_from_any_state() {
    let host = Host::new();
    host.apps.watch.hold();
    let watching = host.enable();
    pass(1).await;
    assert_eq!(host.apps.watch.calls(), 1);
    assert_stops(&host, watching).await;

    let host = Host::new();
    host.apps.list.hold();
    let scanning = host.enable();
    pass(1).await;
    assert_eq!(host.scans(), 1);
    assert_stops(&host, scanning).await;

    let host = Host::new();
    host.apps.list.reply_with(Err(AppsError::Failed));
    let retrying = host.enable();
    pass(1).await;
    assert_eq!(retrying.calls(), [Call::Fail(AppsError::Failed)]);
    assert_stops(&host, retrying).await;

    let host = Host::new();
    host.worker.hold();
    let publishing = host.enable();
    pass(1).await;
    assert_eq!(publishing.calls(), [Call::Publish { rows: 6 }]);
    assert_stops(&host, publishing).await;

    let (host, idle) = ready().await;
    assert_stops(&host, idle).await;

    let (host, settling) = ready().await;
    host.apps.emit(AppsEvent::Changed);
    pass(1).await;
    assert_stops(&host, settling).await;
}

#[tokio::test(start_paused = true)]
async fn only_a_new_registration_restores_rows_after_a_disable() {
    let (host, old) = ready().await;
    host.worker.hold();
    host.apps.list.reply_with(Ok(fewer_apps()));
    host.apps.emit(AppsEvent::Changed);
    pass(301).await;
    assert_eq!(old.submitted(), 2);
    assert!(host.worker.step());

    host.disable();
    assert!(host.state().is_none());
    host.apps.list.hold();
    let new = host.enable();
    assert_ne!(new.id, old.id);
    host.worker.release();
    pass(1).await;
    assert!(matches!(host.state(), Some(SourceState::Indexing)));
    assert!(old.task.is_finished());
    assert_eq!(old.published(), 1);

    host.apps.list.release(host.scans() - 1, Ok(demo::apps()));
    pass(1).await;
    assert_eq!(host.rows(), Some(demo::rows()));
    assert_eq!(new.published(), 1);
}

#[tokio::test(start_paused = true)]
async fn failed_scans_back_off_and_keep_the_published_rows() {
    let (host, plugin) = ready().await;
    host.apps.list.reply_with(Err(AppsError::PermissionDenied));
    host.apps.emit(AppsEvent::Changed);
    pass(301).await;
    assert_eq!(host.scans(), 2);
    for (scans, seconds) in (2..).zip([1, 2, 4, 8, 16, 32].into_iter().chain([60; 30])) {
        pass(seconds * 1_000 - 2).await;
        assert_eq!(host.scans(), scans, "{seconds} s");
        pass(2).await;
        assert_eq!(host.scans(), scans + 1, "{seconds} s");
    }
    assert_eq!(host.rows(), Some(demo::rows()));
    assert_eq!(plugin.submitted(), 1);
    let failed = Call::Fail(AppsError::PermissionDenied);
    let reported = plugin
        .calls()
        .iter()
        .filter(|call| **call == failed)
        .count();
    assert_eq!(reported, host.scans() - 1);

    host.apps.list.reply_with(Ok(fewer_apps()));
    pass(60_000).await;
    assert_eq!(host.rows().unwrap().len(), 4);

    // A success starts the delays over.
    host.apps.list.reply_with(Err(AppsError::Failed));
    host.apps.emit(AppsEvent::Changed);
    pass(301).await;
    let scans = host.scans();
    pass(1_000).await;
    assert_eq!(host.scans(), scans + 1);
}

#[tokio::test(start_paused = true)]
async fn a_failed_watch_is_reported_and_retried_like_a_failed_scan() {
    let host = Host::new();
    host.apps.watch.reply_with(Err(AppsError::PermissionDenied));
    let plugin = host.enable();
    pass(1).await;
    assert!(matches!(
        host.state(),
        Some(SourceState::Failed(LoadError::Scan(
            AppsError::PermissionDenied
        )))
    ));
    pass(1_000).await;
    assert_eq!((host.apps.watch.calls(), host.scans()), (2, 0));

    host.apps.watch.reply_with(Ok(()));
    pass(1_998).await;
    assert_eq!(host.apps.watch.calls(), 2);
    pass(2).await;
    assert_eq!((host.apps.watch.calls(), host.scans()), (3, 1));
    assert_eq!(host.apps.watchers(), 1);
    assert_eq!(plugin.published(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_scan_that_failed_because_apps_changed_is_not_reported() {
    let host = Host::new();
    host.apps.list.hold();
    let plugin = host.enable();
    pass(1).await;
    host.apps.list.release(0, Err(AppsError::Failed));
    host.apps.emit(AppsEvent::Changed);
    pass(301).await;
    host.apps.list.release(1, Ok(demo::apps()));
    pass(1).await;
    assert_eq!(
        plugin.calls(),
        [Call::Publish { rows: 6 }, Call::Reply(Ok(()))]
    );
}

/// Changes while it answers, as if the watcher's thread ran between two steps of the plugin.
struct ChangesWhileAnswering {
    apps: FakeApps,
    answers: Mutex<VecDeque<Result<Vec<InstalledApp>, AppsError>>>,
}

impl InstalledApps for ChangesWhileAnswering {
    fn list(&self) -> BoxFuture<Result<Vec<InstalledApp>, AppsError>> {
        let Some(answer) = self.answers.lock().unwrap().pop_front() else {
            return self.apps.list();
        };
        self.apps.emit(AppsEvent::Changed);
        Box::pin(async { answer })
    }

    fn watch(
        &self,
        on_event: Box<dyn Fn(AppsEvent) + Send + Sync>,
    ) -> BoxFuture<Result<Subscription, AppsError>> {
        self.apps.watch(on_event)
    }
}

#[tokio::test(start_paused = true)]
async fn a_change_noticed_only_after_the_scan_replied_causes_a_rescan() {
    for (answer, expected) in [
        (Err(AppsError::Failed), vec![]),
        (
            Ok(fewer_apps()),
            vec![
                Call::Publish { rows: 4 },
                Call::Reply(Err(PublishError::Dirty)),
            ],
        ),
    ] {
        let host = Host::new();
        let apps = Arc::new(ChangesWhileAnswering {
            apps: FakeApps::new(demo::apps()),
            answers: Mutex::new([answer].into()),
        });
        let plugin = host.enable_with(apps.clone());
        pass(1).await;
        assert_eq!(plugin.calls(), expected);
        assert!(matches!(host.state(), Some(SourceState::Indexing)));
        pass(310).await;
        assert_eq!(apps.apps.list.calls(), 1);
        assert_eq!(host.rows(), Some(demo::rows()));
    }
}

/// Accepts every batch, and the apps change just after the first is shown.
struct ChangesAfterAccepting {
    apps: Arc<FakeApps>,
    accepted: Arc<AtomicUsize>,
}

impl PublishCatalog for ChangesAfterAccepting {
    fn publish(&self, _: Vec<Row>, scan: ScanToken) -> BoxFuture<Result<(), PublishError>> {
        assert!(scan.is_clean());
        if self.accepted.fetch_add(1, Ordering::SeqCst) == 0 {
            self.apps.emit(AppsEvent::Changed);
        }
        Box::pin(async { Ok(()) })
    }

    fn fail(&self, error: AppsError) {
        panic!("{error}");
    }

    fn next_request(&self) -> BoxFuture<SourceRequest> {
        Box::pin(std::future::pending())
    }
}

#[tokio::test(start_paused = true)]
async fn a_change_between_the_swap_and_its_reply_is_not_lost() {
    let apps = Arc::new(FakeApps::new(demo::apps()));
    let accepted = Arc::<AtomicUsize>::default();
    let catalog = ChangesAfterAccepting {
        apps: apps.clone(),
        accepted: accepted.clone(),
    };
    let task = tokio::spawn(dwight_app_launcher::run(apps.clone(), catalog));
    pass(10_000).await;
    assert_eq!(apps.list.calls(), 2);
    assert_eq!(accepted.load(Ordering::SeqCst), 2);
    task.abort();
}

/// Reports an event from every new watch before the watch is ready.
struct EventWhileWatching(FakeApps);

impl InstalledApps for EventWhileWatching {
    fn list(&self) -> BoxFuture<Result<Vec<InstalledApp>, AppsError>> {
        self.0.list()
    }

    fn watch(
        &self,
        on_event: Box<dyn Fn(AppsEvent) + Send + Sync>,
    ) -> BoxFuture<Result<Subscription, AppsError>> {
        on_event(AppsEvent::Overflow);
        let watch = self.0.watch(on_event);
        Box::pin(async {
            pass(10).await;
            watch.await
        })
    }
}

#[tokio::test(start_paused = true)]
async fn an_event_before_the_watch_is_ready_interrupts_nothing() {
    let host = Host::new();
    let apps = Arc::new(EventWhileWatching(FakeApps::new(demo::apps())));
    let plugin = host.enable_with(apps.clone());
    pass(11).await;
    assert_eq!(host.rows(), Some(demo::rows()));
    pass(10_000).await;
    assert_eq!((apps.0.watch.calls(), apps.0.list.calls()), (1, 1));
    assert_eq!(plugin.submitted(), 1);
}

/// Refuses the first batch as dirty, then stalls the task for longer than the cap.
struct StallsAfterDirty {
    apps: Arc<FakeApps>,
    batches: AtomicUsize,
    stalled: AtomicBool,
}

impl PublishCatalog for StallsAfterDirty {
    fn publish(&self, _: Vec<Row>, scan: ScanToken) -> BoxFuture<Result<(), PublishError>> {
        let first = self.batches.fetch_add(1, Ordering::SeqCst) == 0;
        if first {
            self.apps.emit(AppsEvent::Changed);
        }
        assert_eq!(scan.is_clean(), !first);
        Box::pin(async move {
            if first {
                Err(PublishError::Dirty)
            } else {
                Ok(())
            }
        })
    }

    fn fail(&self, error: AppsError) {
        panic!("{error}");
    }

    fn next_request(&self) -> BoxFuture<SourceRequest> {
        let stall =
            self.batches.load(Ordering::SeqCst) == 1 && !self.stalled.swap(true, Ordering::SeqCst);
        Box::pin(async move {
            if stall {
                tokio::time::advance(Duration::from_millis(2_100)).await;
            }
            std::future::pending().await
        })
    }
}

#[tokio::test(start_paused = true)]
async fn the_cap_counts_from_the_dirty_reply() {
    let apps = Arc::new(FakeApps::new(demo::apps()));
    let catalog = StallsAfterDirty {
        apps: apps.clone(),
        batches: AtomicUsize::new(0),
        stalled: AtomicBool::new(false),
    };
    let task = tokio::spawn(dwight_app_launcher::run(apps.clone(), catalog));
    pass(1).await;
    pass(1).await;
    assert_eq!(apps.list.calls(), 2);
    task.abort();
}

#[tokio::test(start_paused = true)]
async fn an_unsupported_system_is_not_retried_on_a_timer() {
    let host = Host::new();
    host.apps
        .watch
        .reply_with(Err(AppsError::UnsupportedPlatform));
    let plugin = host.enable();
    pass(3_600_000).await;
    assert_eq!(host.apps.watch.calls(), 1);
    assert_stops(&host, plugin).await;
}

#[tokio::test(start_paused = true)]
async fn a_lost_reply_counts_as_a_failure_after_the_deadline() {
    let host = Host::new();
    host.apps.watch.hold();
    let plugin = host.enable();
    pass(29_999).await;
    assert!(plugin.calls().is_empty());
    pass(2).await;
    assert_eq!(plugin.calls(), [Call::Fail(AppsError::Failed)]);
    pass(1_000).await;
    host.apps.watch.release(1, Ok(()));

    host.apps.list.hold();
    pass(30_001).await;
    assert_eq!(plugin.calls().len(), 2);
    pass(2_000).await;
    host.apps.list.release(1, Ok(demo::apps()));
    pass(1).await;
    assert_eq!(plugin.published(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_refresh_scans_at_once_from_any_state() {
    let (host, idle) = ready().await;
    host.apps.list.reply_with(Ok(fewer_apps()));
    for _ in 0..5 {
        host.core.request_refresh(idle.id);
    }
    pass(1).await;
    assert_eq!((host.scans(), idle.published()), (2, 2));
    assert_eq!(host.rows().unwrap().len(), 4);

    // While waiting for a burst to end.
    host.apps.emit(AppsEvent::Changed);
    pass(1).await;
    host.core.request_refresh(idle.id);
    pass(1).await;
    assert_eq!(host.scans(), 3);
    pass(10_000).await;
    assert_eq!(host.scans(), 3);

    // While waiting to retry.
    host.apps.list.reply_with(Err(AppsError::Failed));
    host.core.request_refresh(idle.id);
    pass(1).await;
    assert_eq!(host.scans(), 4);
    host.apps.list.reply_with(Ok(demo::apps()));
    host.core.request_refresh(idle.id);
    pass(1).await;
    assert_eq!(host.scans(), 5);
    assert_eq!(host.rows(), Some(demo::rows()));
    pass(10_000).await;
    assert_eq!(host.scans(), 5);

    // During a scan, which may already have read what the user has since fixed.
    host.apps.list.hold();
    host.core.request_refresh(idle.id);
    pass(1).await;
    host.core.request_refresh(idle.id);
    pass(1).await;
    assert_eq!(host.scans(), 7);
    host.apps.list.release(5, Err(AppsError::Failed));
    host.apps.list.release(6, Ok(fewer_apps()));
    pass(1).await;
    assert_eq!(host.rows().unwrap().len(), 4);
    assert_eq!(idle.calls().last(), Some(&Call::Reply(Ok(()))));
}

#[tokio::test(start_paused = true)]
async fn a_refresh_during_a_publication_still_scans_again() {
    let host = Host::new();
    host.worker.hold();
    let plugin = host.enable();
    pass(1).await;
    assert_eq!(plugin.submitted(), 1);
    host.apps.list.reply_with(Ok(fewer_apps()));
    host.core.request_refresh(plugin.id);
    pass(1).await;
    assert_eq!((host.scans(), plugin.submitted()), (2, 2));
    host.worker.release();
    pass(1).await;
    assert_eq!(host.rows().unwrap().len(), 4);
}

#[tokio::test(start_paused = true)]
async fn a_refused_batch_waits_for_a_change() {
    let host = Host::new();
    let twice = [demo::apps(), demo::apps()].concat();
    host.apps.list.reply_with(Ok(twice));
    let plugin = host.enable();
    pass(3_600_000).await;
    let refused = Err(PublishError::Invalid(InvalidRows::DuplicateItem));
    assert_eq!(
        plugin.calls(),
        [Call::Publish { rows: 12 }, Call::Reply(refused)]
    );

    host.apps.list.reply_with(Ok(demo::apps()));
    host.apps.emit(AppsEvent::Changed);
    pass(301).await;
    assert_eq!(host.rows(), Some(demo::rows()));
}

#[tokio::test(start_paused = true)]
async fn dropping_the_task_drops_the_watch() {
    let (host, plugin) = ready().await;
    assert_eq!(host.apps.watchers(), 1);
    plugin.task.abort();
    pass(1).await;
    assert_eq!(host.apps.watchers(), 0);
}
