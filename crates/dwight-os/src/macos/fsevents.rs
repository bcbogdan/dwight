//! One FSEvents stream.
#![allow(unsafe_code)]

use std::{
    ffi::{CStr, OsStr, c_char, c_void},
    os::unix::ffi::OsStrExt,
    panic::{AssertUnwindSafe, catch_unwind},
    path::Path,
    process,
    ptr::NonNull,
    slice,
};

use dispatch2::{DispatchQueue, DispatchRetained};
use dwight_sdk::apps::AppsEvent;
use objc2_core_foundation::{CFArray, CFString};
use objc2_core_services as cs;

/// Takes a folder and whether the change may be at any depth below it.
type IsRelevant = Box<dyn Fn(&Path, bool) -> bool + Send + Sync>;
type Report = Box<dyn Fn(AppsEvent) + Send + Sync>;

struct Context {
    is_relevant: IsRelevant,
    report: Report,
}

pub struct Stream {
    raw: Raw,
    queue: DispatchRetained<DispatchQueue>,
}

struct Raw {
    stream: cs::FSEventStreamRef,
    started: bool,
    context: *mut Context,
}

// SAFETY: FSEvents streams may be used from any thread, and `Context` is Send and Sync.
unsafe impl Send for Raw {}

/// Seconds. Long enough to merge one file operation's events; the caller debounces the rest.
const LATENCY: f64 = 0.1;

impl Stream {
    /// Every change after this returns is delivered, one call at a time.
    pub fn start(
        paths: impl IntoIterator<Item: AsRef<Path>>,
        is_relevant: impl Fn(&Path, bool) -> bool + Send + Sync + 'static,
        report: impl Fn(AppsEvent) + Send + Sync + 'static,
    ) -> Option<Self> {
        let paths: Vec<_> = paths
            .into_iter()
            .map(|path| path.as_ref().to_str().map(CFString::from_str))
            .collect::<Option<_>>()?;
        let paths = CFArray::from_retained_objects(&paths);
        let context = Box::into_raw(Box::new(Context {
            is_relevant: Box::new(is_relevant),
            report: Box::new(report),
        }));
        let mut info = cs::FSEventStreamContext {
            version: 0,
            info: context.cast(),
            retain: None,
            release: None,
            copyDescription: None,
        };
        let flags = cs::kFSEventStreamCreateFlagNoDefer | cs::kFSEventStreamCreateFlagWatchRoot;
        // SAFETY: `on_events` has the documented signature for these flags, `paths` holds strings,
        // and FSEvents copies `info` before returning.
        let stream = unsafe {
            cs::FSEventStreamCreate(
                None,
                Some(on_events),
                &raw mut info,
                paths.as_opaque(),
                cs::kFSEventStreamEventIdSinceNow,
                LATENCY,
                flags,
            )
        };
        if stream.is_null() {
            // SAFETY: nothing else holds the context, because there is no stream.
            drop(unsafe { Box::from_raw(context) });
            return None;
        }
        let queue = DispatchQueue::new("dwight.app-folders", None);
        // SAFETY: the stream was just created and is valid.
        let started = unsafe {
            cs::FSEventStreamSetDispatchQueue(stream, Some(&queue));
            cs::FSEventStreamStart(stream)
        };
        // Dropping it also cleans up a stream that did not start.
        let stream = Self {
            raw: Raw {
                stream,
                started,
                context,
            },
            queue,
        };
        started.then_some(stream)
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        let Raw {
            stream,
            started,
            context,
        } = self.raw;
        let raw = Raw {
            stream,
            started,
            context,
        };
        // On the serial queue no callback can be running, so the context can be freed. Not waiting
        // for it lets a callback drop its own stream.
        self.queue.exec_async(move || raw.free());
    }
}

impl Raw {
    /// Call on the stream's queue.
    fn free(self) {
        // SAFETY: `Stream::drop` is the only caller, so this runs once. Only a started stream may be
        // stopped, but every scheduled one must be invalidated. No callback is running or can start
        // afterwards, and nothing else uses either pointer.
        unsafe {
            if self.started {
                cs::FSEventStreamStop(self.stream);
            }
            cs::FSEventStreamInvalidate(self.stream);
            cs::FSEventStreamRelease(self.stream);
            drop(Box::from_raw(self.context));
        }
    }
}

unsafe extern "C-unwind" fn on_events(
    _: cs::ConstFSEventStreamRef,
    info: *mut c_void,
    count: usize,
    paths: NonNull<c_void>,
    flags: NonNull<cs::FSEventStreamEventFlags>,
    _: NonNull<cs::FSEventStreamEventId>,
) {
    // SAFETY: `info` is the context, freed only later on this queue. Without the CF types flag,
    // `paths` is an array of `count` C strings, parallel to `flags`. All outlive this call.
    let (context, paths, flags) = unsafe {
        (
            &*info.cast::<Context>(),
            slice::from_raw_parts(paths.as_ptr().cast::<*const c_char>(), count),
            slice::from_raw_parts(flags.as_ptr(), count),
        )
    };
    let events = paths.iter().zip(flags).map(|(path, flags)| {
        // SAFETY: each entry is a valid C string for the duration of the callback.
        let path = unsafe { CStr::from_ptr(*path) };
        (Path::new(OsStr::from_bytes(path.to_bytes())), *flags)
    });
    let handle = || {
        if let Some(event) = summarize(events, &context.is_relevant) {
            (context.report)(event);
        }
    };
    // Unwinding must not cross Apple's frames. The panic message has already been printed.
    if catch_unwind(AssertUnwindSafe(handle)).is_err() {
        process::abort();
    }
}

/// One batch becomes at most one event.
fn summarize<'a>(
    events: impl Iterator<Item = (&'a Path, cs::FSEventStreamEventFlags)>,
    is_relevant: &dyn Fn(&Path, bool) -> bool,
) -> Option<AppsEvent> {
    let lost = cs::kFSEventStreamEventFlagUserDropped
        | cs::kFSEventStreamEventFlagKernelDropped
        | cs::kFSEventStreamEventFlagEventIdsWrapped;
    let mut summary = None;
    for (path, flags) in events {
        if flags & lost != 0 {
            return Some(AppsEvent::Overflow);
        }
        // Alone, this flag means only that events below `path` were merged.
        let merged = flags & cs::kFSEventStreamEventFlagMustScanSubDirs != 0;
        if is_relevant(path, merged) {
            if merged {
                return Some(AppsEvent::Overflow);
            }
            summary = Some(AppsEvent::Changed);
        }
    }
    summary
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        sync::{Arc, Mutex, mpsc},
        thread,
        time::{Duration, Instant},
    };

    use super::*;
    use crate::macos::tests::Scratch;

    #[test]
    fn lost_events_are_reported_unless_they_were_inside_ignored_folders() {
        let relevant = |path: &Path, _| path == Path::new("/a");
        let run = |path: &'static str, flags| {
            summarize([(Path::new(path), flags)].into_iter(), &relevant)
        };
        assert_eq!(run("/a", 0), Some(AppsEvent::Changed));
        assert_eq!(run("/b", 0), None);
        assert_eq!(
            run("/a", cs::kFSEventStreamEventFlagMustScanSubDirs),
            Some(AppsEvent::Overflow)
        );
        assert_eq!(run("/b", cs::kFSEventStreamEventFlagMustScanSubDirs), None);
        for lost in [
            cs::kFSEventStreamEventFlagUserDropped,
            cs::kFSEventStreamEventFlagKernelDropped,
            cs::kFSEventStreamEventFlagEventIdsWrapped,
        ] {
            assert_eq!(
                run("/b", lost | cs::kFSEventStreamEventFlagMustScanSubDirs),
                Some(AppsEvent::Overflow)
            );
        }
    }

    #[test]
    fn a_stream_can_be_dropped_inside_its_own_callback() {
        let folder = Scratch::new("self-drop");
        let slot: Arc<Mutex<Option<Stream>>> = Arc::default();
        let (dropped, wait) = mpsc::channel();
        let alive = Arc::new(());
        let freed = Arc::downgrade(&alive);
        let stream = Stream::start([&folder.0], |_, _| true, {
            let slot = Arc::clone(&slot);
            move |_| {
                let _held_by_the_callback = &alive;
                drop(slot.lock().unwrap().take());
                let _ = dropped.send(());
            }
        });
        *slot.lock().unwrap() = Some(stream.unwrap());
        fs::write(folder.0.join("file"), "").unwrap();
        wait.recv_timeout(Duration::from_secs(10))
            .expect("the callback deadlocked or never ran");
        // The context goes last, after the stream was stopped and released.
        let deadline = Instant::now() + Duration::from_secs(10);
        while freed.strong_count() > 0 {
            assert!(Instant::now() < deadline, "the stream was not freed");
            thread::sleep(Duration::from_millis(10));
        }
    }
}
