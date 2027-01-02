//! Prints how the demo apps rank for each query.
//!
//! Run with `cargo run -p dwight-core --example rank -- te demo zzz`.

#[path = "../tests/support/mod.rs"]
mod support;

use dwight_core::ranking::Ranker;
use dwight_sdk::testing::demo;

fn main() {
    let core = support::core_with(demo::rows());
    let mut ranker = Ranker::default();
    for query in std::env::args().skip(1) {
        println!("{query}");
        let matches = ranker.rank(&core.catalog(), &query).matches;
        if matches.is_empty() {
            println!("  no matches");
        }
        for found in matches {
            let row = found.row();
            let mut title = row.title.clone();
            for range in found.title_ranges.iter().rev() {
                title.insert(range.end, ']');
                title.insert(range.start, '[');
            }
            let subtitle = row.subtitle.as_deref().unwrap_or_default();
            println!("  {:3}  {title:24} {subtitle}", found.score);
        }
    }
}
