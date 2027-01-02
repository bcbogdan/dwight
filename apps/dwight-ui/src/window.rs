use rune::{App, AppSpec};

use crate::app::{self, State};
use crate::scenes;

/// The `compact` layout's maximum size, in points.
const SIZE: (f32, f32) = (680.0, 440.0);

/// Opens the development window, or renders headlessly when given Rune's `--scene` flags.
pub fn run() {
    if renders_scene() {
        // Installed fonts vary between machines; bundled ones do not. Must precede text layout.
        rune::text::set_system_fonts(false);
    }
    App::new(AppSpec::<State> {
        scenes: scenes::all(),
        ..AppSpec::new("Dwight Development", SIZE, State::new, app::view)
    })
    .run();
}

/// Rune reads its flags only in these builds. Elsewhere `--scene` opens the normal window.
fn renders_scene() -> bool {
    cfg!(any(debug_assertions, feature = "keys-overlay"))
        && std::env::args().any(|arg| {
            let flag = arg.split('=').next();
            matches!(flag, Some("--scene" | "--rune-scene"))
        })
}
