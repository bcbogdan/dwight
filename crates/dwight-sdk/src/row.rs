//! Searchable rows and the actions they offer.

use std::{fmt, str::FromStr, sync::Arc};

use crate::{ActionName, IdError, apps::AppTarget, capability::Capability, id::check_opaque_id};

/// An item's identity within its command, chosen by the plugin and stored in ranking history.
/// The grammar admits no path separator.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ItemId(Arc<str>);

impl ItemId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for ItemId {
    type Err = IdError;

    fn from_str(id: &str) -> Result<Self, IdError> {
        check_opaque_id(id)?;
        Ok(Self(id.into()))
    }
}

impl fmt::Display for ItemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Row {
    pub id: ItemId,
    pub title: String,
    pub subtitle: Option<String>,
    pub keywords: Vec<String>,
    /// Only actions that apply to this row. An action's shortcut follows from its position in the
    /// command's declaration, so leaving one out never moves another into its place.
    pub actions: Vec<RowAction>,
}

impl fmt::Debug for Row {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Row")
            .field("id", &self.id)
            .field("actions", &self.actions)
            .finish_non_exhaustive()
    }
}

/// A declared action bound to exactly what it would do for this row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowAction {
    pub name: ActionName,
    pub effect: Effect,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    LaunchApp(AppTarget),
}

impl Effect {
    pub fn kind(&self) -> EffectKind {
        match self {
            Self::LaunchApp(_) => EffectKind::LaunchApp,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectKind {
    LaunchApp,
}

impl EffectKind {
    pub fn required_capability(self) -> Capability {
        match self {
            Self::LaunchApp => Capability::AppsLaunch,
        }
    }

    /// What publishing a row with this effect reveals, and so requires.
    pub fn read_capability(self) -> Capability {
        match self {
            Self::LaunchApp => Capability::AppsRead,
        }
    }
}
