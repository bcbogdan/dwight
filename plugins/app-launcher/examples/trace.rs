//! Prints what a burst of changes during a scan, followed by a watcher overflow, leads to.
//!
//! Run with `cargo run -p dwight-app-launcher --example trace`. Time is simulated.

#[path = "../tests/support/mod.rs"]
mod support;

use dwight_sdk::{apps::AppsEvent, testing::demo};
use support::{Host, Plugin, pass};
use tokio::time::Instant;

#[tokio::main(flavor = "current_thread", start_paused = true)]
async fn main() {
    let start = Instant::now();
    let show = |host: &Host, plugin: &Plugin, event: &str| {
        println!(
            "{:>5} ms  {event:38} scans {} · publications {} · {}",
            start.elapsed().as_millis(),
            host.scans(),
            plugin.published(),
            match host.rows() {
                Some(rows) => format!("{} rows", rows.len()),
                None => "no rows yet".into(),
            }
        );
    };

    let host = Host::new();
    host.apps.list.hold();
    let plugin = host.enable();
    pass(10).await;
    show(&host, &plugin, "first scan is running");

    for _ in 0..50 {
        host.apps.emit(AppsEvent::Changed);
        pass(5).await;
    }
    show(&host, &plugin, "50 changes in 250 ms");

    host.apps.emit(AppsEvent::Overflow);
    pass(1).await;
    show(&host, &plugin, "watcher overflows");

    host.apps.list.release(0, Ok(demo::apps()[..4].to_vec()));
    pass(1).await;
    show(&host, &plugin, "first scan replies with 4 apps");

    pass(297).await;
    show(&host, &plugin, "299 ms after the overflow");
    pass(2).await;
    show(&host, &plugin, "quiet for 300 ms");

    host.apps.list.release(1, Ok(demo::apps()));
    pass(1).await;
    show(&host, &plugin, "second scan replies with 6 apps");
    pass(60_000).await;
    show(&host, &plugin, "a minute later");

    for app in host.rows().expect("published") {
        let location = app.subtitle.unwrap_or_default();
        println!("          {:16} {location}", app.title);
    }
}
