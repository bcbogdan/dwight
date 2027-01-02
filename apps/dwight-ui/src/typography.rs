//! Type styles and text scale from `design/dwight-ui-design.md`, section 3.

use rune::Cx;
use rune::tok::{Family, TextStyle};

use crate::fonts;

/// Sizes at 100%. `TextScale::style` turns one into a style Rune can draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Type {
    size: f32,
    line: f32,
    weight: f32,
    family: &'static str,
}

const fn ui(size: f32, line: f32, weight: f32) -> Type {
    Type {
        size,
        line,
        weight,
        family: fonts::UI,
    }
}

pub const INPUT: Type = ui(15.0, 22.0, 400.0);
pub const LABEL: Type = ui(11.0, 16.0, 600.0);

/// The system's text scale, limited to the supported 100 to 200%.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextScale(f32);

impl TextScale {
    /// The only place the scale enters the view, so another source can replace it here.
    /// In practice macOS always gives 100%. See LAUNCH-03 in `docs/implementation/deviations.md`.
    pub fn of_system<S>(cx: &Cx<S>) -> Self {
        Self::new(cx.system_text_scale())
    }

    fn new(scale: f32) -> Self {
        Self(scale.clamp(1.0, 2.0))
    }

    /// Scales text, icon and bar sizes. Spacing, rails and radii stay fixed.
    pub fn size(self, points: f32) -> f32 {
        points * self.0
    }

    pub fn style(self, style: Type) -> TextStyle {
        TextStyle::new(self.size(style.size), style.weight)
            .lh(self.size(style.line))
            .family(Family::Named(style.family))
    }

    pub fn line(self, style: Type) -> f32 {
        self.size(style.line)
    }
}
