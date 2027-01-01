use dwight_sdk::ui::{View, action, compact, grid, list, miller, preview, row, text};

#[test]
fn all_layouts_round_trip_without_a_renderer() {
    let rows = || {
        [row("a", "Alpha")
            .preview(text("A"))
            .action(action("pick", "Pick"))]
    };
    for (name, view) in [
        ("compact", compact(rows())),
        ("list", list(rows())),
        ("preview", preview(rows())),
        (
            "miller",
            miller([row("root", "Root").has_children(true)], rows()),
        ),
        ("grid", grid(rows())),
    ] {
        let wire = serde_json::to_value(&view).unwrap();
        assert_eq!(wire["layout"], name);
        assert_eq!(wire.get("parent").is_some(), name == "miller");
        assert_eq!(wire["items"][0]["preview"]["value"]["content"], "A");
        assert_eq!(serde_json::from_value::<View>(wire).unwrap(), view);
    }
}
