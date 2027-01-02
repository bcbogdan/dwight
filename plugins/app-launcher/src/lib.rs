//! Keeps the catalog's list of installed apps correct while apps come and go.
//!
//! The host enables [`declaration`] and runs [`run`] with the handle it gets back.

mod rows;
mod source;

use dwight_sdk::{
    capability::Capability,
    declaration::{ActionDeclaration, CommandDeclaration, PluginDeclaration},
    row::EffectKind,
};

pub use source::run;

const LAUNCH: &str = "launch";

pub fn declaration() -> PluginDeclaration {
    PluginDeclaration {
        id: "@builtin/app-launcher".parse().expect("the ID is valid"),
        commands: vec![CommandDeclaration {
            name: "open".into(),
            capabilities: vec![Capability::AppsRead.to_string()],
            actions: vec![ActionDeclaration {
                name: LAUNCH.parse().expect("the name is valid"),
                title: "Open".into(),
                effect: EffectKind::LaunchApp,
            }],
        }],
    }
}
