//! Prints what readers see while a source publishes, is replaced, disabled and answered too late.
//!
//! Run with `cargo run -p dwight-core --example catalog`.

#[path = "../tests/support/mod.rs"]
mod support;

use std::collections::BTreeSet;

use dwight_core::{
    Core,
    catalog::{Publisher, SourceState},
    registry::Origin,
};
use dwight_sdk::{
    capability::Capability,
    publish::{PublishCatalog, SourceChanges},
    row::Row,
    testing::demo,
};
use support::{ManualWorker, poll};

fn main() {
    let worker = ManualWorker::default();
    let core = Core::new(worker.clone());
    let changes = SourceChanges::default();
    let publish =
        |publisher: &Publisher, rows: Vec<Row>| publisher.publish(rows, changes.begin_scan());

    let old = enable(&core);
    show(&core, "enable");

    let mut reply = publish(&old, demo::rows());
    show(&core, "publish 6 rows, not built yet");
    worker.finish();
    println!("  reply: {:?}", poll(&mut reply));
    show(&core, "built");

    let mut reply = publish(&old, demo::rows()[..4].to_vec());
    worker.finish();
    println!("  reply: {:?}", poll(&mut reply));
    show(&core, "replace with 4 rows");

    let mut reply = publish(&old, demo::rows());
    changes.record();
    worker.finish();
    println!("  reply: {:?}", poll(&mut reply));
    show(&core, "an app changed after the scan");

    let mut replies: Vec<_> = (0..100).map(|_| publish(&old, demo::rows())).collect();
    let superseded = replies.iter_mut().filter_map(poll).count();
    println!(
        "  burst of 100: {} job queued, {superseded} superseded, {} kept",
        worker.queued(),
        100 - superseded
    );
    core.disable(&demo::app_launcher().id);
    show(&core, "disable during the burst");
    worker.finish();
    show(&core, "late build finishes");

    let mut reply = publish(&old, demo::rows());
    println!("  reply to the old handle: {:?}", poll(&mut reply));
    let new = enable(&core);
    show(&core, "enable again");
    let _reply = publish(&new, demo::rows());
    worker.finish();
    show(&core, "publish from the new handle");
}

fn enable(core: &Core) -> Publisher {
    let grants = BTreeSet::from([Capability::AppsRead, Capability::AppsLaunch]);
    core.enable(Origin::Linked, demo::app_launcher(), &grants)
        .expect("the demo plugin is valid")
        .remove(0)
}

fn show(core: &Core, event: &str) {
    let view = core.catalog();
    let state = match view.sources.first().map(|source| &source.state) {
        None => "no source".into(),
        Some(SourceState::Indexing) => "indexing".into(),
        Some(SourceState::Failed(error)) => format!("failed: {error:?}"),
        Some(SourceState::Ready(snapshot)) => format!("{} rows", snapshot.rows().len()),
    };
    println!("{event:32} generation {} · {state}", view.generation);
}
