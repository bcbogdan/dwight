//! Generated catalogs of any size, for [`app_launcher`](super::demo::app_launcher) to publish.

use super::demo;
use crate::{
    apps::{AppTarget, InstallVersion},
    row::Row,
};

/// `rows(500)` is `catalog-500`, and so on for 2,000 and 4,000. A smaller catalog is the start of a
/// larger one. The last rows of `catalog-4000` are the best matches for `comet`.
///
/// Every eighth row is a Demo Editor with one of three subtitles, so ties reach down to the
/// ID. IDs are in no useful order.
pub fn rows(count: usize) -> Vec<Row> {
    (0..count).map(row).collect()
}

const ADJECTIVES: [&str; 7] = [
    "Simple", "Remote", "Better", "Open", "Secure", "Tiny", "Green",
];
const NOUNS: [&str; 11] = [
    "Terminal", "Editor", "Notes", "Player", "Meter", "Center", "Reader", "Tester", "Keeper",
    "Sheet", "Planner",
];

fn row(index: usize) -> Row {
    let adjective = ADJECTIVES[index % ADJECTIVES.len()];
    let noun = NOUNS[index % NOUNS.len()];
    let number = index / 8;
    let title = match index % 8 {
        _ if (3_996..4_000).contains(&index) => "Late Comet".into(),
        0 => "Demo Editor".into(),
        1 => format!("{adjective} {noun}"),
        2 => format!("{adjective}{noun} {number}"),
        3 => format!("Café Économie {noun} {number}"),
        // The same accents as separate combining marks.
        4 => format!("Cafe\u{301} U\u{308}ber {noun} {number}"),
        5 => format!(
            "{} {number}",
            ["日本語メモ", "한국어 편집기", "Редактор", "محرر"][number % 4]
        ),
        6 => format!("👩‍💻 {noun} ﬁles {number}"),
        _ => format!(
            "{adjective} {} {noun} {number}",
            "extended edition ".repeat(20)
        ),
    };
    // Odd, so distinct for every index below 65,536.
    let id = format!("app-{:04x}", index * 40_503 % 65_536);
    let [high, low] = u16::try_from(index).expect("a small catalog").to_be_bytes();
    let mut digest = [0; 32];
    digest[..2].copy_from_slice(&[high, low]);
    Row {
        id: id.parse().expect("the ID is valid"),
        title,
        subtitle: (index % 8 < 2).then(|| format!("/Applications/Folder {}", number % 3)),
        keywords: if index.is_multiple_of(5) {
            vec![noun.to_lowercase(), "utility".into()]
        } else {
            Vec::new()
        },
        actions: vec![demo::open(AppTarget {
            id: id.parse().expect("the ID is valid"),
            version: InstallVersion::from_digest(digest),
        })],
    }
}
