//! Types shared by Dwight's core, its plugins and its OS adapters.
//!
//! OS adapters implement the traits in [`apps`] and [`launch`]; the core and plugins call them.
//! The contract is the same for all of them:
//!
//! - Calling a method or polling its future never blocks. The adapter does slow work on its own
//!   bounded worker and replies from any thread. The traits assume no particular async runtime.
//! - Dropping a future abandons the request, and work that has not started must not start. It never
//!   undoes a change already committed or a batch already published.
//! - Errors and `Debug` output never contain a native path.

pub mod apps;
pub mod capability;
pub mod clock;
pub mod commit;
pub mod declaration;
mod id;
pub mod launch;
pub mod publish;
pub mod row;
#[cfg(feature = "testing")]
pub mod testing;

use std::pin::Pin;

pub use id::{ActionName, CommandId, IdError, PluginId};

pub type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send>>;
