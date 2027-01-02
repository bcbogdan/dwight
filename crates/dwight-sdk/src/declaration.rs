//! What a plugin says about itself before the host accepts it.

use std::fmt;

use crate::{ActionName, PluginId, row::EffectKind};

#[derive(Clone)]
pub struct PluginDeclaration {
    pub id: PluginId,
    pub commands: Vec<CommandDeclaration>,
}

/// A command that publishes rows to the catalog. It has no title because selecting it would do
/// nothing, so it is never searchable itself.
#[derive(Clone)]
pub struct CommandDeclaration {
    pub name: String,
    /// Requirements beyond what the actions' effects already imply. The command cannot publish
    /// without those that read.
    pub capabilities: Vec<String>,
    pub actions: Vec<ActionDeclaration>,
}

#[derive(Clone)]
pub struct ActionDeclaration {
    pub name: ActionName,
    pub title: String,
    pub effect: EffectKind,
}

/// Omits the title, which is free text that the host has not vetted.
impl fmt::Debug for ActionDeclaration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ActionDeclaration")
            .field("name", &self.name)
            .field("effect", &self.effect)
            .finish_non_exhaustive()
    }
}
