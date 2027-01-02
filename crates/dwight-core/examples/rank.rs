//! Prints how rows rank for each query.
//!
//! ```sh
//! cargo run -p dwight-core --example rank -- te demo zzz
//! cargo run -p dwight-core --example rank -- --rows 4000 --path worker e
//! cargo run -p dwight-core --example rank -- --rows 4000 --interrupt e term
//! ```
//!
//! `--rows` replaces the demo apps with a generated catalog. `--path` forces `inline` or `worker`.
//! `--interrupt` starts each query three batches after the one before it.

#[path = "../tests/support/mod.rs"]
mod support;

use dwight_core::{
    ranking::Ranking,
    search::{Search, SearchWorker},
};
use dwight_sdk::testing::{catalog, demo};
use support::ManualWorker;

fn main() {
    let mut rows = demo::rows();
    let mut inline_rows = None;
    let mut interrupt = false;
    let mut queries = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--rows" => {
                let count = args.next().and_then(|count| count.parse().ok());
                let count = count.filter(|count| *count <= 5_000);
                rows = catalog::rows(count.expect("--rows needs a number up to 5000"));
            }
            "--path" => {
                inline_rows = match args.next().as_deref() {
                    Some("inline") => Some(usize::MAX),
                    Some("worker") => Some(0),
                    _ => panic!("--path is inline or worker"),
                }
            }
            "--interrupt" => {
                interrupt = true;
            }
            _ => queries.push(arg),
        }
    }

    assert!(
        !interrupt || inline_rows != Some(usize::MAX),
        "only the worker can be interrupted"
    );
    let inline_rows = inline_rows.unwrap_or(if interrupt { 0 } else { usize::MAX });

    let core = support::core_with(rows);
    let worker = ManualWorker::default();
    let mut search = Search::with_inline_rows(&SearchWorker::new(worker.clone()), inline_rows);
    for query in queries {
        if interrupt {
            println!("start {query}");
        }
        let heading = query.clone();
        let done = move |ranking| print(&heading, &ranking);
        if let Some(ranking) = search.start(&core.catalog(), &query, done) {
            print(&query, &ranking);
        } else if interrupt {
            (0..3).for_each(|_| _ = worker.step());
        } else {
            worker.finish();
        }
    }
    worker.finish();
}

fn print(query: &str, ranking: &Ranking) {
    println!("{query}");
    if ranking.matches.is_empty() {
        println!("  no matches");
    }
    for found in &ranking.matches {
        let row = found.row();
        let mut title = row.title.clone();
        for range in found.title_ranges.iter().rev() {
            title.insert(range.end, ']');
            title.insert(range.start, '[');
        }
        let subtitle = row.subtitle.as_deref().unwrap_or_default();
        println!("  {:3}  {title:24} {subtitle}", found.score);
    }
    if ranking.total > ranking.matches.len() {
        println!("  {} of {}", ranking.matches.len(), ranking.total);
    }
}
