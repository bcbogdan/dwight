//! Opens, types into and closes the whole overlay on a virtual desktop.
//!
//! The shell window is selected and no event names the palette, because Rune focuses a window a
//! script names. That would let typing arrive even if the overlay never asked for the keyboard.
//!
//! Headless runs handle input 60 times a second and lose keys sent in the same step as the
//! shortcut, so typing starts just after a step: 100 and 101 ms, or 233 and 234 ms.

use std::cell::RefCell;
use std::fs;

use super::*;

const PROBE: &str = "ctrl+alt+f12";
const OPEN: &str = r#""shortcut": "ctrl+alt+space""#;

#[derive(Clone, Debug, PartialEq)]
struct Seen {
    open: bool,
    query: String,
    rows: usize,
}

fn seen(open: bool, query: &str, rows: usize) -> Seen {
    Seen {
        open,
        query: query.into(),
        rows,
    }
}

thread_local! {
    static SEEN: RefCell<Vec<Seen>> = const { RefCell::new(Vec::new()) };
}

fn probe(shell: &mut Shell, _: &mut rune::Tx) {
    let open = shell.visibility.is_open();
    shell.overlay.update_if(move |panel, _| {
        let now = seen(open, &panel.query.text, panel.rows);
        SEEN.with_borrow_mut(|all| all.push(now));
        false
    });
}

fn text(text: &str) -> String {
    format!(r#""type": "type", "text": "{text}", "every": 0"#)
}

fn key(name: &str) -> String {
    format!(r#""type": "key", "name": "{name}""#)
}

/// Runs `(milliseconds, event)` pairs and returns the overlay's state at each `PROBE`.
fn play(name: &str, events: &[(u32, String)]) -> Vec<Seen> {
    // Other builds ignore Rune's flags and would open the real overlay.
    if !cfg!(any(debug_assertions, feature = "keys-overlay")) {
        panic!("overlay tests need a debug build or the keys-overlay feature");
    }
    let events: Vec<_> = events
        .iter()
        .map(|(ms, event)| format!(r#"{{"t": {}, {event}}}"#, f64::from(*ms) / 1000.0))
        .collect();
    let script = format!(
        r#"{{"displays": [{{"id": 1, "frame": [0, 0, 1512, 982], "scale": 2, "primary": true}}],
            "events": [{}]}}"#,
        events.join(",")
    );
    let dir = std::env::temp_dir().join(format!("dwight-overlay-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("script.json"), script).unwrap();
    let path = |file| dir.join(file).to_str().unwrap().to_owned();
    let args = [
        "--window".into(),
        "shell".into(),
        "--script".into(),
        path("script.json"),
        "--tree".into(),
        path("tree.json"),
    ];
    SEEN.take();
    rune::try_run_windows_with_args(RunOptions { accessory: true }, args, |_| {
        vec![WindowSpec::from_app(
            "shell",
            app(false).global_shortcut(PROBE, probe),
        )]
    })
    .unwrap();
    fs::remove_dir_all(dir).unwrap();
    SEEN.take()
}

fn at(ms: u32, event: impl Into<String>) -> (u32, String) {
    (ms, event.into())
}

fn look(ms: u32) -> (u32, String) {
    (ms, format!(r#""shortcut": "{PROBE}""#))
}

#[test]
fn keys_right_after_the_shortcut_arrive_once() {
    let states = play(
        "early-keys",
        &[look(50), at(100, OPEN), at(101, text("term")), look(300)],
    );
    assert_eq!(states, [seen(false, "", 1), seen(true, "term", 1)]);
}

#[test]
fn one_escape_closes_and_gives_the_keyboard_back() {
    let states = play(
        "escape",
        &[
            at(100, OPEN),
            at(101, text("term")),
            at(200, key("Down")),
            look(300),
            at(400, key("Escape")),
            at(500, text("later")),
            look(700),
        ],
    );
    assert_eq!(states, [seen(true, "term", 8), seen(false, "", 1)]);
}

#[test]
fn reopening_starts_empty_and_takes_early_keys() {
    let states = play(
        "reopen",
        &[
            at(100, OPEN),
            at(101, text("term")),
            at(200, OPEN),
            look(210),
            at(233, OPEN),
            at(234, text("xy")),
            look(400),
        ],
    );
    assert_eq!(states, [seen(false, "", 1), seen(true, "xy", 1)]);
}

#[test]
fn losing_focus_closes_once() {
    let states = play(
        "focus-loss",
        &[
            at(100, OPEN),
            at(101, text("term")),
            at(300, r#""window": "shell""#),
            look(400),
            at(500, OPEN),
            at(501, text("xy")),
            look(700),
        ],
    );
    assert_eq!(states, [seen(false, "", 1), seen(true, "xy", 1)]);
}

/// Points on the surface: a row, the padding under it, the space beside the field and the field.
#[test]
fn clicks_inside_leave_the_keyboard_with_the_search_field() {
    for (name, x, y) in [
        ("row", 300, 116),
        ("padding", 300, 142),
        ("search-row", 300, 70),
        ("field", 300, 93),
    ] {
        for kind in ["tap", "secondary-click"] {
            let states = play(
                &format!("{kind}-{name}"),
                &[
                    at(100, OPEN),
                    at(200, format!(r#""type": "{kind}", "x": {x}, "y": {y}"#)),
                    at(300, text("term")),
                    look(400),
                    at(500, key("Escape")),
                    look(600),
                ],
            );
            assert_eq!(
                states,
                [seen(true, "term", 1), seen(false, "", 1)],
                "{kind} on {name}"
            );
        }
    }
}

/// Each pair lands in one step, before the overlay has hidden.
#[test]
fn keys_typed_while_closing_do_not_come_back() {
    for (name, first, second) in [
        ("after-escape", key("Escape"), text("x")),
        ("before-shortcut", text("x"), OPEN.into()),
        ("row-before-shortcut", key("Down"), OPEN.into()),
        (
            "before-focus-loss",
            text("x"),
            r#""window": "shell""#.into(),
        ),
    ] {
        let states = play(
            name,
            &[
                at(100, OPEN),
                at(200, first),
                at(200, second),
                look(300),
                at(400, OPEN),
                look(500),
            ],
        );
        assert_eq!(states, [seen(false, "", 1), seen(true, "", 1)], "{name}");
    }
}

#[test]
fn command_q_quits() {
    let states = play(
        "quit",
        &[
            at(100, OPEN),
            look(200),
            at(300, format!(r#"{}, "cmd": true"#, key("q"))),
            look(500),
        ],
    );
    assert_eq!(states, [seen(true, "", 1)]);
}
