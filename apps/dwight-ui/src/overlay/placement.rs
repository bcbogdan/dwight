//! Where the panel goes, in points. See design/dwight-ui-design.md#52-responsive-collapse.

/// The `compact` layout's maximum size.
pub const PANEL: (f32, f32) = (680.0, 440.0);

/// The tallest layout. Every layout shares its top edge, so the search field never moves.
const TALLEST: f32 = 640.0;
const GAP: f32 = 16.0;

/// One layer of `shadow_win`: vertical offset, CSS blur and black's opacity.
pub const SHADOWS: [(f32, f32, f32); 2] = [(8.0, 22.0, 0.30), (2.0, 5.0, 0.22)];

/// Transparent space around the panel, so its shadow is not cut off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Margin {
    pub top: f32,
    pub side: f32,
    pub bottom: f32,
}

pub const MARGIN: Margin = shadow_margin();

const fn shadow_margin() -> Margin {
    let mut margin = Margin {
        top: 0.0,
        side: 0.0,
        bottom: 0.0,
    };
    let mut i = 0;
    while i < SHADOWS.len() {
        let (offset, blur, _) = SHADOWS[i];
        // Rune draws three standard deviations (half the blur each) and one point of antialiasing.
        let reach = (blur * 1.5).ceil() + 1.0;
        margin.top = margin.top.max(reach - offset);
        margin.side = margin.side.max(reach);
        margin.bottom = margin.bottom.max(reach + offset);
        i += 1;
    }
    margin
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// The panel at its tallest, inside a display's `usable` area. Whole points keep the surface the
/// same size on every opening.
pub fn panel(usable: Rect) -> Rect {
    let top =
        (usable.y + (0.18 * usable.height).min((usable.height - TALLEST - GAP).max(GAP))).round();
    let width = PANEL.0.min(usable.width - 2.0 * GAP).floor().max(1.0);
    Rect {
        x: (usable.x + (usable.width - width) / 2.0).round(),
        y: top,
        width,
        height: PANEL
            .1
            .min(usable.y + usable.height - top - GAP)
            .floor()
            .max(1.0),
    }
}

/// The overlay's surface: the panel and the margin around it.
pub fn surface(panel: Rect) -> Rect {
    Rect {
        x: panel.x - MARGIN.side,
        y: panel.y - MARGIN.top,
        width: panel.width + 2.0 * MARGIN.side,
        height: panel.height + MARGIN.top + MARGIN.bottom,
    }
}

/// The index of the display holding `point`. Bounds are `[x, y, width, height]`.
pub fn containing(bounds: &[[f64; 4]], (px, py): (f64, f64)) -> Option<usize> {
    bounds
        .iter()
        .position(|[x, y, w, h]| (*x..x + w).contains(&px) && (*y..y + h).contains(&py))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn margin_fits_both_shadows() {
        let expected = Margin {
            top: 26.0,
            side: 34.0,
            bottom: 42.0,
        };
        assert_eq!(MARGIN, expected);
    }

    #[test]
    fn panel_follows_the_formula() {
        for (name, usable, expected) in [
            (
                "18% from the top",
                rect(0.0, 0.0, 1920.0, 1080.0),
                rect(620.0, 194.0, 680.0, 440.0),
            ),
            (
                "below a menu bar, above a Dock",
                rect(0.0, 33.0, 1512.0, 879.0),
                rect(416.0, 191.0, 680.0, 440.0),
            ),
            (
                "moved up so the tallest layout fits",
                rect(0.0, 24.0, 1280.0, 700.0),
                rect(300.0, 68.0, 680.0, 440.0),
            ),
            (
                "Dock on the left",
                rect(80.0, 25.0, 1360.0, 875.0),
                rect(420.0, 183.0, 680.0, 440.0),
            ),
            (
                "short",
                rect(0.0, 0.0, 800.0, 360.0),
                rect(60.0, 16.0, 680.0, 328.0),
            ),
            (
                "narrow",
                rect(0.0, 0.0, 480.0, 900.0),
                rect(16.0, 162.0, 448.0, 440.0),
            ),
        ] {
            assert_eq!(panel(usable), expected, "{name}");
        }
    }

    #[test]
    fn surface_surrounds_the_panel_with_its_margin() {
        assert_eq!(
            surface(rect(416.0, 191.0, 680.0, 440.0)),
            rect(382.0, 165.0, 748.0, 508.0)
        );
    }

    #[test]
    fn pointer_picks_one_display() {
        let displays = [[0.0, 0.0, 1512.0, 982.0], [-1920.0, -98.0, 1920.0, 1080.0]];
        assert_eq!(containing(&displays, (800.0, 400.0)), Some(0));
        assert_eq!(containing(&displays, (-1.0, -98.0)), Some(1));
        assert_eq!(containing(&displays, (0.0, 0.0)), Some(0), "shared edge");
        assert_eq!(containing(&displays, (1512.0, 400.0)), None);
    }
}
