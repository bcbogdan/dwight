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
        Pass::new(catalog, query).map_or_else(Ranking::default, |pass| pass.finish(self))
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

    /// What to highlight in the title, or nothing if the score came from a keyword.
    fn locate(
        &mut self,
        snapshot: &SourceSnapshot,
        place: Place,
        query: &Query,
    ) -> Vec<Range<usize>> {
        let title = snapshot.match_text()[place.row].title.slice(..);
        let mut positions = Vec::new();
        let title_score: Option<u32> = query
            .words()
            .map(|word| self.matcher.fuzzy_indices(title, word, &mut positions))
            .map(|score| score.map(u32::from))
            .sum();
        if title_score != Some(place.score) {
            return Vec::new();
        }
        positions.sort_unstable();
        positions.dedup();
        byte_ranges(&snapshot.rows()[place.row].title, &positions)
    }
}

/// One query over one view of the catalog. It can stop after any row and continue on another thread.
pub(crate) struct Pass {
    sources: Vec<ReadySource>,
    query: Query,
    /// The source and row to score next.
    next: (usize, usize),
    /// Best first once every row is scored, and in heap order until then.
    best: Vec<Place>,
    total: usize,
    /// For the first of `best`, once every row is scored.
    matches: Vec<Match>,
}

struct ReadySource {
    registration: Arc<Registration>,
    snapshot: Arc<SourceSnapshot>,
}

#[derive(Clone, Copy)]
struct Place {
    score: u32,
    source: usize,
    row: usize,
}

impl Pass {
    /// `None` if nothing can match.
    pub(crate) fn new(catalog: &CatalogView, query: &str) -> Option<Self> {
        let query = Query::new(query)?;
        let sources = catalog.sources.iter().filter_map(|source| {
            let SourceState::Ready(snapshot) = &source.state else {
                return None;
            };
            Some(ReadySource {
                registration: Arc::clone(&source.registration),
                snapshot: Arc::clone(snapshot),
            })
        });
        Some(Self {
            sources: sources.collect(),
            query,
            next: (0, 0),
            best: Vec::new(),
            total: 0,
            matches: Vec::new(),
        })
    }

    pub(crate) fn finish(mut self, ranker: &mut Ranker) -> Ranking {
        loop {
            if let Some(ranking) = self.advance(ranker, usize::MAX) {
                return ranking;
            }
        }
    }

    pub(crate) fn words(&self) -> usize {
        self.query.len()
    }

    pub(crate) fn rows(&self) -> usize {
        let rows = self.sources.iter().map(|s| s.snapshot.rows().len());
        rows.sum()
    }

    /// Handles up to `limit` rows: first scoring each one, then finding what to highlight in the
    /// best. Returns the result once neither is left.
    pub(crate) fn advance(&mut self, ranker: &mut Ranker, limit: usize) -> Option<Ranking> {
        let scored = self.score(ranker, limit);
        for _ in scored..limit {
            let Some(&place) = self.best.get(self.matches.len()) else {
                return Some(Ranking {
                    matches: std::mem::take(&mut self.matches),
                    total: self.total,
                });
            };
            let source = &self.sources[place.source];
            self.matches.push(Match {
                registration: Arc::clone(&source.registration),
                score: place.score,
                title_ranges: ranker.locate(&source.snapshot, place, &self.query),
                snapshot: Arc::clone(&source.snapshot),
                index: place.row,
            });
        }
        None
    }

    /// Returns how many rows it scored: fewer than `limit` only when none are left.
    fn score(&mut self, ranker: &mut Ranker, limit: usize) -> usize {
        if self.next.0 == self.sources.len() {
            return 0;
        }
        let kept = self.best.iter().map(|&p| Candidate::new(&self.sources, p));
        let mut best = Best(kept.collect());
        let mut scored = 0;
        while scored < limit
            && let Some(source) = self.sources.get(self.next.0)
        {
            let Some(text) = source.snapshot.match_text().get(self.next.1) else {
                self.next = (self.next.0 + 1, 0);
                continue;
            };
            if let Some(score) = ranker.score(text, &self.query) {
                self.total += 1;
                best.add(Candidate::new(
                    &self.sources,
                    Place {
                        score,
                        source: self.next.0,
                        row: self.next.1,
                    },
                ));
            }
            self.next.1 += 1;
            scored += 1;
        }
        let best = if self.next.0 == self.sources.len() {
            best.0.into_sorted_vec()
        } else {
            best.0.into_vec()
        };
        self.best = best.into_iter().map(|candidate| candidate.place).collect();
        scored
    }
}

struct Candidate<'a> {
    place: Place,
    source: &'a ReadySource,
}

impl<'a> Candidate<'a> {
    fn new(sources: &'a [ReadySource], place: Place) -> Self {
        Self {
            place,
            source: &sources[place.source],
        }
    }

    fn order(&self) -> impl Ord {
        let text = &self.source.snapshot.match_text()[self.place.row];
        let command = self.source.registration.command();
        (
            Reverse(self.place.score),
            text.title_order.as_str(),
            text.subtitle_order.as_str(),
            command.plugin().as_str(),
            command.name(),
            self.source.snapshot.rows()[self.place.row].id.as_str(),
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
struct Best<'a>(BinaryHeap<Candidate<'a>>);

impl<'a> Best<'a> {
    fn add(&mut self, candidate: Candidate<'a>) {
        if self.0.len() < MAX_RESULTS {
            self.0.push(candidate);
        } else if let Some(mut worst) = self.0.peek_mut()
            && candidate < *worst
        {
            *worst = candidate;
        }
    }
}
