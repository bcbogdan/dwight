//! Launches with a fake desktop. `scripts/qualify-launch.sh` covers the real one.

use std::{
    mem,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

use dwight_sdk::{
    apps::AppTarget,
    commit::CommitPermit,
    launch::{AppLauncher, CheckError, CheckedApp, Completion, LaunchOutcome, SubmitError},
};

use super::*;
use crate::macos::launch::{OnReply, Reply, Workspace};

type MainJob = Box<dyn FnOnce() + Send>;

#[derive(Default)]
pub struct FakeWorkspace(Arc<Mutex<State>>);

#[derive(Default)]
struct State {
    running: Vec<Option<PathBuf>>,
    /// Keeps main-thread jobs until the test runs them.
    hold_main: bool,
    main: Vec<MainJob>,
    /// Answers before the OS call returns.
    answer_early: Option<Reply>,
    opened: Vec<PathBuf>,
    replies: Vec<OnReply>,
    log: Vec<&'static str>,
}

impl Workspace for FakeWorkspace {
    fn running(&self, _: &str) -> Vec<Option<PathBuf>> {
        self.0.lock().unwrap().running.clone()
    }

    fn on_main_thread(&self, job: MainJob) {
        let mut state = self.0.lock().unwrap();
        if state.hold_main {
            state.main.push(job);
        } else {
            drop(state);
            job();
        }
    }

    fn prepare(&self, app: &Path, on_reply: OnReply) -> Option<Box<dyn FnOnce()>> {
        self.0.lock().unwrap().log.push("prepare");
        let (state, app) = (Arc::clone(&self.0), app.to_owned());
        Some(Box::new(move || {
            let mut state = state.lock().unwrap();
            state.log.push("open");
            state.opened.push(app);
            match state.answer_early.take() {
                Some(reply) => {
                    drop(state);
                    on_reply(reply);
                }
                None => state.replies.push(on_reply),
            }
        }))
    }
}

struct Desktop {
    fixtures: Scratch,
    apps: NativeApps,
    state: Arc<Mutex<State>>,
}

impl Desktop {
    fn new() -> Self {
        let fixtures = Scratch::fixtures();
        for stub in [
            "Applications/Demo Editor.app/Contents/MacOS/stub",
            "Home/Applications/Demo Editor.app/Contents/MacOS/stub",
            "Applications/TextEdit.app/Contents/MacOS/stub",
            "Store/v1/Linked.app/Contents/MacOS/stub",
            "Store/v2/Linked.app/Contents/MacOS/stub",
        ] {
            fs::set_permissions(fixtures.at(stub), fs::Permissions::from_mode(0o755)).unwrap();
        }
        let state = Arc::<Mutex<State>>::default();
        let workspace = Arc::new(FakeWorkspace(Arc::clone(&state)));
        let apps = NativeApps::with(roots(Some(&fixtures.0)), workspace).unwrap();
        Self {
            fixtures,
            apps,
            state,
        }
    }

    async fn target(&self, name: &str, location: &str) -> AppTarget {
        let apps = self.apps.list().await.unwrap();
        let app = apps
            .into_iter()
            .find(|app| app.name == name && app.location == location);
        app.unwrap().target
    }

    async fn submit(&self, target: AppTarget) -> Result<Completion, SubmitError> {
        let checked = self
            .apps
            .check(target)
            .await
            .unwrap_or_else(|error| panic!("{error}"));
        checked.submit(CommitPermit::new(|| true)).await
    }

    fn opened(&self) -> Vec<PathBuf> {
        self.state.lock().unwrap().opened.clone()
    }

    fn reply(&self, reply: Reply) {
        let on_reply = self.state.lock().unwrap().replies.remove(0);
        // AppKit answers on a queue of its own.
        std::thread::spawn(move || on_reply(reply)).join().unwrap();
    }

    async fn refuses(&self, target: AppTarget, expected: CheckError) {
        assert_eq!(self.apps.check(target).await.err(), Some(expected));
        assert!(self.opened().is_empty());
    }
}

const SHARED: &str = "Applications/Demo Editor.app";
const HOME: &str = "Home/Applications/Demo Editor.app";

#[tokio::test]
async fn opens_only_the_chosen_copy() {
    let desktop = Desktop::new();
    let target = desktop.target("Demo Editor", "~/Applications").await;
    desktop.state.lock().unwrap().running = vec![Some(desktop.fixtures.at(SHARED))];
    let completion = desktop.submit(target).await.ok().unwrap();
    let home = desktop.fixtures.at(HOME);
    assert_eq!(desktop.opened(), std::slice::from_ref(&home));
    desktop.reply(Reply::Opened(Some(home)));
    assert_eq!(completion.await, LaunchOutcome::Opened);
}

#[tokio::test]
async fn submission_does_not_wait_for_the_app_and_completion_says_what_happened() {
    let desktop = Desktop::new();
    let target = desktop.target("Demo Editor", "~/Applications").await;
    let at = |path: &str| Some(desktop.fixtures.at(path));
    let home = desktop.fixtures.at(HOME);
    // The same folder through a firmlink.
    let other_spelling = Path::new("/System/Volumes/Data").join(home.strip_prefix("/").unwrap());
    assert!(other_spelling.exists());
    // As if the copy that opened had been replaced by a link to the right one.
    let link = desktop.fixtures.at("wrong copy.app");
    symlink(&home, &link).unwrap();
    let translocated = |name: &str| {
        let folder = Path::new("/private/var/folders/x/T/AppTranslocation/1/d");
        Reply::Opened(Some(folder.join(name)))
    };
    for (reply, outcome) in [
        (Reply::Opened(at(HOME)), LaunchOutcome::Opened),
        (Reply::Opened(Some(other_spelling)), LaunchOutcome::Opened),
        (Reply::Opened(Some(link.join(""))), LaunchOutcome::Failed),
        (Reply::Opened(Some(link)), LaunchOutcome::Failed),
        (Reply::Opened(at(SHARED)), LaunchOutcome::Failed),
        (Reply::Opened(at("gone.app")), LaunchOutcome::Failed),
        (Reply::Refused, LaunchOutcome::Failed),
        (Reply::Opened(None), LaunchOutcome::Unobservable),
        (translocated("Demo Editor.app"), LaunchOutcome::Unobservable),
        (translocated("Other.app"), LaunchOutcome::Failed),
    ] {
        let mut completion = tokio::spawn(desktop.submit(target.clone()).await.ok().unwrap());
        assert!(
            timeout(Duration::from_millis(20), &mut completion)
                .await
                .is_err()
        );
        desktop.reply(reply);
        assert_eq!(completion.await.unwrap(), outcome);
    }
}

#[tokio::test]
async fn a_linked_app_may_be_reported_by_either_path() {
    let desktop = Desktop::new();
    let target = desktop.target("Linked", "/Applications").await;
    for path in ["Applications/Linked.app", "Store/v1/Linked.app"] {
        let completion = desktop.submit(target.clone()).await.ok().unwrap();
        desktop.reply(Reply::Opened(Some(desktop.fixtures.at(path))));
        assert_eq!(completion.await, LaunchOutcome::Opened, "{path}");
    }
}

#[tokio::test]
async fn a_handler_that_is_never_called_is_unobservable() {
    let desktop = Desktop::new();
    let target = desktop.target("TextEdit", "/Applications").await;
    let completion = desktop.submit(target).await.ok().unwrap();
    desktop.state.lock().unwrap().replies.clear();
    assert_eq!(completion.await, LaunchOutcome::Unobservable);
}

#[tokio::test]
async fn an_immediate_refusal_fails_the_submission() {
    let desktop = Desktop::new();
    let target = desktop.target("TextEdit", "/Applications").await;
    desktop.state.lock().unwrap().answer_early = Some(Reply::Refused);
    assert_eq!(
        desktop.submit(target.clone()).await.err(),
        Some(SubmitError::Refused)
    );
    // Another copy opening is not a refusal: something did launch.
    let other = Reply::Opened(Some(desktop.fixtures.at(HOME)));
    desktop.state.lock().unwrap().answer_early = Some(other);
    let completion = desktop.submit(target).await.ok().unwrap();
    assert_eq!(completion.await, LaunchOutcome::Failed);
}

#[tokio::test]
async fn a_changed_app_is_stale_and_nothing_opens() {
    let desktop = Desktop::new();
    let editor = desktop.target("TextEdit", "/Applications").await;
    let linked = desktop.target("Linked", "/Applications").await;
    let demo = desktop.target("Demo Editor", "~/Applications").await;

    // Rebound to an ID that no listing has returned.
    let unknown = AppTarget {
        id: "mac-unknown".parse().unwrap(),
        ..editor.clone()
    };
    desktop.refuses(unknown, CheckError::Stale).await;
    let swapped = AppTarget {
        version: linked.version,
        ..editor.clone()
    };
    desktop.refuses(swapped, CheckError::Stale).await;

    let (path, aside) = (
        desktop.fixtures.at("Applications/TextEdit.app"),
        desktop.fixtures.at("aside"),
    );
    fs::rename(&path, &aside).unwrap();
    desktop.refuses(editor.clone(), CheckError::Stale).await;
    run(
        "cp",
        &["-Rp", aside.to_str().unwrap(), path.to_str().unwrap()],
    );
    desktop.refuses(editor, CheckError::Stale).await;

    // The old target still exists, unchanged, but the link the user chose leads elsewhere.
    desktop.fixtures.retarget("opt/linked", "../Store/v2");
    desktop.refuses(linked, CheckError::Stale).await;

    fs::remove_dir_all(desktop.fixtures.at(HOME)).unwrap();
    desktop.target("TextEdit", "/Applications").await;
    desktop.refuses(demo, CheckError::Stale).await;
}

#[tokio::test]
async fn an_app_that_would_get_another_id_is_stale() {
    let desktop = Desktop::new();
    let target = desktop.target("TextEdit", "/Applications").await;
    let app = desktop.fixtures.at("Applications/TextEdit.app");

    // Same length and modification time, so that the version stays the same.
    let info = app.join("Contents/Info.plist");
    let modified = fs::metadata(&info).unwrap().modified().unwrap();
    let text = fs::read_to_string(&info).unwrap();
    let write = |text: &str| {
        fs::write(&info, text).unwrap();
        fs::File::options()
            .write(true)
            .open(&info)
            .unwrap()
            .set_modified(modified)
            .unwrap();
    };
    write(&text.replace("com.example.textedit", "com.example.textedix"));
    desktop.refuses(target.clone(), CheckError::Stale).await;
    write(&text);
    assert!(desktop.apps.check(target.clone()).await.is_ok());

    fs::rename(&app, desktop.fixtures.at("Applications/TEXTEDIT.app")).unwrap();
    desktop.refuses(target, CheckError::Stale).await;
}

#[tokio::test]
async fn unusual_names_and_links_are_not_mistaken_for_changes() {
    let desktop = Desktop::new();
    let original = desktop.fixtures.at("Applications/TextEdit.app");
    // Decomposed on disk, as older file systems and some archives leave them.
    let folder = desktop.fixtures.at("Applications/Cafe\u{301}");
    fs::create_dir(&folder).unwrap();
    let copy = folder.join("E\u{301}diteur.app");
    run(
        "cp",
        &["-Rp", original.to_str().unwrap(), copy.to_str().unwrap()],
    );
    symlink(&folder, desktop.fixtures.at("Applications/Link")).unwrap();
    let apps = desktop.apps.list().await.unwrap();
    let launchable = ["TextEdit", "Linked", "Demo Editor"];
    let mut nested = 0;
    for app in apps {
        let is_nested = app.location.contains("Caf") || app.location.contains("Link");
        nested += usize::from(is_nested);
        if is_nested || launchable.contains(&app.name.as_str()) {
            let check = desktop.apps.check(app.target).await;
            assert!(check.is_ok(), "{} in {}", app.name, app.location);
        }
    }
    assert!(nested > 0);
}

#[tokio::test]
async fn an_app_that_cannot_run_is_refused() {
    let desktop = Desktop::new();
    let target = desktop.target("Terminal", "/Applications").await;
    desktop.refuses(target, CheckError::NotLaunchable).await;
}

#[tokio::test]
async fn copies_macos_cannot_tell_apart_are_refused() {
    let desktop = Desktop::new();
    desktop.state.lock().unwrap().running = vec![None];
    let copy = desktop.target("Demo Editor", "~/Applications").await;
    desktop.refuses(copy, CheckError::NotLaunchable).await;
    let only_copy = desktop.target("TextEdit", "/Applications").await;
    assert!(desktop.apps.check(only_copy).await.is_ok());
}

#[tokio::test]
async fn the_permit_is_redeemed_on_the_main_thread_right_before_the_call() {
    let desktop = Desktop::new();
    let target = desktop.target("TextEdit", "/Applications").await;
    desktop.state.lock().unwrap().hold_main = true;
    let run_main = || {
        let jobs = mem::take(&mut desktop.state.lock().unwrap().main);
        jobs.into_iter().for_each(|job| job());
    };
    let permit = |allow: bool| {
        let state = Arc::clone(&desktop.state);
        CommitPermit::new(move || {
            state.lock().unwrap().log.push("commit");
            allow
        })
    };
    let check = async || desktop.apps.check(target.clone()).await.ok().unwrap();

    let submission = check().await.submit(permit(true));
    assert!(desktop.state.lock().unwrap().log.is_empty());
    run_main();
    assert!(submission.await.is_ok());
    assert_eq!(
        mem::take(&mut desktop.state.lock().unwrap().log),
        ["prepare", "commit", "open"]
    );

    // The core closed the operation while it was queued.
    let submission = check().await.submit(permit(false));
    run_main();
    assert_eq!(submission.await.err(), Some(SubmitError::NotCommitted));
    assert_eq!(
        mem::take(&mut desktop.state.lock().unwrap().log),
        ["prepare", "commit"]
    );

    drop(check().await.submit(permit(true)));
    run_main();
    let lost = check().await.submit(permit(true));
    desktop.state.lock().unwrap().main.clear();
    assert_eq!(lost.await.err(), Some(SubmitError::NotCommitted));
    assert!(desktop.state.lock().unwrap().log.is_empty());
}

#[tokio::test]
async fn a_launch_closed_while_the_main_thread_is_stalled_never_happens() {
    let desktop = Desktop::new();
    let target = desktop.target("TextEdit", "/Applications").await;
    desktop.state.lock().unwrap().hold_main = true;
    let open = Arc::new(AtomicBool::new(true));
    let check = async || desktop.apps.check(target.clone()).await.ok().unwrap();
    let submit = |checked: Box<dyn CheckedApp>| {
        open.store(true, Ordering::SeqCst);
        let is_open = Arc::clone(&open);
        checked.submit(CommitPermit::new(move || {
            is_open.swap(false, Ordering::SeqCst)
        }))
    };
    let resume_main = || {
        let jobs = mem::take(&mut desktop.state.lock().unwrap().main);
        assert_eq!(jobs.len(), 1);
        jobs.into_iter().for_each(|job| job());
    };

    // The deadline passes: the core closes the operation, then drops the future.
    let mut submission = submit(check().await);
    let deadline = timeout(Duration::from_millis(50), &mut submission).await;
    assert!(deadline.is_err());
    open.store(false, Ordering::SeqCst);
    drop(submission);
    resume_main();
    assert!(desktop.opened().is_empty());

    // Cancelled while the caller still listens, so only the permit can prevent the launch.
    let submission = submit(check().await);
    open.store(false, Ordering::SeqCst);
    resume_main();
    assert_eq!(submission.await.err(), Some(SubmitError::NotCommitted));
    assert!(desktop.opened().is_empty());

    // The same path does launch when nothing closed it.
    let submission = submit(check().await);
    resume_main();
    assert!(submission.await.is_ok());
    assert_eq!(desktop.opened().len(), 1);
}

#[tokio::test]
async fn a_check_does_not_wait_for_a_scan() {
    let desktop = Desktop::new();
    let target = desktop.target("TextEdit", "/Applications").await;
    let (release, gate) = mpsc::channel::<()>();
    desktop
        .apps
        .jobs
        .send(Box::new(move |_| {
            let _ = gate.recv();
        }))
        .ok()
        .unwrap();
    let list = desktop.apps.list();
    let check = timeout(Duration::from_secs(10), desktop.apps.check(target)).await;
    assert!(check.expect("the check waited for the scan").is_ok());
    release.send(()).unwrap();
    assert!(list.await.is_ok());
}
