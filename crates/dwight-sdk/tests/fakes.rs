//! Exercises the adapter contract the way the core and App Launcher will use it.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::Duration,
};

use dwight_sdk::{
    apps::{AppTarget, AppsError, AppsEvent, InstallVersion, InstalledApps},
    clock::Clock,
    commit::CommitPermit,
    launch::{AppLauncher, CheckError, LaunchOutcome, SubmitError},
    testing::{
        apps::FakeApps,
        demo,
        launch::{FakeLauncher, OsReply},
    },
};
use tokio::{task::yield_now, time::timeout};

fn terminal() -> AppTarget {
    demo::apps().remove(0).target
}

fn permit_while(open: &Arc<AtomicBool>) -> CommitPermit {
    let open = Arc::clone(open);
    CommitPermit::new(move || open.swap(false, Ordering::SeqCst))
}

#[tokio::test]
async fn a_launch_reports_submission_and_completion_separately() {
    let launcher = FakeLauncher::default();
    launcher.completion.hold();

    let checked = launcher.check(terminal()).await.unwrap();
    assert!(launcher.launched().is_empty());

    let completion = checked
        .submit(CommitPermit::new(|| true))
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(launcher.launched(), [terminal()]);

    let completion = tokio::spawn(completion);
    yield_now().await;
    assert!(!completion.is_finished());

    let late = launcher.clone();
    std::thread::spawn(move || late.completion.release(0, LaunchOutcome::Failed))
        .join()
        .unwrap();
    assert_eq!(completion.await.unwrap(), LaunchOutcome::Failed);
}

#[tokio::test]
async fn an_operation_closed_while_queued_never_launches() {
    let launcher = FakeLauncher::default();
    launcher.queue.hold();
    let open = Arc::new(AtomicBool::new(true));

    let checked = launcher.check(terminal()).await.unwrap();
    let submission = tokio::spawn(checked.submit(permit_while(&open)));
    yield_now().await;
    assert_eq!(launcher.queue.calls(), 1);

    open.store(false, Ordering::SeqCst);
    launcher.queue.release(0, ());
    let error = submission.await.unwrap().err();
    assert_eq!(error, Some(SubmitError::NotCommitted));
    assert!(launcher.launched().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_reply_lost_after_commit_leaves_one_launch() {
    let launcher = FakeLauncher::default();
    launcher.submission.hold();
    let open = Arc::new(AtomicBool::new(true));

    let checked = launcher.check(terminal()).await.unwrap();
    let submission = checked.submit(permit_while(&open));
    assert!(timeout(Duration::from_secs(2), submission).await.is_err());

    assert!(!open.load(Ordering::SeqCst));
    assert_eq!(launcher.launched().len(), 1);
}

#[tokio::test]
async fn the_selected_copy_is_the_one_launched() {
    let second_editor = demo::apps().pop().unwrap().target;
    let launcher = FakeLauncher::default();
    launcher.submission.reply_with(OsReply::Lost);

    let checked = launcher.check(second_editor.clone()).await.unwrap();
    let result = checked.submit(CommitPermit::new(|| true)).await;
    assert_eq!(result.err(), Some(SubmitError::Unknown));
    assert_eq!(launcher.launched(), [second_editor]);
}

#[tokio::test]
async fn a_failed_check_offers_nothing_to_submit() {
    let launcher = FakeLauncher::default();
    launcher.check.reply_with(Err(CheckError::Stale));
    assert_eq!(
        launcher.check(terminal()).await.err(),
        Some(CheckError::Stale)
    );
}

#[tokio::test]
async fn held_listings_can_finish_out_of_order() {
    let apps = FakeApps::new(demo::apps());
    apps.list.hold();
    let first = tokio::spawn(apps.list());
    yield_now().await;
    let second = tokio::spawn(apps.list());
    yield_now().await;

    apps.list.release(1, Ok(Vec::new()));
    assert_eq!(second.await.unwrap(), Ok(Vec::new()));
    assert!(!first.is_finished());
    apps.list.release(0, Err(AppsError::Failed));
    assert_eq!(first.await.unwrap(), Err(AppsError::Failed));
}

#[tokio::test]
async fn a_watch_reports_from_when_it_resolves_until_it_is_dropped() {
    let apps = FakeApps::new(demo::apps());
    let changes = Arc::new(AtomicUsize::new(0));
    let overflows = Arc::new(AtomicUsize::new(0));
    let watch = apps.watch(Box::new({
        let (changes, overflows) = (Arc::clone(&changes), Arc::clone(&overflows));
        move |event| {
            let count = match event {
                AppsEvent::Changed => &changes,
                AppsEvent::Overflow => &overflows,
            };
            count.fetch_add(1, Ordering::SeqCst);
        }
    }));
    apps.emit(AppsEvent::Changed);

    let subscription = watch.await.unwrap();
    apps.emit(AppsEvent::Changed);
    apps.emit(AppsEvent::Overflow);
    drop(subscription);
    apps.emit(AppsEvent::Changed);

    assert_eq!(changes.load(Ordering::SeqCst), 1);
    assert_eq!(overflows.load(Ordering::SeqCst), 1);
    assert_eq!(apps.watchers(), 0);
}

#[test]
fn demo_is_repeatable_and_its_copies_are_distinct() {
    assert_eq!(demo::apps(), demo::apps());
    assert_eq!(demo::clock().now(), demo::clock().now());

    let editors: Vec<_> = demo::rows()
        .into_iter()
        .filter(|row| row.title == "Demo Editor")
        .collect();
    assert_eq!(editors.len(), 2);
    assert_ne!(editors[0].id, editors[1].id);
    assert_ne!(editors[0].subtitle, editors[1].subtitle);
}

#[test]
fn debug_output_shows_that_a_version_changed() {
    let mut digest = [0xff; 32];
    digest[..4].copy_from_slice(&[0x0a, 0x1b, 0x2c, 0x3d]);
    let version = InstallVersion::from_digest(digest);
    assert_eq!(format!("{version:?}"), "InstallVersion(0a1b2c3d)");
}

#[test]
fn debug_output_hides_names_and_locations() {
    let output = format!("{:?} {:?}", demo::apps(), demo::rows());
    for private in ["Applications", "Demo Editor", "Café"] {
        assert!(!output.contains(private), "{private} in {output}");
    }
}
