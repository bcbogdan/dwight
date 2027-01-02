use std::{future::ready, io};

use dwight_sdk::{
    BoxFuture,
    apps::{AppTarget, AppsError, AppsEvent, InstalledApp, InstalledApps, Subscription},
    launch::{AppLauncher, CheckError, CheckedApp},
};

/// Stands in for the native adapter on systems that have none yet.
pub struct NativeApps(());

impl NativeApps {
    pub fn new() -> io::Result<Self> {
        Ok(Self(()))
    }

    pub fn folders_too_deep(&self) -> usize {
        0
    }
}

impl InstalledApps for NativeApps {
    fn list(&self) -> BoxFuture<Result<Vec<InstalledApp>, AppsError>> {
        Box::pin(ready(Err(AppsError::UnsupportedPlatform)))
    }

    fn watch(
        &self,
        _: Box<dyn Fn(AppsEvent) + Send + Sync>,
    ) -> BoxFuture<Result<Subscription, AppsError>> {
        Box::pin(ready(Err(AppsError::UnsupportedPlatform)))
    }
}

impl AppLauncher for NativeApps {
    fn check(&self, _: AppTarget) -> BoxFuture<Result<Box<dyn CheckedApp>, CheckError>> {
        Box::pin(ready(Err(CheckError::UnsupportedPlatform)))
    }
}

#[cfg(test)]
mod tests {
    use dwight_sdk::apps::InstallVersion;

    use super::*;

    #[tokio::test]
    async fn every_call_reports_an_unsupported_platform() {
        let apps = NativeApps::new().unwrap();
        assert_eq!(apps.list().await, Err(AppsError::UnsupportedPlatform));
        let watch = apps.watch(Box::new(|_| {})).await;
        assert_eq!(watch.err(), Some(AppsError::UnsupportedPlatform));
        let target = AppTarget {
            id: "demo".parse().unwrap(),
            version: InstallVersion::from_digest([0; 32]),
        };
        let check = apps.check(target).await;
        assert_eq!(check.err(), Some(CheckError::UnsupportedPlatform));
    }
}
