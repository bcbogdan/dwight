//! Text as the matcher sees it.
//!
//! The matcher works on one `char` per grapheme cluster. Text is composed first, so that a file
//! name stored as `e` plus a combining accent matches the same as one stored as `é`.

use std::ops::Range;

use dwight_sdk::row::Row;
use nucleo_matcher::{
    Utf32Str, Utf32String,
    chars::{normalize, to_lower_case},
};
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

/// In grapheme clusters, without whitespace. Beyond this the score of one word could overflow the
/// matcher's 16 bits.
const MAX_QUERY_LEN: usize = 2048;

/// What ranking needs from one row, computed once when the row is published.
pub(crate) struct RowText {
    pub(crate) title: Utf32String,
    pub(crate) keywords: Vec<Utf32String>,
    pub(crate) title_order: String,
    pub(crate) subtitle_order: String,
}

impl RowText {
    pub(crate) fn new(row: &Row) -> Self {
        Self {
            title: encode(graphemes(&row.title)),
            keywords: row.keywords.iter().map(|k| encode(graphemes(k))).collect(),
            title_order: order_key(&row.title),
            subtitle_order: row.subtitle.as_deref().map(order_key).unwrap_or_default(),
        }
    }
}

/// A query's words, each of which must match the same field. Never empty.
pub(crate) struct Query(Vec<Utf32String>);

impl Query {
    /// `None` if nothing can match: the query is blank or longer than [`MAX_QUERY_LEN`].
    pub(crate) fn new(query: &str) -> Option<Self> {
        let mut words = Vec::new();
        let mut left = MAX_QUERY_LEN;
        // Stops reading at the limit, because a paste can be of any length.
        let mut rest = query.trim_start();
        while !rest.is_empty() {
            let mut word = String::new();
            let mut end = 0;
            for grapheme in rest.graphemes(true) {
                if grapheme.starts_with(char::is_whitespace) {
                    break;
                }
                left = left.checked_sub(1)?;
                end += grapheme.len();
                word.extend(graphemes(grapheme).map(fold));
            }
            words.push(encode(word.chars()));
            rest = rest[end..].trim_start();
        }
        (!words.is_empty()).then_some(Self(words))
    }

    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }

    pub(crate) fn words(&self) -> impl Iterator<Item = Utf32Str<'_>> {
        self.0.iter().map(|word| word.slice(..))
    }
}

/// Turns ascending, distinct positions in the encoded `text` into byte ranges, joining neighbours.
pub(crate) fn byte_ranges(text: &str, positions: &[u32]) -> Vec<Range<usize>> {
    let mut ranges: Vec<Range<usize>> = Vec::new();
    let mut positions = positions.iter().peekable();
    for (position, (start, grapheme)) in (0..).zip(text.grapheme_indices(true)) {
        if positions.next_if_eq(&&position).is_none() {
            continue;
        }
        let end = start + grapheme.len();
        match ranges.last_mut() {
            Some(last) if last.end == start => last.end = end,
            _ => ranges.push(start..end),
        }
    }
    ranges
}

fn order_key(text: &str) -> String {
    text.nfc().map(replace_unstable).map(fold).collect()
}

fn graphemes(text: &str) -> impl Iterator<Item = char> {
    text.graphemes(true)
        .filter_map(|g| g.nfc().next())
        .map(replace_unstable)
}

/// What the matcher does to the text it searches, and expects to be done to a query.
fn fold(c: char) -> char {
    to_lower_case(normalize(c))
}

/// The matcher drops the accent of `č` but only lowercases `Č`, so the two would never match.
/// Replaces such capitals with the plain letter, still a capital for the word-start bonus.
fn replace_unstable(c: char) -> char {
    let once = fold(c);
    let twice = fold(once);
    if once == twice {
        c
    } else {
        twice.to_ascii_uppercase()
    }
}

/// The matcher requires ASCII text in its ASCII form. Its own conversion would use the original
/// bytes, which are not ASCII when a combining mark follows an ASCII letter.
fn encode(chars: impl Iterator<Item = char>) -> Utf32String {
    let text: String = chars.collect();
    if text.is_ascii() {
        Utf32String::Ascii(text.into())
    } else {
        Utf32String::Unicode(text.chars().collect())
    }
}
