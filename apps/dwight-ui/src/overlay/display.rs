//! Reads displays and the pointer from the OS.

use rune::{Display, DisplayTarget, OverlayPlacement};

use super::placement::{self, Rect};

/// The pointer's display, or the primary one, with the surface's place on it.
pub fn target() -> Option<(DisplayTarget, OverlayPlacement)> {
    let displays = rune::displays();
    let bounds: Vec<_> = displays.iter().map(Display::native_bounds).collect();
    let primary = displays.iter().position(|display| display.primary);
    let index = primary
        .and_then(|primary| pointer(bounds[primary][3]))
        .and_then(|at| placement::containing(&bounds, at))
        .or(primary)
        .unwrap_or(0);
    let display = displays.get(index)?;
    let target = match (display.native_id(), &display.id) {
        (Some(id), _) => DisplayTarget::Native(id),
        (None, Some(id)) => DisplayTarget::Id(id.clone()),
        (None, None) => DisplayTarget::Primary,
    };
    let Rect {
        x,
        y,
        width,
        height,
    } = placement::surface(placement::panel(usable(display)));
    Some((
        target,
        OverlayPlacement::Rect {
            x,
            y,
            width,
            height,
        },
    ))
}

/// Rune reports pixels from the desktop's corner; a placement takes points from the display's.
fn usable(display: &Display) -> Rect {
    let ((x, y), (width, height)) = display.work_area();
    let points = |pixels: f64| (pixels / display.scale) as f32;
    Rect {
        x: points(f64::from(x - display.position.0)),
        y: points(f64::from(y - display.position.1)),
        width: points(f64::from(width)),
        height: points(f64::from(height)),
    }
}

/// Rune can target the pointer's display but does not say which one it is, and the position
/// depends on that. Headless runs have virtual displays, so the real pointer means nothing there.
#[cfg(target_os = "macos")]
fn pointer(primary_height: f64) -> Option<(f64, f64)> {
    if rune::is_headless() {
        return None;
    }
    let at = rune_objc::app_kit::NSEvent::mouse_location();
    // AppKit measures up from the primary display's bottom edge.
    Some((at.x, primary_height - at.y))
}

#[cfg(not(target_os = "macos"))]
fn pointer(_: f64) -> Option<(f64, f64)> {
    None
}
