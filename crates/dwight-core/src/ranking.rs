//! Matches a query against published rows and orders the results, as specified in
//! `docs/search.md#ranking-and-fallback-actions`.

use std::{
    cmp::{Ordering, Reverse},
    collections::BinaryHeap,
    ops::Range,
    sync::Arc,
};

use dwight_sdk::row::Row;
use nucleo_matcher::{Config, Matcher, Utf32String};

use crate::{
    catalog::{CatalogView, SourceSnapshot, SourceState},
    match_text::{Query, RowText, byte_ranges},
    registry::Registration,
};

const MAX_RESULTS: usize = 50;

/// Keeps the matcher's scratch memory between queries. Use one for each thread that ranks.
pub struct Ranker {
    matcher: Matcher,
}

/// The answer to one query.
#[derive(Default)]
pub struct Ranking {
    /// At most 50, best first.
    pub matches: Vec<Match>,
    /// How many rows matched, including those left out of `matches`.
    pub total: usize,
}

/// A row that matched. Keeps its whole snapshot alive.
pub struct Match {
    pub registration: Arc<Registration>,
    pub score: u32,
    /// What to highlight in the row's title: ascending, separate ranges of UTF-8 **bytes** that
    /// cover whole grapheme clusters. Empty if a keyword matched better than the title.
    pub title_ranges: Vec<Range<usize>>,
    snapshot: Arc<SourceSnapshot>,
    index: usize,
}

impl Match {
    pub fn row(&self) -> &Row {
        &self.snapshot.rows()[self.index]
    }
}

impl Default for Ranker {
    fn default() -> Self {
        Self {
            matcher: Matcher::new(Config::DEFAULT),
        }
    }
}

impl Ranker {
    /// Scores every row in the view, which holds permitted sources only. A blank query matches
    /// nothing.
    pub fn rank(&mut self, catalog: &CatalogView, query: &str) -> Ranking {
        let Some(query) = Query::new(query) else {
            return Ranking::default();
        };
        let mut best = Best::default();
        for source in &catalog.sources {
            if let SourceState::Ready(snapshot) = &source.state {
                for index in 0..snapshot.rows().len() {
                    if let Some(score) = self.score(&snapshot.match_text()[index], &query) {
                        best.add(Candidate {
                            score,
                            registration: &source.registration,
                            snapshot,
                            index,
                        });
                    }
                }
            }
        }
        let total = best.total;
        let matches = best
            .into_sorted()
            .into_iter()
            .map(|candidate| self.locate(&candidate, &query))
            .collect();
        Ranking { matches, total }
    }

    /// The score of the best single field that matches every word. Words score independently, so
    /// two of them may match the same characters.
    fn score(&mut self, text: &RowText, query: &Query) -> Option<u32> {
        let mut score_field = |field: &Utf32String| -> Option<u32> {
            query
                .words()
                .map(|word| self.matcher.fuzzy_match(field.slice(..), word))
                .map(|score| score.map(u32::from))
                .sum()
        };
        std::iter::once(&text.title)
            .chain(&text.keywords)
            .filter_map(&mut score_field)
            .max()
    }

    fn locate(&mut self, candidate: &Candidate, query: &Query) -> Match {
        let &Candidate {
            score,
            registration,
            snapshot,
            index,
        } = candidate;
        let title = candidate.text().title.slice(..);
        let mut positions = Vec::new();
        let title_score: Option<u32> = query
            .words()
            .map(|word| self.matcher.fuzzy_indices(title, word, &mut positions))
            .map(|score| score.map(u32::from))
            .sum();
        let title_ranges = if title_score == Some(score) {
            positions.sort_unstable();
            positions.dedup();
            byte_ranges(&snapshot.rows()[index].title, &positions)
        } else {
            Vec::new()
        };
        Match {
            registration: Arc::clone(registration),
            score,
            title_ranges,
            snapshot: Arc::clone(snapshot),
            index,
        }
    }
}

struct Candidate<'a> {
    score: u32,
    registration: &'a Arc<Registration>,
    snapshot: &'a Arc<SourceSnapshot>,
    index: usize,
}

impl Candidate<'_> {
    fn text(&self) -> &RowText {
        &self.snapshot.match_text()[self.index]
    }

    fn order(&self) -> impl Ord {
        let text = self.text();
        let command = self.registration.command();
        (
            Reverse(self.score),
            text.title_order.as_str(),
            text.subtitle_order.as_str(),
            command.plugin().as_str(),
            command.name(),
            self.snapshot.rows()[self.index].id.as_str(),
        )
    }
}

/// Better candidates are smaller.
impl Ord for Candidate<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.order().cmp(&other.order())
    }
}

impl PartialOrd for Candidate<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Candidate<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Candidate<'_> {}

/// The best candidates so far, with the worst of them on top.
#[derive(Default)]
struct Best<'a> {
    heap: BinaryHeap<Candidate<'a>>,
    total: usize,
}

impl<'a> Best<'a> {
    fn add(&mut self, candidate: Candidate<'a>) {
        self.total += 1;
        if self.heap.len() < MAX_RESULTS {
            self.heap.push(candidate);
        } else if let Some(mut worst) = self.heap.peek_mut()
            && candidate < *worst
        {
            *worst = candidate;
        }
    }

    fn into_sorted(self) -> Vec<Candidate<'a>> {
        self.heap.into_sorted_vec()
    }
}
