use rune::{App, AppSpec, CpuFirst};

use crate::app::{self, State};
use crate::scenes;

/// The `compact` layout's maximum size, in points.
const SIZE: (f32, f32) = (680.0, 440.0);

/// Opens the development window, or renders headlessly when given Rune's `--scene` flags.
pub fn run() {
    let mut app = App::new(AppSpec::<State> {
        scenes: scenes::all(),
        ..AppSpec::new("Dwight Development", SIZE, State::new, app::view)
    });
    if renders_scene() {
        // Installed fonts and the GPU vary between machines. Bundled fonts and the software
        // renderer do not. This must run before the first text layout.
        rune::text::set_system_fonts(false);
        app = app.cpu_first(CpuFirst::Only);
    }
    app.run();
}

/// Rune reads its flags only in these builds. Elsewhere `--scene` opens the normal window.
fn renders_scene() -> bool {
    cfg!(any(debug_assertions, feature = "keys-overlay"))
        && std::env::args().any(|arg| {
            let flag = arg.split('=').next();
            matches!(flag, Some("--scene" | "--rune-scene"))
        })
}
