use std::{
    collections::BTreeSet,
    sync::{Arc, Mutex, MutexGuard},
};

use dwight_sdk::{PluginId, capability::Capability, declaration::PluginDeclaration};

use crate::{
    catalog::{Catalog, CatalogView, Publisher, Source},
    registry::{Origin, RegistrationError, RegistrationId, Registry},
    worker::Worker,
};

/// The one owner of registrations and published rows.
pub struct Core {
    shared: Arc<Shared>,
}

pub(crate) struct Shared {
    state: Mutex<State>,
    pub(crate) worker: Box<dyn Worker>,
}

/// Everything that must change or be rechecked together. Hold its lock only for short steps in
/// memory: no I/O, no plugin or adapter call, no waking, and no validating or dropping of row sets.
#[derive(Default)]
pub(crate) struct State {
    registry: Registry,
    pub(crate) catalog: Catalog,
}

impl Shared {
    pub(crate) fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().expect("no step under this lock panics")
    }
}

impl Core {
    pub fn new(worker: impl Worker + 'static) -> Self {
        Self {
            shared: Arc::new(Shared {
                state: Mutex::default(),
                worker: Box::new(worker),
            }),
        }
    }

    /// Registers a plugin and returns one handle for each command that publishes.
    pub fn enable(
        &self,
        origin: Origin,
        plugin: PluginDeclaration,
        grants: &BTreeSet<Capability>,
    ) -> Result<Vec<Publisher>, RegistrationError> {
        let mut state = self.shared.lock();
        let accepted = state.registry.register(origin, plugin, grants)?;
        Ok(accepted
            .into_iter()
            .map(|registration| {
                let source = Source::new(Arc::clone(&registration));
                let publisher = Publisher::new(&self.shared, registration, &source);
                state.catalog.insert(source);
                publisher
            })
            .collect())
    }

    /// Retires a plugin's registrations and withdraws their rows before returning.
    pub fn disable(&self, plugin: &PluginId) {
        self.retire(|registry| registry.disable(plugin));
    }

    /// Withdraws a grant, along with the rows of every source that cannot publish without it.
    pub fn revoke(&self, plugin: &PluginId, capability: Capability) {
        self.retire(|registry| registry.revoke(plugin, capability));
    }

    /// Asks a source to scan again. Does nothing if it is retired.
    pub fn request_refresh(&self, source: RegistrationId) {
        let requests = self.shared.lock().catalog.request_refresh(source);
        if let Some(requests) = requests {
            requests.notify_waiters();
        }
    }

    /// The rows readable now. Later changes do not affect the returned view.
    pub fn catalog(&self) -> CatalogView {
        self.shared.lock().catalog.view()
    }

    fn retire(&self, choose: impl FnOnce(&mut Registry) -> Vec<RegistrationId>) {
        let mut state = self.shared.lock();
        let ids = choose(&mut state.registry);
        let withdrawn: Vec<Source> = ids
            .into_iter()
            .filter_map(|id| state.catalog.remove(id))
            .collect();
        drop(state);
        drop(withdrawn);
    }
}

/// Retires every source. A running job may still hold the shared state for a moment, and publishers
/// must not wait for it or be accepted by it.
impl Drop for Core {
    fn drop(&mut self) {
        let state = std::mem::take(&mut *self.shared.lock());
        drop(state);
    }
}
