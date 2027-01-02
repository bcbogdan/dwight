//! Named states that `--scene` renders. Each group has its own file and one line in `all`.

mod shell;

use crate::app::State;

/// A `group/state` name and the change it makes to the initial state.
pub type Scene = (&'static str, fn(&mut State));

/// Call once: Rune wants a `'static` list, so this leaks it.
pub fn all() -> &'static [Scene] {
    [shell::SCENES].concat().leak()
}
