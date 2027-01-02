//! Whether the overlay is open, and recovery when it could not be shown.

use std::cell::Cell;
use std::time::{Duration, Instant};

/// The native overlay, so tests can make it fail.
pub trait Surface {
    /// Shows the overlay and takes the keyboard.
    fn show(&self);
    fn hide(&self);
    /// Why it cannot be shown, until a later `show` succeeds.
    fn failure(&self) -> Option<String>;
}

#[derive(Default)]
pub struct Visibility {
    open: Cell<bool>,
    /// Logs how long openings take and what the surface did.
    pub stats: bool,
    opening: Cell<Option<Opening>>,
}

#[derive(Clone, Copy)]
struct Opening {
    pressed: Instant,
    shown: Instant,
}

impl Visibility {
    pub fn new(stats: bool) -> Self {
        Self {
            stats,
            ..Self::default()
        }
    }

    /// The shortcut: opens the overlay, or closes it if open. Returns whether it closed.
    pub fn toggle(&self, surface: &impl Surface) -> bool {
        let pressed = Instant::now();
        // A failed show sends no focus event, and Rune announces only the first failure. Going by
        // `open` alone, this press would close an overlay nobody can see.
        let failure = surface.failure();
        if self.open.get() && failure.is_none() {
            return self.close(surface);
        }
        self.open.set(true);
        surface.show();
        self.opening.set(Some(Opening {
            pressed,
            shown: Instant::now(),
        }));
        if let Some(failure) = failure {
            eprintln!("dwight: retrying the overlay, which could not open: {failure}");
        }
        false
    }

    /// Returns whether it was open. Hiding takes the keyboard away, which calls this again.
    pub fn close(&self, surface: &impl Surface) -> bool {
        let was_open = self.open.replace(false);
        if was_open {
            surface.hide();
        }
        was_open
    }

    /// The overlay is certainly on screen, even if Rune recovered it after a failure.
    pub fn keyboard_gained(&self) {
        self.open.set(true);
        let opening = self.opening.take();
        if self.stats
            && let Some(Opening { pressed, shown }) = opening
        {
            eprintln!("{}", timing(shown - pressed, pressed.elapsed()));
        }
    }

    /// Cancels the failed opening, so it cannot appear later, and lets the next press try again.
    pub fn unavailable(&self, surface: &impl Surface) {
        self.open.set(false);
        surface.hide();
        eprintln!(
            "dwight: the overlay could not open: {}. Press the shortcut to try again.",
            surface.failure().as_deref().unwrap_or("no reason given")
        );
    }

    #[cfg(test)]
    pub fn is_open(&self) -> bool {
        self.open.get()
    }
}

fn timing(show: Duration, keyboard: Duration) -> String {
    let ms = |duration: Duration| duration.as_secs_f64() * 1000.0;
    format!(
        "dwight: overlay timing from shortcut: show called {:.2} ms, keyboard gained {:.2} ms",
        ms(show),
        ms(keyboard)
    )
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    #[derive(Default)]
    struct Fake {
        calls: RefCell<Vec<&'static str>>,
        failure: Option<String>,
    }

    impl Surface for Fake {
        fn show(&self) {
            self.calls.borrow_mut().push("show");
        }
        fn hide(&self) {
            self.calls.borrow_mut().push("hide");
        }
        fn failure(&self) -> Option<String> {
            self.failure.clone()
        }
    }

    #[test]
    fn presses_alternate() {
        let (visibility, surface) = (Visibility::default(), Fake::default());
        assert!(!visibility.toggle(&surface));
        assert!(visibility.toggle(&surface));
        assert!(!visibility.toggle(&surface));
        assert_eq!(*surface.calls.borrow(), ["show", "hide", "show"]);
    }

    #[test]
    fn closing_twice_hides_once() {
        let (visibility, surface) = (Visibility::default(), Fake::default());
        visibility.toggle(&surface);
        assert!(visibility.close(&surface));
        assert!(!visibility.close(&surface));
        assert_eq!(*surface.calls.borrow(), ["show", "hide"]);
    }

    #[test]
    fn every_press_retries_while_showing_fails() {
        let surface = Fake {
            failure: Some("no GPU".into()),
            ..Fake::default()
        };
        let visibility = Visibility::default();
        visibility.toggle(&surface);
        visibility.unavailable(&surface);
        // Rune does not announce these.
        visibility.toggle(&surface);
        visibility.toggle(&surface);
        assert_eq!(*surface.calls.borrow(), ["show", "hide", "show", "show"]);

        let recovered = Fake::default();
        assert!(visibility.toggle(&recovered), "a visible overlay closes");
    }

    #[test]
    fn an_overlay_that_recovers_by_itself_can_be_closed() {
        let (visibility, surface) = (Visibility::default(), Fake::default());
        visibility.toggle(&surface);
        visibility.unavailable(&surface);
        visibility.keyboard_gained();
        assert!(visibility.close(&surface));
    }

    #[test]
    fn timing_counts_from_the_shortcut() {
        assert_eq!(
            timing(Duration::from_micros(250), Duration::from_micros(9_500)),
            "dwight: overlay timing from shortcut: show called 0.25 ms, keyboard gained 9.50 ms"
        );
    }
}
