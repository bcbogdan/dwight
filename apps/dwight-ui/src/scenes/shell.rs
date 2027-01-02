use super::Scene;
use crate::app::Hint;
use crate::glyph;

pub const SCENES: &[Scene] = &[
    ("shell/empty", |_| {}),
    // Every bundled keyboard symbol, in the footer that will show them.
    ("shell/glyphs", |state| {
        state.hints = [
            (&glyph::COMMAND, "Command"),
            (&glyph::CONTROL, "Control"),
            (&glyph::OPTION, "Option"),
            (&glyph::SHIFT, "Shift"),
            (&glyph::RETURN, "Return"),
        ]
        .map(|(key, label)| Hint { key, label })
        .into();
    }),
];
