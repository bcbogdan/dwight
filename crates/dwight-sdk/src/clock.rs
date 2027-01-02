use std::time::SystemTime;

/// Wall-clock time, for anything that is stored. Deadlines and delays use the async runtime's
/// clock, which tests can pause.
pub trait Clock: Send + Sync {
    fn now(&self) -> SystemTime;
}
