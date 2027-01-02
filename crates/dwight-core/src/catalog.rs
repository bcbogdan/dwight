//! Published rows, replaced one whole source at a time.
//!
//! [`Publisher::publish`] leaves a batch with its source. The worker validates it and prepares a
//! snapshot without the core's lock. A second, short job takes the lock, checks that the batch may
//! still be shown and swaps one pointer.

use std::{
    collections::BTreeMap,
    sync::{Arc, Weak},
};

use dwight_sdk::{
    BoxFuture,
    apps::AppsError,
    publish::{InvalidRows, PublishCatalog, PublishError, ScanToken, SourceRequest},
    row::Row,
};
use tokio::sync::{Notify, oneshot};

use crate::{
    core::Shared,
    match_text::RowText,
    registry::{Registration, RegistrationId},
};

/// What every live source offered at one moment.
#[derive(Clone)]
pub struct CatalogView {
    /// Rises whenever any source's rows change. For diagnostics; it grants nothing.
    pub generation: u64,
    pub sources: Vec<SourceView>,
}

#[derive(Clone)]
pub struct SourceView {
    pub registration: Arc<Registration>,
    pub state: SourceState,
}

#[derive(Clone)]
pub enum SourceState {
    /// Nothing has been published yet and nothing has failed.
    Indexing,
    /// The last accepted rows, perhaps none. Stays through later failures.
    Ready(Arc<SourceSnapshot>),
    /// The first load failed.
    Failed(LoadError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadError {
    Scan(AppsError),
    Invalid(InvalidRows),
}

/// One accepted batch. Readers share it, and the last one to let go frees it.
pub struct SourceSnapshot {
    rows: Vec<Row>,
    /// One for each row, in the same order.
    match_text: Vec<RowText>,
}

impl SourceSnapshot {
    /// Encodes every row for matching, so call it without the core's lock.
    fn new(rows: Vec<Row>) -> Self {
        let match_text = rows.iter().map(RowText::new).collect();
        Self { rows, match_text }
    }

    pub(crate) fn match_text(&self) -> &[RowText] {
        &self.match_text
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }
}

#[derive(Default)]
pub(crate) struct Catalog {
    generation: u64,
    sources: BTreeMap<RegistrationId, Source>,
}

impl Catalog {
    pub(crate) fn insert(&mut self, source: Source) {
        self.sources.insert(source.registration.id(), source);
    }

    /// The caller drops the source after releasing the lock.
    pub(crate) fn remove(&mut self, id: RegistrationId) -> Option<Source> {
        let source = self.sources.remove(&id)?;
        if source.published.is_some() {
            self.generation += 1;
        }
        Some(source)
    }

    /// The caller notifies after releasing the lock, because waking can run the publisher's code.
    pub(crate) fn request_refresh(&mut self, id: RegistrationId) -> Option<Arc<Notify>> {
        let source = self.sources.get_mut(&id)?;
        source.failure = None;
        source.reports += 1;
        source.refresh = true;
        Some(Arc::clone(&source.requests))
    }

    pub(crate) fn view(&self) -> CatalogView {
        CatalogView {
            generation: self.generation,
            sources: self.sources.values().map(Source::view).collect(),
        }
    }
}

pub(crate) struct Source {
    registration: Arc<Registration>,
    published: Option<Arc<SourceSnapshot>>,
    failure: Option<LoadError>,
    /// Counts submissions. Only the batch that carries the current number may be shown.
    latest: u64,
    /// Counts failure reports and refresh requests, so that an older batch cannot overwrite them.
    reports: u64,
    /// From the first submission until nothing is pending.
    building: bool,
    pending: Option<Batch>,
    refresh: bool,
    requests: Arc<Notify>,
}

impl Source {
    pub(crate) fn new(registration: Arc<Registration>) -> Self {
        Self {
            registration,
            published: None,
            failure: None,
            latest: 0,
            reports: 0,
            building: false,
            pending: None,
            refresh: false,
            requests: Arc::default(),
        }
    }

    fn view(&self) -> SourceView {
        let state = match (&self.published, self.failure) {
            (Some(snapshot), _) => SourceState::Ready(Arc::clone(snapshot)),
            (None, Some(error)) if !self.building => SourceState::Failed(error),
            (None, _) => SourceState::Indexing,
        };
        SourceView {
            registration: Arc::clone(&self.registration),
            state,
        }
    }
}

/// Wakes the publisher, which finds the source gone.
impl Drop for Source {
    fn drop(&mut self) {
        self.requests.notify_waiters();
    }
}

struct Batch {
    ticket: Ticket,
    rows: Vec<Row>,
}

/// What decides whether a batch may still be shown, and who to tell.
struct Ticket {
    number: u64,
    reports: u64,
    scan: ScanToken,
    /// Dropping it reports `Retired`. Sending fails if the publisher stopped listening, which
    /// changes nothing about the batch.
    reply: oneshot::Sender<Result<(), PublishError>>,
}

/// A batch after validation, ready for the swap.
struct Prepared {
    ticket: Ticket,
    /// `None` if the rows equal those already published.
    snapshot: Result<Option<Arc<SourceSnapshot>>, InvalidRows>,
}

/// A linked command's handle to its own source. Refused for good once the source is retired.
pub struct Publisher {
    shared: Weak<Shared>,
    registration: Arc<Registration>,
    requests: Arc<Notify>,
}

impl Publisher {
    pub(crate) fn new(
        shared: &Arc<Shared>,
        registration: Arc<Registration>,
        source: &Source,
    ) -> Self {
        Self {
            shared: Arc::downgrade(shared),
            registration,
            requests: Arc::clone(&source.requests),
        }
    }

    pub fn registration(&self) -> &Registration {
        &self.registration
    }

    fn submit(&self, rows: Vec<Row>, scan: ScanToken) -> Option<Submission> {
        let shared = self.shared.upgrade()?;
        let (reply, result) = oneshot::channel();
        let mut state = shared.lock();
        let source = state.catalog.sources.get_mut(&self.registration.id())?;
        source.latest += 1;
        let ticket = Ticket {
            number: source.latest,
            reports: source.reports,
            scan,
            reply,
        };
        let replaced = source.pending.replace(Batch { ticket, rows });
        let idle = !std::mem::replace(&mut source.building, true);
        drop(state);

        if idle {
            build_later(&shared, self.registration.id());
        }
        if let Some(replaced) = replaced {
            let _ = replaced.ticket.reply.send(Err(PublishError::Superseded));
        }
        Some(result)
    }
}

type Submission = oneshot::Receiver<Result<(), PublishError>>;

impl PublishCatalog for Publisher {
    fn publish(&self, rows: Vec<Row>, scan: ScanToken) -> BoxFuture<Result<(), PublishError>> {
        let submission = self.submit(rows, scan);
        Box::pin(async move {
            match submission {
                Some(result) => result.await.unwrap_or(Err(PublishError::Retired)),
                None => Err(PublishError::Retired),
            }
        })
    }

    fn fail(&self, error: AppsError) {
        let Some(shared) = self.shared.upgrade() else {
            return;
        };
        let mut state = shared.lock();
        if let Some(source) = state.catalog.sources.get_mut(&self.registration.id()) {
            source.failure = Some(LoadError::Scan(error));
            source.reports += 1;
        }
    }

    fn next_request(&self) -> BoxFuture<SourceRequest> {
        let shared = Weak::clone(&self.shared);
        let id = self.registration.id();
        let requests = Arc::clone(&self.requests);
        Box::pin(async move {
            loop {
                // Created before looking, so that a request made in between still wakes it.
                let request = requests.notified();
                let Some(shared) = shared.upgrade() else {
                    return SourceRequest::Stop;
                };
                match shared.lock().catalog.sources.get_mut(&id) {
                    None => return SourceRequest::Stop,
                    Some(source) => {
                        if std::mem::take(&mut source.refresh) {
                            return SourceRequest::Refresh;
                        }
                    }
                }
                drop(shared);
                request.await;
            }
        })
    }
}

/// Queues the source's next build. The batch stays in the source until the job starts, so retiring
/// the source frees it at once, and the job does not keep a dropped core alive.
fn build_later(shared: &Arc<Shared>, id: RegistrationId) {
    let core = Arc::downgrade(shared);
    shared.worker.run(Box::new(move || {
        let Some(shared) = core.upgrade() else { return };
        let Some(prepared) = prepare(&shared, id) else {
            return;
        };
        // A job of its own, so that tests can act between preparing a batch and showing it.
        shared.worker.run(Box::new(move || {
            if let Some(shared) = core.upgrade() {
                finish(&shared, id, prepared);
            }
        }));
    }));
}

/// Returns nothing if the source was retired.
fn prepare(shared: &Shared, id: RegistrationId) -> Option<Prepared> {
    let (registration, published, batch) = {
        let mut state = shared.lock();
        let source = state.catalog.sources.get_mut(&id)?;
        let batch = source.pending.take()?;
        // Cannot change before this batch finishes, because a source has one build at a time.
        let published = source.published.clone();
        (Arc::clone(&source.registration), published, batch)
    };
    let rows = batch.rows;
    let snapshot = registration.validate(&rows).map(|()| {
        let unchanged = published.is_some_and(|published| published.rows == rows);
        (!unchanged).then(|| Arc::new(SourceSnapshot::new(rows)))
    });
    Some(Prepared {
        ticket: batch.ticket,
        snapshot,
    })
}

/// Shows a prepared batch if it may still be shown, then starts on the one waiting behind it.
fn finish(shared: &Arc<Shared>, id: RegistrationId, prepared: Prepared) {
    let Prepared { ticket, snapshot } = prepared;
    let mut state = shared.lock();
    let catalog = &mut state.catalog;
    // Losing the read grant retires the source in the same step, so this covers both. Dropping the
    // ticket tells the publisher.
    let Some(source) = catalog.sources.get_mut(&id) else {
        return;
    };
    let mut replaced = None;
    let result = if ticket.number != source.latest {
        Err(PublishError::Superseded)
    } else if !ticket.scan.is_clean() {
        Err(PublishError::Dirty)
    } else {
        match &snapshot {
            Err(error) => {
                if ticket.reports == source.reports {
                    source.failure = Some(LoadError::Invalid(*error));
                }
                Err(PublishError::Invalid(*error))
            }
            Ok(changed) => {
                source.failure = None;
                if let Some(snapshot) = changed {
                    replaced = source.published.replace(Arc::clone(snapshot));
                    catalog.generation += 1;
                }
                Ok(())
            }
        }
    };
    source.building = source.pending.is_some();
    let more = source.building;
    drop(state);

    drop(replaced);
    if more {
        build_later(shared, id);
    }
    let _ = ticket.reply.send(result);
}
