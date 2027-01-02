//! A small invented app collection with fixed IDs, versions and time.

use std::time::{Duration, SystemTime};

use super::clock::ManualClock;
use crate::{
    apps::{AppTarget, InstallVersion, InstalledApp},
    capability::Capability,
    declaration::{ActionDeclaration, CommandDeclaration, PluginDeclaration},
    row::{Effect, EffectKind, Row, RowAction},
};

/// Includes two copies of Demo Editor in different folders.
pub fn apps() -> Vec<InstalledApp> {
    [
        ("demo-terminal", "Terminal", "/Applications"),
        ("demo-textedit", "TextEdit", "/Applications"),
        ("demo-system-settings", "System Settings", "/Applications"),
        ("demo-cafe-notes", "Café Notes", "~/Applications"),
        ("demo-editor-shared", "Demo Editor", "/Applications"),
        ("demo-editor-home", "Demo Editor", "~/Applications"),
    ]
    .into_iter()
    .zip(1..)
    .map(|((id, name, location), number)| InstalledApp {
        target: AppTarget {
            id: id.parse().expect("demo IDs are valid"),
            version: version(number),
        },
        name: name.into(),
        keywords: Vec::new(),
        location: location.into(),
    })
    .collect()
}

/// [`apps`] uses 1 to 6, one for each app. Any other number stands for a replaced bundle.
pub fn version(number: u8) -> InstallVersion {
    InstallVersion::from_digest([number; 32])
}

/// App Launcher's declaration with its one action, Open.
pub fn app_launcher() -> PluginDeclaration {
    PluginDeclaration {
        id: "@builtin/app-launcher".parse().expect("the ID is valid"),
        commands: vec![CommandDeclaration {
            name: "open".into(),
            capabilities: vec![Capability::AppsRead.to_string()],
            actions: vec![ActionDeclaration {
                name: "launch".parse().expect("the name is valid"),
                title: "Open".into(),
                effect: EffectKind::LaunchApp,
            }],
        }],
    }
}

/// The rows [`app_launcher`] would publish for [`apps`].
pub fn rows() -> Vec<Row> {
    apps()
        .into_iter()
        .map(|app| Row {
            id: app.target.id.clone(),
            subtitle: (app.name == "Demo Editor").then_some(app.location),
            title: app.name,
            keywords: app.keywords,
            actions: vec![open(app.target)],
        })
        .collect()
}

/// [`app_launcher`]'s action for one app.
pub(super) fn open(target: AppTarget) -> RowAction {
    RowAction {
        name: "launch".parse().expect("the name is valid"),
        effect: Effect::LaunchApp(target),
    }
}

/// Starts at 2026-01-01 00:00 UTC.
pub fn clock() -> ManualClock {
    ManualClock::new(SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_225_600))
}
