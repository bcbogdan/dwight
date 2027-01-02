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

pub type Clock = fn() -> Instant;

#[derive(Default)]
pub struct Visibility {
    open: Cell<bool>,
    /// Set to log what each opening took.
    clock: Option<Clock>,
    opening: Cell<Option<Opening>>,
}

#[derive(Clone, Copy)]
struct Opening {
    pressed: Instant,
    shown: Instant,
}

impl Visibility {
    pub fn new(clock: Option<Clock>) -> Self {
        Self {
            clock,
            ..Self::default()
        }
    }

    pub fn logs_stats(&self) -> bool {
        self.clock.is_some()
    }

    /// The shortcut: opens the overlay, or closes it if open.
    pub fn toggle(&self, surface: &impl Surface) {
        let pressed = self.clock.map(|now| now());
        // A failed show sends no focus event, and Rune announces only the first failure. Going by
        // `open` alone, this press would close an overlay nobody can see.
        let failure = surface.failure();
        if self.open.get() && failure.is_none() {
            return self.close(surface);
        }
        self.open.set(true);
        surface.show();
        self.opening
            .set(self.clock.zip(pressed).map(|(now, pressed)| Opening {
                pressed,
                shown: now(),
            }));
        if let Some(failure) = failure {
            eprintln!("dwight: retrying the overlay, which could not open: {failure}");
        }
    }

    /// Hiding takes the keyboard away, which calls this again.
    pub fn close(&self, surface: &impl Surface) {
        if self.open.replace(false) {
            surface.hide();
        }
    }

    /// The overlay is certainly on screen, even if Rune recovered it after a failure. Returns
    /// what opening took, if that is logged.
    pub fn keyboard_gained(&self) -> Option<String> {
        self.open.set(true);
        let (now, Opening { pressed, shown }) = self.clock.zip(self.opening.take())?;
        Some(timing(shown - pressed, now() - pressed))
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
        visibility.toggle(&surface);
        visibility.toggle(&surface);
        visibility.toggle(&surface);
        assert_eq!(*surface.calls.borrow(), ["show", "hide", "show"]);
    }

    #[test]
    fn closing_twice_hides_once() {
        let (visibility, surface) = (Visibility::default(), Fake::default());
        visibility.toggle(&surface);
        visibility.close(&surface);
        visibility.close(&surface);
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
        visibility.toggle(&recovered);
        assert_eq!(*recovered.calls.borrow(), ["hide"]);
    }

    #[test]
    fn an_overlay_that_recovers_by_itself_can_be_closed() {
        let (visibility, surface) = (Visibility::default(), Fake::default());
        visibility.toggle(&surface);
        visibility.unavailable(&surface);
        visibility.keyboard_gained();
        visibility.close(&surface);
        assert_eq!(*surface.calls.borrow(), ["show", "hide", "hide"]);
    }

    thread_local! {
        static READS: Cell<u32> = const { Cell::new(0) };
        static START: Instant = Instant::now();
    }

    /// Each reading is 3 ms after the last.
    fn ticking() -> Instant {
        START.with(|start| *start + Duration::from_millis(3) * READS.replace(READS.get() + 1))
    }

    #[test]
    fn timing_counts_from_the_shortcut() {
        let (visibility, surface) = (Visibility::new(Some(ticking)), Fake::default());
        visibility.toggle(&surface);
        assert_eq!(
            visibility.keyboard_gained().unwrap(),
            "dwight: overlay timing from shortcut: show called 3.00 ms, keyboard gained 6.00 ms"
        );
        assert_eq!(visibility.keyboard_gained(), None);
    }

    #[test]
    fn nothing_is_timed_unless_asked() {
        let (visibility, surface) = (Visibility::default(), Fake::default());
        visibility.toggle(&surface);
        assert_eq!(visibility.keyboard_gained(), None);
    }
}
