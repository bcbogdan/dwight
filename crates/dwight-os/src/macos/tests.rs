//! Uses real files and real FSEvents on folders from `scripts/make-app-fixtures.sh`.

use std::{
    collections::HashMap,
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use dwight_sdk::apps::{AppId, AppsError, AppsEvent, InstalledApp, InstalledApps};
use tokio::{sync::mpsc, time::timeout};

use super::{
    NativeApps,
    scan::{roots, scan},
};

/// A folder deleted after the test.
pub struct Scratch(pub PathBuf);

impl Scratch {
    fn path(name: &str) -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let temp = std::env::temp_dir().canonicalize().unwrap();
        temp.join(format!("dwight-os-{name}-{}-{number}", std::process::id()))
    }

    pub fn new(name: &str) -> Self {
        let path = Self::path(name);
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn fixtures() -> Self {
        let path = Self::path("fixtures");
        let script =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/make-app-fixtures.sh");
        let output = Command::new(script).arg(&path).output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        Self(path)
    }

    fn at(&self, path: &str) -> PathBuf {
        self.0.join(path)
    }

    fn list(&self, language: &str) -> Vec<InstalledApp> {
        scan(&roots(Some(&self.0)), &[language.into()], &|| false)
            .unwrap()
            .apps
    }

    fn by_id(&self) -> HashMap<AppId, InstalledApp> {
        self.list("en")
            .into_iter()
            .map(|app| (app.target.id.clone(), app))
            .collect()
    }

    fn retarget(&self, link: &str, target: &str) {
        fs::remove_file(self.at(link)).unwrap();
        symlink(target, self.at(link)).unwrap();
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn named<'a>(apps: &'a [InstalledApp], name: &str) -> &'a InstalledApp {
    apps.iter()
        .find(|app| app.name == name)
        .unwrap_or_else(|| panic!("{name} is missing"))
}

fn run(program: &str, args: &[&str]) {
    assert!(Command::new(program).args(args).status().unwrap().success());
}

#[test]
fn lists_each_visible_app_once() {
    let fixtures = Scratch::fixtures();
    let mut apps: Vec<_> = fixtures
        .list("en")
        .into_iter()
        .map(|app| format!("{} in {}", app.name, app.location))
        .collect();
    apps.sort();
    assert_eq!(
        apps,
        [
            "Agent in /Applications",
            "Café Notes in ~/Applications",
            "Demo Editor copy in /Applications",
            "Demo Editor in /Applications",
            "Demo Editor in ~/Applications",
            "Finder in /System/Library/CoreServices",
            "Linked in /Applications",
            "Localized in /Applications",
            "Phone Demo in /Applications",
            "Safari in /Applications",
            "System Settings in /System/Applications/Utilities",
            "Terminal in /Applications",
            "TextEdit in /Applications",
            "Tool in ~/Applications/Tools",
            "Unnamed in /Applications",
            "Web Demo in ~/Applications/Web Apps",
        ]
    );
}

#[test]
fn names_follow_the_users_language_and_keep_the_others_searchable() {
    let fixtures = Scratch::fixtures();
    assert_eq!(
        named(&fixtures.list("de-AT"), "Übersetzt").keywords,
        ["Localized"]
    );
    assert_eq!(named(&fixtures.list("fr"), "Localized").keywords, [""; 0]);
    fs::rename(
        fixtures.at("Applications/Localized.app"),
        fixtures.at("Applications/Mine.app"),
    )
    .unwrap();
    assert_eq!(named(&fixtures.list("de"), "Mine").keywords, ["Localized"]);
}

#[test]
fn copies_with_one_name_in_one_folder_show_their_full_paths() {
    let fixtures = Scratch::fixtures();
    let strings = "Contents/Resources/de.lproj/InfoPlist.strings";
    run(
        "cp",
        &[
            "-R",
            fixtures.at("Applications/Localized.app").to_str().unwrap(),
            fixtures.at("Applications/Second.app").to_str().unwrap(),
        ],
    );
    let info = fixtures.at("Applications/Second.app/Contents/Info.plist");
    fs::write(
        &info,
        fs::read_to_string(&info)
            .unwrap()
            .replace("<string>Localized<", "<string>Second<"),
    )
    .unwrap();
    assert!(
        fixtures
            .at("Applications/Second.app")
            .join(strings)
            .exists()
    );
    let mut locations: Vec<_> = fixtures
        .list("de")
        .into_iter()
        .filter(|app| app.name == "Übersetzt")
        .map(|app| app.location)
        .collect();
    locations.sort();
    assert_eq!(
        locations,
        ["/Applications/Localized.app", "/Applications/Second.app"]
    );
}

#[test]
fn ids_survive_updates_retargets_and_new_aliases_but_not_moves() {
    let fixtures = Scratch::fixtures();
    let before = fixtures.by_id();
    fs::write(
        fixtures.at("Applications/TextEdit.app/Contents/MacOS/stub"),
        "new",
    )
    .unwrap();
    fixtures.retarget("opt/linked", "../Store/v2");
    // Aliases that sort before the real folders, at the same depth and nearer to the root.
    symlink("Utilities", fixtures.at("System/Applications/A")).unwrap();
    symlink("../Home/Applications", fixtures.at("Applications/A mine")).unwrap();
    symlink(
        "../Home/Applications/Web Apps.localized",
        fixtures.at("Applications/A web"),
    )
    .unwrap();
    fs::rename(
        fixtures.at("Applications/Unnamed.app"),
        fixtures.at("Applications/Moved.app"),
    )
    .unwrap();

    let after = fixtures.list("en");
    for name in ["TextEdit", "Linked"] {
        let app = named(&after, name);
        assert_ne!(
            before[&app.target.id].target.version, app.target.version,
            "{name}"
        );
    }
    assert!(!before.contains_key(&named(&after, "Moved").target.id));
    let unchanged = after
        .iter()
        .filter(|app| before.get(&app.target.id).is_some_and(|old| old == *app));
    assert_eq!(
        (after.len(), unchanged.count()),
        (before.len(), before.len() - 3)
    );
}

#[test]
fn links_to_a_folder_above_a_root_are_not_followed() {
    let fixtures = Scratch::fixtures();
    let count = fixtures.list("en").len();
    let other_case = fixtures
        .0
        .to_str()
        .unwrap()
        .replace("dwight-os-fixtures", "DWIGHT-OS-FIXTURES");
    symlink(other_case, fixtures.at("Applications/Up")).unwrap();
    symlink("..", fixtures.at("Applications/Up.app")).unwrap();
    let scan = scan(&roots(Some(&fixtures.0)), &[], &|| false).unwrap();
    assert_eq!(scan.apps.len(), count);
    assert!(!scan.plan.paths().contains(&*fixtures.0));
}

#[test]
fn the_home_folder_keeps_its_ids_when_it_is_a_link() {
    let fixtures = Scratch::fixtures();
    let before = fixtures.by_id();
    fs::rename(fixtures.at("Home/Applications"), fixtures.at("Elsewhere")).unwrap();
    fixtures.retarget("Elsewhere/Tools", "../Store/tools");
    fixtures.retarget("Elsewhere/Terminal.app", "../Applications/Terminal.app");
    fixtures.retarget("Elsewhere/Everything", "..");
    symlink("../Elsewhere", fixtures.at("Home/Applications")).unwrap();
    let after = fixtures.by_id();
    assert!(before.keys().all(|id| after.contains_key(id)) && before.len() == after.len());
}

#[test]
fn clearing_quarantine_keeps_the_version() {
    let fixtures = Scratch::fixtures();
    let before = fixtures.by_id();
    for file in ["", "/Contents/Info.plist", "/Contents/MacOS/stub"] {
        let file = fixtures.at(&format!("Applications/TextEdit.app{file}"));
        let file = file.to_str().unwrap();
        run(
            "xattr",
            &["-w", "com.apple.quarantine", "0081;0;Test;", file],
        );
        run("xattr", &["-d", "com.apple.quarantine", file]);
    }
    assert!(fixtures.by_id() == before);
}

#[test]
fn a_forbidden_folder_is_skipped_but_a_forbidden_root_fails() {
    let fixtures = Scratch::fixtures();
    let set_mode = |path: &str, mode| {
        fs::set_permissions(fixtures.at(path), fs::Permissions::from_mode(mode)).unwrap();
    };
    set_mode("System/Applications/Utilities", 0o000);
    let without_utilities = fixtures.list("en").len();
    set_mode("System/Applications/Utilities", 0o755);
    set_mode("Home/Applications", 0o000);
    let error = scan(&roots(Some(&fixtures.0)), &[], &|| false)
        .err()
        .map(|error| error.kind());
    set_mode("Home/Applications", 0o755);

    assert_eq!(without_utilities, 15);
    assert_eq!(error, Some(std::io::ErrorKind::PermissionDenied));
    fs::remove_dir_all(fixtures.at("Home")).unwrap();
    assert_eq!(fixtures.list("en").len(), 12);
}

struct Watched {
    events: mpsc::UnboundedReceiver<AppsEvent>,
}

impl Watched {
    async fn expect(&mut self, what: &str, change: impl FnOnce()) {
        self.settle().await;
        change();
        let event = timeout(Duration::from_secs(10), self.events.recv()).await;
        assert_eq!(event, Ok(Some(AppsEvent::Changed)), "{what}");
    }

    async fn expect_nothing(&mut self, what: &str, change: impl FnOnce()) {
        self.settle().await;
        change();
        let event = timeout(Duration::from_secs(1), self.events.recv()).await;
        assert!(event.is_err(), "{what}: {event:?}");
    }

    async fn settle(&mut self) {
        while timeout(Duration::from_millis(500), self.events.recv())
            .await
            .is_ok()
        {}
    }
}

#[tokio::test]
async fn reports_what_can_change_the_list_and_nothing_else() {
    let fixtures = Scratch::fixtures();
    fs::remove_dir_all(fixtures.at("System/Applications")).unwrap();
    fs::create_dir_all(fixtures.at("Applications/TextEdit.app/Contents/Resources/cache")).unwrap();
    symlink("../Store/later/apps", fixtures.at("Applications/Later")).unwrap();
    let apps = NativeApps::with_roots(roots(Some(&fixtures.0))).unwrap();
    let (send, events) = mpsc::unbounded_channel();
    let subscription = apps
        .watch(Box::new(move |event| {
            let _ = send.send(event);
        }))
        .await
        .unwrap();
    let mut watched = Watched { events };
    let write = |path: &str| fs::write(fixtures.at(path), "changed").unwrap();

    watched
        .expect("update behind a link before any listing", || {
            write("Store/v1/Linked.app/Contents/MacOS/stub")
        })
        .await;
    apps.list().await.unwrap();
    watched
        .expect("translate", || {
            write("Applications/Localized.app/Contents/Resources/de.lproj/InfoPlist.strings")
        })
        .await;
    watched
        .expect("fill a dangling folder link", || {
            fs::create_dir_all(fixtures.at("Store/later/apps")).unwrap()
        })
        .await;

    let (v1, new) = (
        fixtures.at("Store/v1/Linked.app"),
        fixtures.at("Applications/New.app"),
    );
    watched
        .expect("install", || {
            run("cp", &["-R", v1.to_str().unwrap(), new.to_str().unwrap()])
        })
        .await;
    watched
        .expect("update in place", || {
            write("Applications/New.app/Contents/MacOS/stub")
        })
        .await;
    watched
        .expect_nothing("churn", || {
            write("Applications/TextEdit.app/Contents/Resources/cache/log")
        })
        .await;
    watched
        .expect("remove", || fs::remove_dir_all(&new).unwrap())
        .await;
    watched
        .expect("update a link's target", || {
            write("Store/v1/Linked.app/Contents/MacOS/stub")
        })
        .await;
    watched
        .expect_nothing("change beside a link", || write("opt/other"))
        .await;
    watched
        .expect("retarget a link in the middle", || {
            fixtures.retarget("opt/linked", "../Store/v2")
        })
        .await;
    apps.list().await.unwrap();
    watched
        .expect("update the new target", || {
            write("Store/v2/Linked.app/Contents/MacOS/stub")
        })
        .await;
    watched
        .expect("create a missing root", || {
            fs::create_dir(fixtures.at("System/Applications")).unwrap()
        })
        .await;
    watched
        .expect("delete a root", || {
            fs::remove_dir(fixtures.at("System/Applications")).unwrap()
        })
        .await;

    watched.settle().await;
    drop(subscription);
    apps.list().await.unwrap();
    write("Applications/late");
    assert_eq!(
        timeout(Duration::from_secs(10), watched.events.recv()).await,
        Ok(None)
    );
}

#[tokio::test]
async fn a_subscription_can_be_dropped_inside_its_own_callback() {
    let fixtures = Scratch::fixtures();
    let apps = NativeApps::with_roots(roots(Some(&fixtures.0))).unwrap();
    let slot = Arc::new(Mutex::new(None));
    let (send, mut events) = mpsc::unbounded_channel();
    let subscription = apps.watch(Box::new({
        let slot = Arc::clone(&slot);
        move |event| {
            drop(slot.lock().unwrap().take());
            let _ = send.send(event);
        }
    }));
    *slot.lock().unwrap() = Some(subscription.await.unwrap());
    fs::create_dir(fixtures.at("Applications/New")).unwrap();
    let wait = Duration::from_secs(10);
    assert!(timeout(wait, events.recv()).await.unwrap().is_some());
    // The channel closes when the callback is freed.
    assert_eq!(timeout(wait, events.recv()).await, Ok(None));
    assert!(timeout(wait, apps.list()).await.unwrap().is_ok());
}

#[tokio::test]
async fn an_abandoned_request_does_not_start() {
    let fixtures = Scratch::fixtures();
    let apps = NativeApps::with_roots(roots(Some(&fixtures.0))).unwrap();
    let (release, gate) = std::sync::mpsc::channel::<()>();
    apps.jobs
        .send(Box::new(move |_| {
            let _ = gate.recv();
        }))
        .ok()
        .unwrap();
    let started = Arc::new(AtomicUsize::new(0));
    let request = || {
        let started = Arc::clone(&started);
        apps.run(move |_, _| {
            started.fetch_add(1, Ordering::SeqCst);
            Ok(())
        })
    };
    drop(request());
    let kept = request();
    release.send(()).unwrap();
    kept.await.unwrap();
    assert_eq!(started.load(Ordering::SeqCst), 1);
    assert!(scan(&roots(Some(&fixtures.0)), &[], &|| true).is_err());
}

#[tokio::test]
async fn a_later_subscription_also_covers_new_links() {
    let fixtures = Scratch::fixtures();
    let apps = NativeApps::with_roots(roots(Some(&fixtures.0))).unwrap();
    let _first = apps.watch(Box::new(|_| {})).await.unwrap();
    symlink(
        "../Store/v2/Linked.app",
        fixtures.at("Applications/Second.app"),
    )
    .unwrap();
    let (send, events) = mpsc::unbounded_channel();
    let _second = apps
        .watch(Box::new(move |event| {
            let _ = send.send(event);
        }))
        .await
        .unwrap();
    let mut watched = Watched { events };
    let stub = fixtures.at("Store/v2/Linked.app/Contents/MacOS/stub");
    watched
        .expect("update behind the new link", || {
            fs::write(stub, "new").unwrap()
        })
        .await;
}

#[tokio::test]
async fn a_callback_may_own_another_subscription() {
    let fixtures = Scratch::fixtures();
    let apps = NativeApps::with_roots(roots(Some(&fixtures.0))).unwrap();
    let inner = Mutex::new(apps.watch(Box::new(|_| {})).await.unwrap());
    let outer = apps
        .watch(Box::new(move |_| drop(inner.lock())))
        .await
        .unwrap();
    let (done, wait) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        drop(outer);
        let _ = done.send(());
    });
    wait.recv_timeout(Duration::from_secs(10))
        .expect("unsubscribing deadlocked");
    assert!(apps.watchers.lock().unwrap().is_empty());
}

#[test]
fn damaged_bundles_hide_only_themselves() {
    let fixtures = Scratch::fixtures();
    let count = fixtures.list("en").len();
    let broken = |name: &str, executable: &str| {
        let contents = fixtures.at(&format!("Applications/{name}.app/Contents"));
        fs::create_dir_all(&contents).unwrap();
        let info = format!("<plist><dict><key>CFBundleExecutable</key>{executable}</dict></plist>");
        fs::write(contents.join("Info.plist"), info).unwrap();
    };
    broken("No executable", "<true/>");
    fs::create_dir_all(fixtures.at("Applications/Pipe.app/Contents")).unwrap();
    run(
        "mkfifo",
        &[fixtures
            .at("Applications/Pipe.app/Contents/Info.plist")
            .to_str()
            .unwrap()],
    );
    fs::create_dir_all(fixtures.at("Applications/S.app/Contents")).unwrap();
    // Socket paths are limited to 104 bytes, so bind it under a short name first.
    let socket = std::env::temp_dir().join(format!("dwight-{}", std::process::id()));
    let _listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    fs::rename(
        socket,
        fixtures.at("Applications/S.app/Contents/Info.plist"),
    )
    .unwrap();
    symlink(
        "../missing/../Store/v2/Linked.app",
        fixtures.at("Applications/Nowhere.app"),
    )
    .unwrap();
    assert_eq!(fixtures.list("en").len(), count);
    // The executable is not checked until launch, so a strange name must not stop the scan either.
    broken("Long", &format!("<string>{}</string>", "x".repeat(1100)));
    assert_eq!(fixtures.list("en").len(), count + 1);
}

#[test]
fn iphone_apps_are_listed_and_versioned_by_their_inner_bundle() {
    let fixtures = Scratch::fixtures();
    let version = || named(&fixtures.list("en"), "Phone Demo").target.version;
    let before = version();
    let inner = fixtures.at("Applications/Phone Demo.app/Wrapper/Phone.app");
    fs::write(inner.join("stub"), "new").unwrap();
    assert_ne!(version(), before);
    fs::remove_file(inner.join("Info.plist")).unwrap();
    assert!(
        !fixtures
            .list("en")
            .iter()
            .any(|app| app.name == "Phone Demo")
    );
}

#[tokio::test]
async fn the_search_below_a_link_is_bounded() {
    let fixtures = Scratch::fixtures();
    let count = fixtures.list("en").len();
    let app = fixtures.at("Store/v1/Linked.app");
    // 1,000 branches of eight levels, which would be 8,000 folders.
    for branch in 0..1000 {
        fs::create_dir_all(fixtures.at(&format!("Big/{branch}/2/3/4/5/6/7/8"))).unwrap();
    }
    for place in ["Big/0/2/3/4/5/In.app", "Big/0/2/3/4/5/6/Out.app"] {
        run(
            "cp",
            &[
                "-R",
                app.to_str().unwrap(),
                fixtures.at(place).to_str().unwrap(),
            ],
        );
    }
    symlink("../Big", fixtures.at("Applications/Big")).unwrap();
    // A link further down does not start a new count.
    symlink("../../../../../1", fixtures.at("Big/1/2/3/4/5/again")).unwrap();

    let apps = NativeApps::with_roots(roots(Some(&fixtures.0))).unwrap();
    let list = apps.list().await.unwrap();
    assert_eq!(list.len(), count + 1);
    assert_eq!(named(&list, "In").location, "/Applications/Big/0/2/3/4/5");
    assert_eq!(apps.folders_too_deep(), 1000);

    // A second link closer to the app reaches it.
    symlink("../Big/0/2", fixtures.at("Applications/Near")).unwrap();
    assert_eq!(
        named(&apps.list().await.unwrap(), "Out").location,
        "/Applications/Near/3/4/5/6"
    );
}

#[test]
fn apps_in_real_folders_are_found_at_any_depth() {
    let fixtures = Scratch::fixtures();
    let deep = fixtures.at("Applications/1/2/3/4/5/6/7");
    fs::create_dir_all(&deep).unwrap();
    fs::rename(
        fixtures.at("Applications/TextEdit.app"),
        deep.join("TextEdit.app"),
    )
    .unwrap();
    assert_eq!(
        named(&fixtures.list("en"), "TextEdit").location,
        "/Applications/1/2/3/4/5/6/7"
    );
}

#[tokio::test]
async fn a_forbidden_root_is_reported_as_such() {
    let fixtures = Scratch::fixtures();
    let apps = NativeApps::with_roots(roots(Some(&fixtures.0))).unwrap();
    let root = fixtures.at("Applications");
    fs::set_permissions(&root, fs::Permissions::from_mode(0o000)).unwrap();
    let list = apps.list().await;
    fs::set_permissions(&root, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(matches!(list, Err(AppsError::PermissionDenied)));
}
