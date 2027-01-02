mod support;

use dwight_core::{
    Core,
    catalog::{CatalogView, SourceState},
    ranking::{Match, Ranker},
    registry::Origin,
};
use dwight_sdk::{
    capability::Capability,
    publish::{PublishCatalog, SourceChanges},
    row::Row,
    testing::{catalog, demo},
};
use nucleo_matcher::{
    Config, Matcher, Utf32Str,
    chars::normalize,
    pattern::{AtomKind, CaseMatching, Normalization, Pattern},
};
use support::{ManualWorker, core_with, core_with_sources};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

fn rank(core: &Core, query: &str) -> Vec<Match> {
    Ranker::default().rank(&core.catalog(), query).matches
}

fn titles(matches: &[Match]) -> Vec<&str> {
    matches.iter().map(|m| m.row().title.as_str()).collect()
}

fn ids(matches: &[Match]) -> Vec<&str> {
    matches.iter().map(|m| m.row().id.as_str()).collect()
}

fn titled(id: &str, title: &str) -> Row {
    let mut row = demo::rows().remove(0);
    row.id = id.parse().unwrap();
    row.title = title.into();
    row.actions.clear();
    row
}

#[test]
fn demo_queries_find_the_right_apps() {
    let core = core_with(demo::rows());
    assert_eq!(titles(&rank(&core, "term"))[0], "Terminal");
    assert_eq!(titles(&rank(&core, "cafe")), ["Café Notes"]);
    assert_eq!(titles(&rank(&core, "CAFÉ")), ["Café Notes"]);
    assert_eq!(titles(&rank(&core, " term ")), titles(&rank(&core, "term")));
    assert_eq!(
        ids(&rank(&core, "demo")),
        ["demo-editor-shared", "demo-editor-home"]
    );
    assert!(rank(&core, "zzz").is_empty());
}

#[test]
fn every_word_must_match_one_field() {
    let mut row = titled("split", "Alpha");
    row.keywords = vec!["beta".into(), "gamma delta".into()];
    let mut rows = demo::rows();
    rows.push(row);
    let core = core_with(rows);
    assert_eq!(titles(&rank(&core, "text edit")), ["TextEdit"]);
    for query in ["demo ed", "editor demo", "demo demo"] {
        assert_eq!(
            ids(&rank(&core, query)),
            ["demo-editor-shared", "demo-editor-home"]
        );
    }
    assert!(rank(&core, "term zzz").is_empty());

    assert_eq!(ids(&rank(&core, "delta gamma")), ["split"]);
    assert!(rank(&core, "alpha beta").is_empty());
    assert!(rank(&core, "beta gamma").is_empty());
}

#[test]
fn words_add_up_and_whitespace_does_not_count() {
    let core = core_with(demo::rows());
    let score = |query| rank(&core, query)[0].score;
    assert_eq!(score("demo editor"), score("demo") + score("editor"));
    assert_eq!(score("\u{3000} demo \t\n editor  "), score("demo editor"));
}

#[test]
fn pattern_syntax_is_literal_text() {
    let core = core_with(vec![titled("a", "Terminal"), titled("b", "^t '! e$ \\")]);
    for query in ["^t", "'", "!", "e$", "\\"] {
        assert_eq!(ids(&rank(&core, query)), ["b"], "{query}");
    }
}

#[test]
fn letters_match_themselves_in_either_case() {
    let mut ranker = Ranker::default();
    // Two vowels that join the letter before them, then three capitals whose lowercase form the
    // matcher does not know.
    let skip = ['\u{e33}', '\u{eb3}', 'Ⱥ', 'Ⱦ', '\u{1c89}'];
    let letters = ('\u{a0}'..'\u{3000}').filter(|&c| c.is_alphabetic() && !is_combining_mark(c));
    for letter in letters.filter(|c| !skip.contains(c)) {
        for title in [format!("{letter}"), format!("ab {letter}cd")] {
            let core = core_with(vec![titled("a", &title)]);
            for query in [title.clone(), title.to_lowercase(), format!("{letter}")] {
                let matches = ranker.rank(&core.catalog(), &query).matches;
                assert_eq!(matches.len(), 1, "{query} in {title}");
            }
        }
    }
    let core = core_with(vec![titled("a", "Český STRAẞE")]);
    for query in ["cesky", "ČESKÝ", "český", "strase", "STRAẞE", "straße"] {
        assert_eq!(rank(&core, query).len(), 1, "{query}");
    }
}

#[test]
fn accented_capitals_score_and_sort_as_plain_ones() {
    let core = core_with(vec![titled("2", "aC"), titled("1", "aČ")]);
    let matches = rank(&core, "c");
    assert_eq!(matches[0].score, matches[1].score);
    assert_eq!(ids(&matches), ["1", "2"]);
}

#[test]
fn the_last_row_is_scored() {
    let mut rows = catalog::rows(2_000);
    rows[1_999].title = "Xylophone".into();
    assert_eq!(titles(&rank(&core_with(rows), "xylophone")), ["Xylophone"]);
}

#[test]
fn commands_of_one_plugin_tie_by_name() {
    let mut plugin = demo::app_launcher();
    let mut other = plugin.commands[0].clone();
    other.name = "find".into();
    plugin.commands.push(other);
    let worker = ManualWorker::default();
    let core = Core::new(worker.clone());
    let grants = [Capability::AppsRead, Capability::AppsLaunch].into();
    let publishers = core.enable(Origin::Linked, plugin, &grants).unwrap();
    for (publisher, id) in publishers.iter().zip(["a", "z"]) {
        let scan = SourceChanges::default().begin_scan();
        let _reply = publisher.publish(vec![titled(id, "Same")], scan);
        worker.finish();
    }
    let matches = rank(&core, "same");
    let names: Vec<_> = matches
        .iter()
        .map(|m| m.registration.command().name())
        .collect();
    assert_eq!(names, ["find", "open"]);
}

#[test]
fn blank_and_endless_queries_match_nothing() {
    let core = core_with(vec![titled("long", &"/a".repeat(4_000))]);
    assert!(rank(&core, "").is_empty());
    assert!(rank(&core, " \t").is_empty());
    assert_eq!(rank(&core, &"/a".repeat(1_024)).len(), 1);
    assert_eq!(rank(&core, &"/a ".repeat(1_024)).len(), 1);
    assert!(rank(&core, &("/a".repeat(1_024) + "/")).is_empty());
    assert!(rank(&core, &"/a ".repeat(1_025)).is_empty());
    // More than the matcher's own 16 bits can hold.
    assert!(rank(&core, &"a ".repeat(2_048))[0].score > u32::from(u16::MAX));
}

/// Everything a result shows, in a form both rankings can produce.
#[derive(Debug, PartialEq)]
struct Shown {
    plugin: String,
    id: String,
    score: u32,
}

/// Encodes each row again through the matcher's own conversion, sorts every match and only then
/// cuts the list.
fn exhaustive(view: &CatalogView, query: &str) -> Vec<(Shown, String, String)> {
    let fold = |text: &str| -> String {
        let folded = text.nfc().map(normalize).collect::<String>();
        folded.to_lowercase()
    };
    let words = Pattern::new(
        &fold(query),
        CaseMatching::Ignore,
        Normalization::Smart,
        AtomKind::Fuzzy,
    );
    let mut all = Vec::new();
    for source in &view.sources {
        let SourceState::Ready(snapshot) = &source.state else {
            continue;
        };
        for row in snapshot.rows() {
            let fields = std::iter::once(&row.title).chain(&row.keywords);
            let scores = fields.filter_map(|field| {
                let mut matcher = Matcher::new(Config::DEFAULT);
                let field: String = field.nfc().collect();
                words.score(Utf32Str::new(&field, &mut Vec::new()), &mut matcher)
            });
            if let Some(score) = scores.max() {
                let shown = Shown {
                    plugin: source.registration.command().plugin().to_string(),
                    id: row.id.to_string(),
                    score,
                };
                let subtitle = row.subtitle.as_deref().unwrap_or_default();
                all.push((shown, fold(&row.title), fold(subtitle)));
            }
        }
    }
    all.sort_by(|(a, a_title, a_subtitle), (b, b_title, b_subtitle)| {
        b.score
            .cmp(&a.score)
            .then_with(|| a_title.cmp(b_title))
            .then_with(|| a_subtitle.cmp(b_subtitle))
            .then_with(|| a.plugin.cmp(&b.plugin))
            .then_with(|| a.id.cmp(&b.id))
    });
    all
}

#[test]
fn ranking_equals_sorting_every_row() {
    const QUERIES: [&str; 21] = [
        "e",
        "te",
        "TERM",
        "demo",
        "demo editor",
        "editor",
        "café",
        "uber",
        "economie",
        "extended",
        "utility",
        "日本",
        "편집",
        "редактор",
        "👩‍💻",
        "editor demo",
        "e e",
        "ed ition ex",
        "cafe  über",
        "日本 1",
        "notes simple",
    ];
    let mut ranker = Ranker::default();
    let two_sources = core_with_sources([
        ("@builtin/app-launcher", catalog::rows(500)),
        ("com.example.apps", catalog::rows(60)),
    ]);
    for (name, core) in [
        ("catalog-500", core_with(catalog::rows(500))),
        ("catalog-2000", core_with(catalog::rows(2_000))),
        ("two sources", two_sources),
    ] {
        let mut ties_across_the_cut = 0;
        let view = core.catalog();
        for query in QUERIES {
            let all = exhaustive(&view, query);
            assert!(!all.is_empty(), "{query}");
            if let Some([last, next]) = all.get(49..51) {
                let tied = last.0.score == next.0.score && last.1 == next.1 && last.2 == next.2;
                ties_across_the_cut += usize::from(tied);
            }
            let total = all.len();
            let expected: Vec<Shown> = all.into_iter().take(50).map(|(shown, ..)| shown).collect();
            for _ in 0..2 {
                let ranking = ranker.rank(&view, query);
                assert_eq!(ranking.total, total, "{query} in {name}");
                let actual: Vec<Shown> = ranking
                    .matches
                    .iter()
                    .map(|found| Shown {
                        plugin: found.registration.command().plugin().to_string(),
                        id: found.row().id.to_string(),
                        score: found.score,
                    })
                    .collect();
                assert_eq!(actual, expected, "{query} in {name}");
            }
        }
        assert!(ties_across_the_cut > 0, "{name}");
    }
}

#[test]
fn ties_sort_by_title_then_subtitle_then_key() {
    let with = |id: &str, title: &str, subtitle: &str| {
        let mut row = titled(id, title);
        row.subtitle = Some(subtitle.into());
        row
    };
    let core = core_with_sources([
        ("com.example.b", vec![with("a", "Édit b", "x")]),
        (
            "com.example.a",
            vec![
                with("1", "Edit c", "x"),
                with("5", "edit B", "y"),
                with("4", "Edit b", "X"),
                with("3", "EDIT b", "x"),
                titled("2", "Edit b"),
            ],
        ),
    ]);
    let matches = rank(&core, "edit");
    assert!(matches.iter().all(|m| m.score == matches[0].score));
    assert_eq!(ids(&matches), ["2", "3", "4", "a", "5", "1"]);
}

#[test]
fn only_titles_and_keywords_of_live_sources_match() {
    let mut row = demo::rows().remove(0);
    row.subtitle = Some("~/Documents".into());
    row.keywords = vec!["shell".into()];
    let core = core_with_sources([
        ("com.example.a", vec![row.clone()]),
        ("com.example.b", vec![row]),
    ]);
    for hidden in ["documents", "demo-terminal", "launch", "example"] {
        assert!(rank(&core, hidden).is_empty(), "{hidden}");
    }
    assert_eq!(rank(&core, "shell").len(), 2);

    core.revoke(&"com.example.a".parse().unwrap(), Capability::AppsRead);
    let matches = rank(&core, "shell");
    let plugins: Vec<_> = matches
        .iter()
        .map(|m| m.registration.command().plugin().as_str())
        .collect();
    assert_eq!(plugins, ["com.example.b"]);
}

#[test]
fn a_keyword_match_highlights_nothing() {
    let mut row = titled("a", "Studio has Every Long Letter");
    row.keywords = vec!["shell".into()];
    let core = core_with(vec![row]);
    assert!(rank(&core, "shell")[0].title_ranges.is_empty());
    assert_eq!(rank(&core, "studio")[0].title_ranges.len(), 1);
}

#[test]
fn ranges_cover_the_original_title() {
    for (title, query, expected) in [
        ("Terminal", "term", &["Term"][..]),
        ("System Settings", "ss", &["S", "S"]),
        ("Café Notes", "cafe n", &["Café", "N"]),
        ("TextEdit", "edit text", &["TextEdit"]),
        ("Demo Editor", "demo dem mo", &["Demo"]),
        ("Demo Editor", "editor demo", &["Demo", "Editor"]),
        ("Cafe\u{301} Notes", "café", &["Cafe\u{301}"]),
        ("Cafe\u{301} Notes", "notes", &["Notes"]),
        (
            "Re\u{301}sume\u{301}",
            "RESUME\u{301}",
            &["Re\u{301}sume\u{301}"],
        ),
        ("q\u{303}x", "qx", &["q\u{303}x"]),
        ("İstanbul", "ist", &["İst"]),
        ("ﬁle ﬂow", "ﬂow", &["ﬂow"]),
        ("日本語メモ", "メモ", &["メモ"]),
        (
            "カ\u{3099}イト\u{3099}",
            "ガイド",
            &["カ\u{3099}イト\u{3099}"],
        ),
        (
            "\u{1112}\u{1161}\u{11ab}글",
            "한글",
            &["\u{1112}\u{1161}\u{11ab}글"],
        ),
        ("Редактор", "РЕД", &["Ред"]),
        ("👩‍💻 Code 🇯🇵", "code", &["Code"]),
        ("👩‍💻 Code 🇯🇵", "👩‍💻", &["👩‍💻"]),
        ("a👩‍💻b", "ab", &["a", "b"]),
    ] {
        let core = core_with(vec![titled("a", title)]);
        let matches = rank(&core, query);
        assert_eq!(matches.len(), 1, "{title} for {query}");
        let ranges = &matches[0].title_ranges;
        let covered: Vec<&str> = ranges.iter().map(|range| &title[range.clone()]).collect();
        assert_eq!(covered, expected, "{title} for {query}");
    }
}

#[test]
fn ranges_spell_the_query_unless_a_keyword_won() {
    let core = core_with(catalog::rows(2_000));
    for query in ["e", "te", "economie", "extended edition", "ber"] {
        for found in rank(&core, query) {
            let title = &found.row().title;
            let ranges = &found.title_ranges;
            if ranges.is_empty() {
                assert!(!found.row().keywords.is_empty(), "{title}");
                continue;
            }
            assert!(ranges.windows(2).all(|pair| pair[0].end < pair[1].start));
            let covered: String = ranges.iter().map(|range| &title[range.clone()]).collect();
            let covered: String = covered.nfc().map(normalize).collect();
            assert_eq!(covered.to_lowercase(), query.replace(' ', ""), "{title}");
        }
    }
}
