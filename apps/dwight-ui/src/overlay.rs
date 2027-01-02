//! The resident overlay: hidden until the global shortcut, then above the current app, which
//! stays active while the overlay has the keyboard.

mod display;
mod panel;
mod placement;
#[cfg(test)]
mod tests;
mod visibility;

pub use panel::Panel;

use std::rc::Rc;

use rune::{
    App, AppHandle, AppSpec, Cx, KeyPolicy, OverlayHandle, OverlayInput, OverlayLevel,
    OverlayOptions, OverlaySpec, RunOptions, WindowSpec, el,
};

use crate::scenes;
use placement::{MARGIN, PANEL};
use visibility::{Surface, Visibility};

const SHORTCUT: &str = "ctrl+alt+space";

/// Owns the shortcut. It has no window of its own.
struct Shell {
    overlay: OverlayHandle<Panel>,
    visibility: Rc<Visibility>,
}

impl Shell {
    fn shortcut(&mut self) {
        if self.visibility.toggle(&self.overlay) {
            self.overlay.update(|panel, tx| panel.reset(tx));
        }
    }
}

impl Surface for OverlayHandle<Panel> {
    fn show(&self) {
        if let Some((display, place)) = display::target() {
            self.set_display(display);
            self.set_placement(Some(place));
        }
        OverlayHandle::show(self);
        self.request_keys();
    }

    fn hide(&self) {
        OverlayHandle::hide(self);
    }

    fn failure(&self) -> Option<String> {
        OverlayHandle::failure(self)
    }
}

/// Runs until quit. `args` are Rune's own flags; `stats` logs what each opening took.
pub fn run(args: Vec<String>, stats: bool) -> Result<(), String> {
    rune::try_run_windows_with_args(RunOptions { accessory: true }, args, move |_| {
        vec![WindowSpec::from_app("shell", app(stats))]
    })
}

fn app(stats: bool) -> App<Shell> {
    let visibility = Rc::new(Visibility::new(stats));
    let size = (
        PANEL.0 + 2.0 * MARGIN.side,
        PANEL.1 + MARGIN.top + MARGIN.bottom,
    );
    let spec = OverlaySpec::new("palette", size, panel::view)
        .options(OverlayOptions {
            level: OverlayLevel::AboveStatus,
            input: OverlayInput::Regions,
            keys: KeyPolicy::OnDemand,
            prewarm: true,
            ..Default::default()
        })
        .scenes(scenes::overlay::SCENES)
        .on_focus(panel::focus)
        .on_availability(panel::availability);

    let mut app = App::new(AppSpec::new(
        "Dwight Development",
        (1.0, 1.0),
        || unreachable!("`init` below builds the state"),
        |_: &Shell, _: &mut Cx<Shell>| el(),
    ))
    .windowless();
    let overlay = app.overlay(spec, Panel::new(visibility.clone()));
    let window = overlay.clone();
    overlay.update(|panel, tx| {
        panel.window = Some(window);
        panel.focus_search(tx);
    });
    let handle = app.handle();
    // Registration needs the running app, which is when this runs.
    app.handle().update(move |_, _| register(&handle));
    app.init(move || Shell {
        overlay,
        visibility,
    })
}

fn register(app: &AppHandle<Shell>) {
    let chord = SHORTCUT.parse().expect("a valid shortcut");
    if let Err(error) = app.register_shortcut(chord, |shell, _| shell.shortcut()) {
        // Nothing else can open Dwight yet, so staying would leave an unreachable process.
        eprintln!(
            "dwight: could not register {SHORTCUT}: {error}. \
             Quit the app using it, such as another Dwight, then start again."
        );
        std::process::exit(1);
    }
    eprintln!(
        "dwight: ready. {SHORTCUT} opens the overlay. To quit, press Cmd+Q in it or Ctrl+C here."
    );
}
