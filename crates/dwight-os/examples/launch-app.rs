//! Launches one app below `DWIGHT_APP_ROOTS` by its ID, after you press Enter.
//!
//! The pause allows changing the app between listing and launching it, as an update would.
//! `scripts/qualify-launch.sh` builds the apps and drives it. It refuses any other folder.

#[cfg(target_os = "macos")]
fn main() {
    use objc2_core_foundation::CFRunLoop;

    // So that no stuck disk or system call can hang the script.
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(120));
        eprintln!("error: gave up after 120 s");
        std::process::exit(1);
    });
    // Launches run on the main thread, which needs a run loop as in any app.
    std::thread::spawn(|| {
        let result = launch::run();
        if let Err(error) = &result {
            eprintln!("error: {error}");
        }
        std::process::exit(i32::from(result.is_err()));
    });
    CFRunLoop::run();
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("error: launching apps is not supported on this system");
    std::process::exit(1);
}

#[cfg(target_os = "macos")]
mod launch {
    use std::{
        env,
        error::Error,
        io::{Write, stdin, stdout},
        path::Path,
        time::{Duration, Instant},
    };

    use dwight_os::NativeApps;
    use dwight_sdk::{
        apps::{AppTarget, InstalledApps},
        commit::CommitPermit,
        launch::AppLauncher,
    };
    use tokio::time::timeout;

    /// Long enough to dismiss a system dialog, which macOS waits for before it answers.
    const COMPLETION: Duration = Duration::from_secs(60);
    /// The core allows two seconds for the check and submission together.
    const SUBMISSION: Duration = Duration::from_secs(2);

    #[tokio::main(flavor = "current_thread")]
    pub async fn run() -> Result<(), Box<dyn Error>> {
        // A marker only the script creates, so that no setting can point this at real apps.
        let is_test = env::var_os("DWIGHT_APP_ROOTS")
            .is_some_and(|roots| Path::new(&roots).join(".dwight-launch-test").is_file());
        if !cfg!(debug_assertions) || !is_test {
            return Err("this launches only the apps of scripts/qualify-launch.sh".into());
        }
        let id = env::args().nth(1).ok_or("usage: launch-app <app ID>")?;
        let apps = NativeApps::new()?;
        let target = find(&apps, &id).await?.ok_or("no app has this ID")?;
        println!("found {} {:?}", target.id, target.version);
        println!("press Enter to launch");
        stdout().flush()?;
        // The end of input means that whoever was driving this is gone, not that they agreed.
        if stdin().read_line(&mut String::new())? == 0 {
            return Err("cancelled, nothing was launched".into());
        }

        let checked = match apps.check(target.clone()).await {
            Ok(checked) => checked,
            Err(error) => {
                println!("check: {error:?}");
                return Ok(());
            }
        };
        println!("check: ok");
        let start = Instant::now();
        let completion = match timeout(SUBMISSION, checked.submit(CommitPermit::new(|| true))).await
        {
            Err(_) => {
                println!("submission: none after {} s", SUBMISSION.as_secs());
                return Ok(());
            }
            Ok(Ok(completion)) => completion,
            Ok(Err(error)) => {
                println!("submission: {error:?}");
                return Ok(());
            }
        };
        println!("submission: ok after {} ms", start.elapsed().as_millis());
        match timeout(COMPLETION, completion).await {
            Ok(outcome) => {
                let after = start.elapsed().as_millis();
                println!("completion: {outcome:?} after {after} ms");
            }
            Err(_) => println!("completion: none after {} s", COMPLETION.as_secs()),
        }
        let unchanged = find(&apps, &id).await?.as_ref() == Some(&target);
        println!(
            "version: {}",
            if unchanged { "unchanged" } else { "changed" }
        );
        Ok(())
    }

    async fn find(apps: &NativeApps, id: &str) -> Result<Option<AppTarget>, Box<dyn Error>> {
        let list = apps.list().await?;
        let target = list.into_iter().map(|app| app.target);
        Ok(target.into_iter().find(|target| target.id.as_str() == id))
    }
}
