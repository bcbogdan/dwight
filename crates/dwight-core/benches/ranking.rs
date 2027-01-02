//! Time from a query to ranked results, on one thread without a session or UI. The target also
//! covers queueing and policy, so these numbers alone cannot show that it is met.
//!
//! Run with `cargo bench -p dwight-core --bench ranking`. Compare with the target in
//! `docs/search.md#performance`.

#[path = "../tests/support/mod.rs"]
mod support;

use std::{
    hint::black_box,
    time::{Duration, Instant},
};

use dwight_core::ranking::Ranker;
use dwight_sdk::testing::catalog;

const WARM_UP: usize = 100;
const ITERATIONS: usize = 2_000;

fn main() {
    println!("Preliminary, ranking only: {ITERATIONS} iterations each, in microseconds");
    println!("catalog  query          results   median      P95      max  over 5 ms");
    for size in [500, 2_000] {
        let core = support::core_with(catalog::rows(size));
        let mut ranker = Ranker::default();
        for query in [
            "e",
            "te",
            "term",
            "cafe",
            "extended edition",
            "editor demo",
            "メモ",
            "zzz",
        ] {
            let mut results = 0;
            let mut times: Vec<Duration> = (0..WARM_UP + ITERATIONS)
                .map(|_| {
                    let start = Instant::now();
                    results = black_box(ranker.rank(&core.catalog(), black_box(query)))
                        .matches
                        .len();
                    start.elapsed()
                })
                .skip(WARM_UP)
                .collect();
            times.sort_unstable();
            let over = times.iter().filter(|time| time.as_millis() >= 5).count();
            let micros = |index: usize| times[index].as_secs_f64() * 1e6;
            println!(
                "{size:7}  {query:16} {results:5} {:8.1} {:8.1} {:8.1} {over:10}",
                micros(ITERATIONS / 2),
                micros((ITERATIONS * 95).div_ceil(100) - 1),
                micros(ITERATIONS - 1),
            );
        }
    }
}
