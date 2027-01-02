use std::collections::HashMap;

use dwight_sdk::{
    ActionName,
    apps::InstalledApp,
    row::{Effect, Row, RowAction},
};

use crate::LAUNCH;

/// One row per installation. Only copies that share a name say where they are.
pub fn rows(apps: Vec<InstalledApp>) -> Vec<Row> {
    let launch: ActionName = LAUNCH.parse().expect("the name is valid");
    let mut copies = HashMap::<_, usize>::new();
    for app in &apps {
        *copies.entry(app.name.as_str()).or_default() += 1;
    }
    let shared: Vec<bool> = apps
        .iter()
        .map(|app| copies[app.name.as_str()] > 1)
        .collect();

    apps.into_iter()
        .zip(shared)
        .map(|(app, shared)| Row {
            id: app.target.id.clone(),
            title: app.name,
            subtitle: shared.then_some(app.location),
            keywords: app.keywords,
            actions: vec![RowAction {
                name: launch.clone(),
                effect: Effect::LaunchApp(app.target),
            }],
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use dwight_sdk::testing::demo;

    use super::*;

    #[test]
    fn only_copies_with_the_same_name_show_their_location() {
        let rows = rows(demo::apps());
        assert_eq!(rows, demo::rows());

        let located: Vec<_> = rows
            .iter()
            .filter_map(|row| Some((row.title.as_str(), row.subtitle.as_deref()?)))
            .collect();
        assert_eq!(
            located,
            [
                ("Demo Editor", "/Applications"),
                ("Demo Editor", "~/Applications")
            ]
        );
    }

    #[test]
    fn the_last_copy_loses_its_location() {
        let mut apps = demo::apps();
        apps.pop();
        assert!(rows(apps).iter().all(|row| row.subtitle.is_none()));
    }

    #[test]
    fn every_copy_shows_its_location_but_a_similar_name_does_not() {
        let mut apps = demo::apps();
        apps[0].name = "Demo Editor".into();
        apps[1].name = "demo editor".into();
        let located: Vec<_> = rows(apps)
            .iter()
            .map(|row| row.subtitle.is_some())
            .collect();
        assert_eq!(located, [true, false, false, false, true, true]);
    }

    #[test]
    fn keywords_are_kept() {
        let mut apps = demo::apps();
        apps[0].keywords = vec!["console".into(), "shell".into()];
        assert_eq!(rows(apps)[0].keywords, ["console", "shell"]);
    }
}
