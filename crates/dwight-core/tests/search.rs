mod support;

use std::{
    ops::Range,
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};

use dwight_core::{
    Core,
    catalog::CatalogView,
    ranking::Ranking,
    search::{Search, SearchWorker},
    worker::{Job, Worker, WorkerThread},
};
use dwight_sdk::testing::{catalog, demo};
use support::{ManualWorker, core_with, core_with_sources};

/// Everything a ranking shows.
#[derive(Clone, Debug, PartialEq)]
struct Shown {
    matches: Vec<(String, String, u32, Vec<Range<usize>>)>,
    total: usize,
}

fn show(ranking: Ranking) -> Shown {
    let matches = ranking.matches.into_iter().map(|found| {
        let plugin = found.registration.command().plugin().to_string();
        let id = found.row().id.to_string();
        (plugin, id, found.score, found.title_ranges)
    });
    Shown {
        matches: matches.collect(),
        total: ranking.total,
    }
}

fn inline(view: &CatalogView, query: &str) -> Shown {
    let worker = SearchWorker::new(ManualWorker::default());
    let mut search = Search::with_inline_rows(&worker, usize::MAX);
    show(search.start(view, query, |_| unreachable!()).unwrap())
}

/// Collects what reaches `done`, labelled with the search it belongs to.
#[derive(Clone, Default)]
struct Results(Arc<Mutex<Vec<(usize, Shown)>>>);

impl Results {
    fn done(&self, label: usize) -> impl FnOnce(Ranking) + Send + 'static {
        let results = self.clone();
        move |ranking| results.0.lock().unwrap().push((label, show(ranking)))
    }

    fn take(&self) -> Vec<(usize, Shown)> {
        std::mem::take(&mut self.0.lock().unwrap())
    }
}

fn large(core: &Core) -> (ManualWorker, Search, CatalogView, Results) {
    let worker = ManualWorker::default();
    let search = Search::new(&SearchWorker::new(worker.clone()));
    (worker, search, core.catalog(), Results::default())
}

#[test]
fn only_more_than_2000_rows_wait_for_the_worker() {
    let at_limit = core_with(catalog::rows(2_000));
    let (worker, mut search, view, results) = large(&at_limit);
    assert!(search.start(&view, "term", results.done(0)).is_some());
    assert_eq!(worker.queued(), 0);

    // The limit counts every source.
    let over_limit = core_with_sources([
        ("com.example.a", catalog::rows(2_000)),
        ("com.example.b", catalog::rows(1)),
    ]);
    let (worker, mut search, view, results) = large(&over_limit);
    assert!(search.start(&view, "term", results.done(0)).is_none());
    assert_eq!(worker.queued(), 1);
    assert!(results.take().is_empty());
    worker.finish();
    assert_eq!(results.take(), [(0, inline(&view, "term"))]);
}

#[test]
fn both_paths_give_the_same_ranking() {
    let two_sources = core_with_sources([
        ("com.example.a", catalog::rows(500)),
        ("com.example.b", demo::rows()),
    ]);
    for core in [
        core_with(Vec::new()),
        core_with(demo::rows()),
        core_with(catalog::rows(500)),
        core_with(catalog::rows(2_000)),
        core_with(catalog::rows(4_000)),
        two_sources,
    ] {
        let view = core.catalog();
        let worker = ManualWorker::default();
        let mut search = Search::with_inline_rows(&SearchWorker::new(worker.clone()), 0);
        let results = Results::default();
        for query in [
            "e",
            "demo",
            "editor demo",
            "CAFÉ",
            "utility",
            "日本",
            "comet",
            "zzz",
        ] {
            let expected = inline(&view, query);
            let actual = match search.start(&view, query, results.done(0)) {
                Some(ranking) => show(ranking),
                None => {
                    worker.finish();
                    results.take().remove(0).1
                }
            };
            assert_eq!(actual, expected, "{query}");
        }
    }
}

#[test]
fn the_best_match_can_come_from_the_last_batch() {
    let rows = catalog::rows(4_000);
    let last = rows[3_999].id.to_string();
    let core = core_with(rows);
    let (worker, mut search, view, results) = large(&core);
    assert!(search.start(&view, "comet", results.done(0)).is_none());
    worker.finish();
    let (_, shown) = results.take().remove(0);
    assert!(shown.total > 50);
    assert!(shown.matches[..4].iter().any(|(_, id, ..)| *id == last));
    assert!(shown.matches[3].2 > shown.matches[4].2);
}

#[test]
fn a_newer_query_stops_the_running_pass_and_replaces_the_waiting_one() {
    let core = core_with(catalog::rows(4_000));
    let (worker, mut search, view, results) = large(&core);
    let held = Arc::new(());
    search.start(&view, "e", results.done(0));
    (0..3).for_each(|_| assert!(worker.step()));

    for label in 1..=100 {
        let held = Arc::clone(&held);
        let done = results.done(label);
        let query = if label == 100 { "term" } else { "e" };
        search.start(&view, query, move |ranking| {
            drop(held);
            done(ranking);
        });
        assert_eq!(worker.queued(), 1);
    }
    assert_eq!(Arc::strong_count(&held), 2, "one search is kept");
    worker.finish();
    assert_eq!(results.take(), [(100, inline(&view, "term"))]);
}

#[test]
fn a_small_or_blank_search_and_closing_also_stop_the_running_pass() {
    let core = core_with(catalog::rows(4_000));
    let small = core_with(demo::rows()).catalog();
    // `forget` keeps closing from hiding a search that did not stop the pass.
    let stops: [(&str, &dyn Fn(Search)); 4] = [
        ("small", &|mut search| {
            let ranking = search.start(&small, "demo", |_| unreachable!());
            assert_eq!(ranking.unwrap().total, 2);
            std::mem::forget(search);
        }),
        ("blank", &|mut search| {
            let ranking = search.start(&core.catalog(), " ", |_| unreachable!());
            assert_eq!(ranking.unwrap().total, 0);
            std::mem::forget(search);
        }),
        ("cancel", &|mut search| {
            search.cancel();
            std::mem::forget(search);
        }),
        ("close", &|search| drop(search)),
    ];
    for (name, stop) in stops {
        // Outlives the session, as the core's worker does.
        let worker = ManualWorker::default();
        let shared = SearchWorker::new(worker.clone());
        let mut search = Search::new(&shared);
        let results = Results::default();
        assert!(
            search
                .start(&core.catalog(), "e", results.done(0))
                .is_none()
        );
        assert!(worker.step());
        stop(search);
        assert!(worker.step(), "{name}");
        assert!(!worker.step(), "{name}: nothing is left to run");
        assert!(results.take().is_empty(), "{name}");
    }
}

#[test]
fn sessions_take_turns() {
    let large_core = core_with(catalog::rows(4_000));
    let small_core = core_with(demo::rows());
    let worker = ManualWorker::default();
    let shared = SearchWorker::new(worker.clone());
    let results = Results::default();
    let mut slow = Search::with_inline_rows(&shared, 0);
    let mut quick = Search::with_inline_rows(&shared, 0);
    slow.start(&large_core.catalog(), "e", results.done(0));
    quick.start(&small_core.catalog(), "demo", results.done(1));
    (0..4).for_each(|_| assert!(worker.step()));
    assert_eq!(results.take()[0].0, 1, "the small search is done first");
    worker.finish();
    assert_eq!(results.take()[0].0, 0);
}

#[test]
fn queued_work_does_not_keep_the_worker_alive() {
    struct Watched(ManualWorker, #[allow(dead_code, reason = "held")] Arc<()>);
    impl Worker for Watched {
        fn run(&self, job: Job) {
            self.0.run(job);
        }
    }

    let core = core_with(catalog::rows(4_000));
    let held = Arc::new(());
    let alive = Arc::downgrade(&held);
    let jobs = ManualWorker::default();
    let worker = SearchWorker::new(Watched(jobs.clone(), held));
    let mut search = Search::new(&worker);
    search.start(&core.catalog(), "e", |_| unreachable!());
    drop((search, worker));
    assert!(alive.upgrade().is_none());
    jobs.finish();
}

/// Interleaves edits, cancels and batches, then checks that exactly the newest search finishes.
#[test]
fn random_orders_finish_only_the_newest_search() {
    let core = core_with(catalog::rows(300));
    let view = core.catalog();
    let queries = ["e", "term", "editor demo", "zzz"];
    let expected = queries.map(|query| inline(&view, query));
    let mut finished = 0;
    for seed in 1..=300_u64 {
        let mut random = seed;
        let mut below = |limit: u64| {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            random % limit
        };
        let worker = ManualWorker::default();
        let mut search = Search::with_inline_rows(&SearchWorker::new(worker.clone()), 0);
        let results = Results::default();
        let mut wanted = None;
        for label in 0..200 {
            match below(40) {
                0..=2 => {
                    let query = below(4) as usize;
                    assert!(
                        search
                            .start(&view, queries[query], results.done(label))
                            .is_none()
                    );
                    wanted = Some((label, query));
                }
                3 => {
                    search.cancel();
                    wanted = None;
                }
                _ => {
                    worker.step();
                }
            }
            assert!(worker.queued() <= 1, "seed {seed}");
            for (label, shown) in results.take() {
                let (newest, query) = wanted.take().expect("a search is wanted");
                assert_eq!(label, newest, "seed {seed}");
                assert_eq!(shown, expected[query], "seed {seed}");
                finished += 1;
            }
        }
        worker.finish();
        assert_eq!(
            results.take().len(),
            usize::from(wanted.is_some()),
            "seed {seed}"
        );
    }
    assert!(finished > 300);
}

#[test]
fn a_real_thread_finishes_the_last_of_many_edits() {
    let core = core_with(catalog::rows(4_000));
    let view = core.catalog();
    let worker = SearchWorker::new(WorkerThread::spawn("test-search").unwrap());
    let mut search = Search::new(&worker);
    let (sender, results) = mpsc::channel();
    for (label, query) in ["e", "ed", "edi", "edit"]
        .iter()
        .cycle()
        .take(201)
        .enumerate()
    {
        let sender = sender.clone();
        let _ = search.start(&view, query, move |ranking| {
            sender.send((label, show(ranking))).unwrap();
        });
    }
    drop(sender);
    let wait = || {
        results
            .recv_timeout(Duration::from_secs(30))
            .expect("a result")
    };
    let mut last = wait();
    while last.0 != 200 {
        last = wait();
    }
    assert_eq!(last.1, inline(&view, "e"));
    let end = results.recv_timeout(Duration::from_secs(30));
    assert_eq!(end.unwrap_err(), mpsc::RecvTimeoutError::Disconnected);
}
