//! What the worker path costs, and how long a pass can delay the next query.
//!
//! Run with `cargo bench -p dwight-core --bench search`.

#[path = "../tests/support/mod.rs"]
mod support;

use std::{
    sync::mpsc,
    time::{Duration, Instant},
};

use dwight_core::{
    Core,
    search::{Search, SearchWorker},
    worker::WorkerThread,
};
use dwight_sdk::{row::Row, testing::catalog};
use support::{ManualWorker, core_with};

const ITERATIONS: usize = 1_000;

fn main() {
    println!("Preliminary, in microseconds\n");
    println!("Path for `e`             n   median      P95      max");
    for (name, size, inline_rows) in [
        ("2,000 rows, inline", 2_000, usize::MAX),
        ("2,000 rows, worker", 2_000, 0),
        ("2,001 rows, inline", 2_001, usize::MAX),
        ("2,001 rows, worker", 2_001, 0),
        ("4,000 rows, inline", 4_000, usize::MAX),
        ("4,000 rows, worker", 4_000, 0),
    ] {
        let core = core_with(catalog::rows(size));
        report(name, elapsed(&core, inline_rows));
    }

    println!("\nOne batch                n   median      P95      max");
    let long = "e".repeat(150);
    let words = "eeee ".repeat(512);
    for (name, rows, query) in [
        ("catalog-4000, `e`", catalog::rows(4_000), "e"),
        ("repetitive, 4 letters", repetitive(), "eeee"),
        ("repetitive, 150 letters", repetitive(), &long),
        ("repetitive, 512 words", repetitive(), &words),
    ] {
        report(name, batches(&core_with(rows), query));
    }
}

/// Long keywords that match in very many ways, which is the slow case for the matcher.
fn repetitive() -> Vec<Row> {
    let mut rows = catalog::rows(2_000);
    for row in &mut rows {
        row.title = "e".repeat(40);
        row.keywords = vec!["e".repeat(500); 4];
    }
    rows
}

/// From starting a search to having its result.
fn elapsed(core: &Core, inline_rows: usize) -> Vec<Duration> {
    let worker = SearchWorker::new(WorkerThread::spawn("bench-search").expect("a thread"));
    let mut search = Search::with_inline_rows(&worker, inline_rows);
    let (sender, results) = mpsc::channel();
    (0..ITERATIONS + 50)
        .map(|_| {
            let sender = sender.clone();
            let start = Instant::now();
            let done = move |ranking| sender.send(ranking).expect("the receiver is alive");
            let ranking = search.start(&core.catalog(), "e", done);
            let _ranking = ranking.unwrap_or_else(|| results.recv().expect("a result"));
            start.elapsed()
        })
        .skip(50)
        .collect()
}

/// Each batch of a few passes, which is how long a newer query can wait behind one.
fn batches(core: &Core, query: &str) -> Vec<Duration> {
    let worker = ManualWorker::default();
    let mut search = Search::with_inline_rows(&SearchWorker::new(worker.clone()), 0);
    let mut times = Vec::new();
    for warm in [false, true, true, true] {
        let _ = search.start(&core.catalog(), query, drop);
        loop {
            let start = Instant::now();
            if !worker.step() {
                break;
            }
            if warm {
                times.push(start.elapsed());
            }
        }
    }
    times
}

fn report(name: &str, mut times: Vec<Duration>) {
    times.sort_unstable();
    let micros = |index: usize| times[index].as_secs_f64() * 1e6;
    let count = times.len();
    println!(
        "{name:23} {count:4} {:8.1} {:8.1} {:8.1}",
        micros(count / 2),
        micros((count * 95).div_ceil(100) - 1),
        micros(count - 1),
    );
}
