//! Watches, scans and publishes. The rules are in `docs/plugin-app-launcher.md#scan-timing`.

use std::{sync::Arc, time::Duration};

use dwight_sdk::{
    apps::{AppsError, InstalledApps, Subscription},
    publish::{PublishCatalog, PublishError, ScanToken, SourceChanges, SourceRequest},
};
use tokio::{
    sync::Notify,
    time::{Instant, sleep_until, timeout},
};

use crate::rows::rows;

const QUIET: Duration = Duration::from_millis(300);
const MAX_WAIT: Duration = Duration::from_secs(2);
const FIRST_RETRY: Duration = Duration::from_secs(1);
const MAX_RETRY: Duration = Duration::from_secs(60);
const DEADLINE: Duration = Duration::from_secs(30);

/// Publishes the installed apps until the source is retired.
///
/// Needs a Tokio runtime with time enabled. Dropping the future also stops the watch.
pub async fn run(apps: Arc<dyn InstalledApps>, catalog: impl PublishCatalog) {
    let events = Events::default();
    let mut scanner = Scanner {
        apps: &*apps,
        catalog: &catalog,
        events: &events,
        subscription: None,
        failures: 0,
    };
    let mut state = State::Scanning;
    let mut seen = events.changes.begin_scan();
    loop {
        // Otherwise kept from the last scan, so that no event between two states is missed.
        if matches!(state, State::Scanning) {
            seen = events.changes.begin_scan();
        }
        // Until the watch succeeds nothing has been listed, so an event changes nothing. Letting one
        // interrupt could keep the watch from ever being set up.
        let watching = scanner.subscription.is_some();
        // Each branch drops the work in progress, which cancels an obsolete scan.
        state = tokio::select! {
            biased;
            request = catalog.next_request() => match request {
                SourceRequest::Stop => State::Stopped,
                SourceRequest::Refresh => State::Scanning,
            },
            () = events.newer_than(&seen), if watching => {
                seen = events.changes.begin_scan();
                state.after_event(Instant::now())
            }
            next = scanner.advance(state) => next,
        };
        if matches!(state, State::Stopped) {
            return;
        }
    }
}

#[derive(Clone, Copy)]
enum State {
    Scanning,
    /// Waiting for a burst of events to end, but not beyond `latest`.
    Settling {
        quiet: Instant,
        latest: Instant,
    },
    Retrying {
        at: Instant,
    },
    /// Nothing to do until an event or a request.
    Idle,
    Stopped,
}

impl State {
    fn settling(now: Instant) -> Self {
        Self::Settling {
            quiet: now + QUIET,
            latest: now + MAX_WAIT,
        }
    }

    fn after_event(self, now: Instant) -> Self {
        match self {
            Self::Settling { latest, .. } if now >= latest => Self::Scanning,
            Self::Settling { latest, .. } => Self::Settling {
                quiet: now + QUIET,
                latest,
            },
            _ => Self::settling(now),
        }
    }
}

/// What the watcher's callback shares with the task. Any number of events wake it once.
#[derive(Clone, Default)]
struct Events {
    changes: SourceChanges,
    arrived: Arc<Notify>,
}

impl Events {
    /// Marks scans dirty before waking, so that none can be published in between.
    fn record(&self) {
        self.changes.record();
        self.arrived.notify_one();
    }

    async fn newer_than(&self, seen: &ScanToken) {
        while seen.is_clean() {
            self.arrived.notified().await;
        }
    }
}

struct Scanner<'a> {
    apps: &'a dyn InstalledApps,
    catalog: &'a dyn PublishCatalog,
    events: &'a Events,
    subscription: Option<Subscription>,
    /// In a row.
    failures: u32,
}

impl Scanner<'_> {
    /// Finishes what `state` is waiting for. May be dropped at any point.
    async fn advance(&mut self, state: State) -> State {
        match state {
            State::Scanning => self.scan().await,
            State::Settling { quiet, latest } => {
                sleep_until(quiet.min(latest)).await;
                State::Scanning
            }
            State::Retrying { at } => {
                sleep_until(at).await;
                State::Scanning
            }
            State::Idle | State::Stopped => std::future::pending().await,
        }
    }

    async fn scan(&mut self) -> State {
        if self.subscription.is_none() {
            let events = self.events.clone();
            let watch = self.apps.watch(Box::new(move |_| events.record()));
            return match in_time(watch).await {
                Ok(subscription) => {
                    self.subscription = Some(subscription);
                    State::Scanning
                }
                Err(error) => self.failed(error),
            };
        }
        let scan = self.events.changes.begin_scan();
        let apps = match in_time(self.apps.list()).await {
            Ok(apps) => apps,
            // Probably caused by the change, such as a bundle that moved while it was read.
            Err(_) if !scan.is_clean() => return State::settling(Instant::now()),
            Err(error) => return self.failed(error),
        };
        self.failures = 0;
        match self.catalog.publish(rows(apps), scan).await {
            Ok(()) => State::Idle,
            Err(PublishError::Dirty) => State::settling(Instant::now()),
            Err(PublishError::Retired) => State::Stopped,
            // The same apps would be refused again.
            Err(PublishError::Invalid(_)) => State::Idle,
            Err(PublishError::Superseded) => State::Idle,
        }
    }

    fn failed(&mut self, error: AppsError) -> State {
        self.catalog.fail(error);
        if error == AppsError::UnsupportedPlatform {
            return State::Idle;
        }
        let delay = FIRST_RETRY * (1 << self.failures.min(6));
        self.failures = self.failures.saturating_add(1);
        State::Retrying {
            at: Instant::now() + delay.min(MAX_RETRY),
        }
    }
}

async fn in_time<T>(reply: impl Future<Output = Result<T, AppsError>>) -> Result<T, AppsError> {
    timeout(DEADLINE, reply)
        .await
        .unwrap_or(Err(AppsError::Failed))
}
