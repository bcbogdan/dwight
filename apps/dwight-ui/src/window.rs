use rune::{App, AppSpec};

use crate::app::{self, State};
use crate::{overlay, scenes};

/// The `compact` layout's maximum size, in points.
const SIZE: (f32, f32) = (680.0, 440.0);

/// Opens the development window, or the overlay with `--overlay`. Renders headlessly when given
/// Rune's `--scene` flags.
pub fn run() {
    if renders_scene() {
        // Installed fonts vary between machines; bundled ones do not. Must precede text layout.
        rune::text::set_system_fonts(false);
    }
    if let Some((args, stats)) = overlay_args() {
        if let Err(error) = overlay::run(args, stats) {
            eprintln!("dwight: {error}");
            std::process::exit(1);
        }
        return;
    }
    App::new(AppSpec::<State> {
        scenes: scenes::all(),
        ..AppSpec::new("Dwight Development", SIZE, State::new, app::view)
    })
    .run();
}

/// With `--overlay` or `--overlay-stats`, the flags left for Rune and whether to log
/// statistics. Rune rejects flags it does not know.
fn overlay_args() -> Option<(Vec<String>, bool)> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let has = |flag| args.iter().any(|arg| arg == flag);
    let (overlay, stats) = (has("--overlay"), has("--overlay-stats"));
    (overlay || stats).then(|| {
        let rune = args
            .into_iter()
            .filter(|arg| arg != "--overlay" && arg != "--overlay-stats")
            .collect();
        (rune, stats)
    })
}

/// Rune reads its flags only in these builds. Elsewhere `--scene` opens the normal window.
fn renders_scene() -> bool {
    cfg!(any(debug_assertions, feature = "keys-overlay"))
        && std::env::args().any(|arg| {
            let flag = arg.split('=').next();
            matches!(flag, Some("--scene" | "--rune-scene"))
        })
}
