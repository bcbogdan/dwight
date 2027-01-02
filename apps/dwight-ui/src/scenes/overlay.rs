use super::Scene;
use crate::overlay::Panel;

/// Run with `--overlay --window palette`.
pub const SCENES: &[Scene<Panel>] = &[
    ("overlay/one-row", |_| {}),
    ("overlay/eight-rows", |panel| panel.rows = 8),
];
