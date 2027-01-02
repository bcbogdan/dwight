//! Which commands exist, who owns them and what they may currently do.

use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    fmt,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use dwight_sdk::{
    CommandId, IdError, PluginId,
    capability::{Capability, UnknownCapability},
    declaration::{ActionDeclaration, CommandDeclaration, PluginDeclaration},
    publish::InvalidRows,
    row::{Effect, Row},
};

/// One enablement of one command. Never reused, stored or accepted from outside the process.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RegistrationId(u64);

impl RegistrationId {
    /// Unique in the whole process, so a handle means nothing to any other registry.
    fn fresh() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

/// Where a declaration came from, as established by the host rather than claimed by the plugin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Linked,
    External,
}

/// An accepted command. Immutable, so a batch can be validated against it without the core's lock.
#[derive(Debug)]
pub struct Registration {
    id: RegistrationId,
    command: CommandId,
    /// Needed to publish at all.
    reads: BTreeSet<Capability>,
    uses: BTreeSet<Capability>,
    actions: Vec<ActionDeclaration>,
}

impl Registration {
    pub fn id(&self) -> RegistrationId {
        self.id
    }

    pub fn command(&self) -> &CommandId {
        &self.command
    }

    pub fn actions(&self) -> &[ActionDeclaration] {
        &self.actions
    }

    /// Checks a whole batch. Being valid does not make it publishable: the registration may have
    /// been retired since.
    pub fn validate(&self, rows: &[Row]) -> Result<(), InvalidRows> {
        check_limits(rows)?;
        let mut items = HashSet::with_capacity(rows.len());
        for row in rows {
            if !items.insert(&row.id) {
                return Err(InvalidRows::DuplicateItem);
            }
            for (index, action) in row.actions.iter().enumerate() {
                let declared = self.actions.iter().any(|declaration| {
                    declaration.name == action.name && declaration.effect == action.effect.kind()
                });
                if !declared {
                    return Err(InvalidRows::UndeclaredAction);
                }
                let Effect::LaunchApp(target) = &action.effect;
                if target.id != row.id {
                    return Err(InvalidRows::MismatchedTarget);
                }
                if row.actions[..index].iter().any(|a| a.name == action.name) {
                    return Err(InvalidRows::RepeatedAction);
                }
            }
        }
        Ok(())
    }
}

const MAX_ROWS: usize = 5_000;
const MAX_FIELD_LEN: usize = 64 * 1024;
const MAX_TEXT_LEN: usize = 4 * 1024 * 1024;

fn check_limits(rows: &[Row]) -> Result<(), InvalidRows> {
    if rows.len() > MAX_ROWS {
        return Err(InvalidRows::LimitExceeded);
    }
    let mut total = 0;
    for row in rows {
        let text = [row.id.as_str(), &row.title]
            .into_iter()
            .chain(row.subtitle.as_deref())
            .chain(row.keywords.iter().map(String::as_str))
            .chain(row.actions.iter().flat_map(|action| {
                let Effect::LaunchApp(target) = &action.effect;
                [action.name.as_str(), target.id.as_str()]
            }));
        for field in text {
            total += field.len();
            if field.len() > MAX_FIELD_LEN || total > MAX_TEXT_LEN {
                return Err(InvalidRows::LimitExceeded);
            }
        }
    }
    Ok(())
}

/// Plain state without a lock of its own, so that the core can recheck it in the same step as the
/// publication or commit that depends on it.
#[derive(Default)]
pub struct Registry {
    live: BTreeMap<RegistrationId, Live>,
}

struct Live {
    registration: Arc<Registration>,
    granted: BTreeSet<Capability>,
}

impl Registry {
    /// Accepts every command of a plugin, or none. Grants beyond the declaration have no effect.
    ///
    /// Enabling a plugin again after [`disable`](Self::disable) is a new registration.
    pub fn register(
        &mut self,
        origin: Origin,
        plugin: PluginDeclaration,
        grants: &BTreeSet<Capability>,
    ) -> Result<Vec<Arc<Registration>>, RegistrationError> {
        if origin == Origin::External && plugin.id.is_reserved() {
            return Err(RegistrationError::ReservedScope);
        }
        if origin == Origin::External {
            return Err(RegistrationError::ExternalPublisher);
        }
        if plugin.commands.is_empty() {
            return Err(RegistrationError::NoCommands);
        }
        if self.ids_of(&plugin.id).next().is_some() {
            return Err(RegistrationError::DuplicatePlugin);
        }

        let mut names = HashSet::new();
        let mut accepted = Vec::with_capacity(plugin.commands.len());
        for command in plugin.commands {
            if !names.insert(command.name.clone()) {
                return Err(RegistrationError::DuplicateCommand);
            }
            let registration = accept(&plugin.id, command)?;
            if let Some(&denied) = registration.reads.difference(grants).next() {
                return Err(RegistrationError::PermissionDenied(denied));
            }
            accepted.push(Arc::new(registration));
        }

        for registration in &accepted {
            let declared = registration.reads.union(&registration.uses);
            let live = Live {
                granted: declared.filter(|c| grants.contains(c)).copied().collect(),
                registration: Arc::clone(registration),
            };
            self.live.insert(registration.id, live);
        }
        Ok(accepted)
    }

    /// Permanently retires the plugin's registrations and returns them for withdrawal.
    pub fn disable(&mut self, plugin: &PluginId) -> Vec<RegistrationId> {
        let retired: Vec<_> = self.ids_of(plugin).collect();
        for id in &retired {
            self.live.remove(id);
        }
        retired
    }

    /// Withdraws a grant. Retires and returns the registrations that cannot publish without it.
    pub fn revoke(&mut self, plugin: &PluginId, capability: Capability) -> Vec<RegistrationId> {
        let mut retired = Vec::new();
        self.live.retain(|&id, live| {
            if live.registration.command.plugin() != plugin {
                return true;
            }
            live.granted.remove(&capability);
            let keep = !live.registration.reads.contains(&capability);
            if !keep {
                retired.push(id);
            }
            keep
        });
        retired
    }

    pub fn is_live(&self, id: RegistrationId) -> bool {
        self.live.contains_key(&id)
    }

    /// False for a retired registration.
    pub fn is_granted(&self, id: RegistrationId, capability: Capability) -> bool {
        self.live
            .get(&id)
            .is_some_and(|live| live.granted.contains(&capability))
    }

    fn ids_of<'a>(&'a self, plugin: &'a PluginId) -> impl Iterator<Item = RegistrationId> + 'a {
        self.live
            .iter()
            .filter(move |(_, live)| live.registration.command.plugin() == plugin)
            .map(|(&id, _)| id)
    }
}

fn accept(
    plugin: &PluginId,
    command: CommandDeclaration,
) -> Result<Registration, RegistrationError> {
    let mut names = HashSet::new();
    if !command.actions.iter().all(|a| names.insert(&a.name)) {
        return Err(RegistrationError::DuplicateAction);
    }
    let mut uses: BTreeSet<Capability> = command
        .actions
        .iter()
        .map(|action| action.effect.required_capability())
        .collect();
    let mut reads: BTreeSet<Capability> = command
        .actions
        .iter()
        .map(|action| action.effect.read_capability())
        .collect();
    for capability in &command.capabilities {
        let capability: Capability = capability.parse()?;
        if capability.is_read() {
            reads.insert(capability);
        } else {
            uses.insert(capability);
        }
    }
    Ok(Registration {
        id: RegistrationId::fresh(),
        command: CommandId::new(plugin.clone(), &command.name)?,
        reads,
        uses,
        actions: command.actions,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegistrationError {
    ReservedScope,
    ExternalPublisher,
    NoCommands,
    DuplicatePlugin,
    DuplicateCommand,
    DuplicateAction,
    InvalidCommand(IdError),
    UnknownCapability,
    PermissionDenied(Capability),
}

impl From<IdError> for RegistrationError {
    fn from(error: IdError) -> Self {
        Self::InvalidCommand(error)
    }
}

impl From<UnknownCapability> for RegistrationError {
    fn from(_: UnknownCapability) -> Self {
        Self::UnknownCapability
    }
}

impl fmt::Display for RegistrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReservedScope => {
                f.write_str("only built-in plugins may use `@builtin/` and `@core/`")
            }
            Self::ExternalPublisher => {
                f.write_str("only built-in plugins may publish to the catalog")
            }
            Self::NoCommands => f.write_str("the plugin declares no commands"),
            Self::DuplicatePlugin => f.write_str("the plugin is already registered"),
            Self::DuplicateCommand => f.write_str("the plugin declares a command twice"),
            Self::DuplicateAction => f.write_str("a command declares an action twice"),
            Self::InvalidCommand(error) => write!(f, "invalid command name: {error}"),
            Self::UnknownCapability => f.write_str("a command declares an unknown capability"),
            Self::PermissionDenied(capability) => {
                write!(f, "the plugin needs `{capability}` to publish")
            }
        }
    }
}

impl std::error::Error for RegistrationError {}
