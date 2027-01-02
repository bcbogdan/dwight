//! The few AppKit calls that launching needs.
#![allow(unsafe_code)]

use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

use block2::RcBlock;
use dispatch2::DispatchQueue;
use objc2::rc::autoreleasepool;
use objc2_app_kit::{NSRunningApplication, NSWorkspace, NSWorkspaceOpenConfiguration};
use objc2_foundation::{NSError, NSString, NSURL};

use super::launch::{OnReply, Reply, Workspace};

pub struct AppKit;

impl Workspace for AppKit {
    fn running(&self, bundle_id: &str) -> Vec<Option<PathBuf>> {
        // `NSRunningApplication` is documented as thread safe.
        autoreleasepool(|_| {
            let id = NSString::from_str(bundle_id);
            NSRunningApplication::runningApplicationsWithBundleIdentifier(&id)
                .iter()
                .map(|app| bundle_path(&app))
                .collect()
        })
    }

    fn on_main_thread(&self, job: Box<dyn FnOnce() + Send>) {
        DispatchQueue::main().exec_async(job);
    }

    fn prepare(&self, app: &Path, on_reply: OnReply) -> Option<Box<dyn FnOnce()>> {
        let url = NSURL::from_directory_path(app)?;
        let configuration = NSWorkspaceOpenConfiguration::configuration();
        // Apple: "Set this to NO if you are […] letting them choose a particular installation."
        // Otherwise a running copy with the same bundle ID would come forward instead.
        configuration.setAllowsRunningApplicationSubstitution(false);
        // Called at most once, on a concurrent queue. If AppKit drops it uncalled, `on_reply` is
        // dropped with it, which the receiver notices.
        let on_reply = Mutex::new(Some(on_reply));
        let handler = RcBlock::new(move |app: *mut NSRunningApplication, error: *mut NSError| {
            let Some(on_reply) = on_reply.lock().unwrap().take() else {
                return;
            };
            // SAFETY: AppKit passes null or an object that lives until the handler returns.
            let (app, error) = unsafe { (app.as_ref(), error.as_ref()) };
            on_reply(match (app, error) {
                (_, Some(_)) => Reply::Refused,
                (Some(app), None) => Reply::Opened(bundle_path(app)),
                (None, None) => Reply::Opened(None),
            });
        });
        let workspace = NSWorkspace::sharedWorkspace();
        Some(Box::new(move || {
            workspace.openApplicationAtURL_configuration_completionHandler(
                &url,
                &configuration,
                Some(&handler),
            );
        }))
    }
}

fn bundle_path(app: &NSRunningApplication) -> Option<PathBuf> {
    app.bundleURL()?.to_file_path()
}
