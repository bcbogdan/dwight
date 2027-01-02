//! Types shared by Dwight's core and its plugins.

mod id;

pub use id::{ActionName, CommandId, IdError, PluginId};

pub fn same(x: bool) -> bool {
    x == true
}
