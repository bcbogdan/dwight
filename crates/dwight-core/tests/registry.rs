use std::collections::BTreeSet;

use dwight_core::registry::{Origin, RegistrationError, Registry};
use dwight_sdk::{
    IdError, PluginId,
    capability::Capability::{self, AppsLaunch, AppsRead},
    declaration::PluginDeclaration,
    publish::InvalidRows,
    row::{Effect, Row},
    testing::demo,
};

fn all() -> BTreeSet<Capability> {
    BTreeSet::from([AppsRead, AppsLaunch])
}

fn launcher_id() -> PluginId {
    demo::app_launcher().id
}

#[test]
fn app_launcher_registers_one_publisher() {
    let mut registry = Registry::default();
    let accepted = registry
        .register(Origin::Linked, demo::app_launcher(), &all())
        .unwrap();

    let [open] = accepted.as_slice() else {
        panic!("expected one registration, got {accepted:?}");
    };
    assert_eq!(open.command().to_string(), "@builtin/app-launcher:open");
    assert_eq!(open.actions()[0].name.as_str(), "launch");
    assert!(registry.is_live(open.id()));
    assert!(registry.is_granted(open.id(), AppsRead));
    assert!(registry.is_granted(open.id(), AppsLaunch));
    assert_eq!(open.validate(&demo::rows()), Ok(()));
}

#[test]
fn one_bad_command_rejects_the_whole_plugin() {
    type Edit = fn(&mut PluginDeclaration);
    let cases: [(Edit, RegistrationError); 4] = [
        (
            |plugin| plugin.commands[1].name = "open".into(),
            RegistrationError::DuplicateCommand,
        ),
        (
            |plugin| plugin.commands[1].name = "Open Again".into(),
            RegistrationError::InvalidCommand(IdError::Name),
        ),
        (
            |plugin| plugin.commands[1].capabilities.push("os:everything".into()),
            RegistrationError::UnknownCapability,
        ),
        (
            |plugin| {
                let action = plugin.commands[1].actions[0].clone();
                plugin.commands[1].actions.push(action);
            },
            RegistrationError::DuplicateAction,
        ),
    ];
    for (edit, error) in cases {
        let mut registry = Registry::default();
        let mut plugin = demo::app_launcher();
        let mut second = plugin.commands[0].clone();
        second.name = "second".into();
        plugin.commands.push(second);
        let valid = plugin.clone();
        edit(&mut plugin);

        let rejected = registry.register(Origin::Linked, plugin, &all());
        assert_eq!(rejected.err(), Some(error));
        assert!(registry.disable(&launcher_id()).is_empty(), "{error}");
        assert!(registry.register(Origin::Linked, valid, &all()).is_ok());
    }
}

#[test]
fn a_plugin_cannot_register_twice() {
    let mut registry = Registry::default();
    let first = registry
        .register(Origin::Linked, demo::app_launcher(), &all())
        .unwrap();
    let second = registry.register(Origin::Linked, demo::app_launcher(), &all());
    assert_eq!(second.err(), Some(RegistrationError::DuplicatePlugin));
    assert!(registry.is_live(first[0].id()));
}

#[test]
fn external_plugins_cannot_claim_reserved_scopes_or_publish() {
    for (id, error) in [
        ("@builtin/other", RegistrationError::ReservedScope),
        ("@core/other", RegistrationError::ReservedScope),
        ("com.example.apps", RegistrationError::ExternalPublisher),
    ] {
        let mut plugin = demo::app_launcher();
        plugin.id = id.parse().unwrap();
        let result = Registry::default().register(Origin::External, plugin, &all());
        assert_eq!(result.err(), Some(error), "{id}");
    }
}

#[test]
fn enabling_again_gives_a_fresh_handle_and_never_revives_the_old_one() {
    let mut registry = Registry::default();
    let old = registry
        .register(Origin::Linked, demo::app_launcher(), &all())
        .unwrap()[0]
        .id();
    assert_eq!(registry.disable(&launcher_id()), [old]);
    assert!(!registry.is_live(old));
    assert!(registry.disable(&launcher_id()).is_empty());

    let new = registry
        .register(Origin::Linked, demo::app_launcher(), &all())
        .unwrap()[0]
        .id();
    assert_ne!(old, new);
    assert!(registry.is_live(new));
    assert!(!registry.is_live(old));
    assert!(!registry.is_granted(old, AppsRead));
}

#[test]
fn grants_limit_a_registration_without_extending_it() {
    let mut registry = Registry::default();
    let denied = registry.register(
        Origin::Linked,
        demo::app_launcher(),
        &BTreeSet::from([AppsLaunch]),
    );
    assert_eq!(
        denied.err(),
        Some(RegistrationError::PermissionDenied(AppsRead))
    );

    // Publishing launchable apps needs the read grant even if the plugin does not mention it.
    let mut silent = demo::app_launcher();
    silent.commands[0].capabilities.clear();
    let denied = registry.register(Origin::Linked, silent, &BTreeSet::from([AppsLaunch]));
    assert_eq!(
        denied.err(),
        Some(RegistrationError::PermissionDenied(AppsRead))
    );

    let id = registry
        .register(
            Origin::Linked,
            demo::app_launcher(),
            &BTreeSet::from([AppsRead]),
        )
        .unwrap()[0]
        .id();
    assert!(!registry.is_granted(id, AppsLaunch));
    registry.disable(&launcher_id());

    let mut without_actions = demo::app_launcher();
    without_actions.commands[0].actions.clear();
    let id = registry
        .register(Origin::Linked, without_actions, &all())
        .unwrap()[0]
        .id();
    assert!(!registry.is_granted(id, AppsLaunch));
}

#[test]
fn losing_launch_keeps_the_source_and_losing_read_retires_it() {
    let mut registry = Registry::default();
    let mut other = demo::app_launcher();
    other.id = "com.example.apps".parse().unwrap();
    let other = registry.register(Origin::Linked, other, &all()).unwrap()[0].id();
    let mut launcher = demo::app_launcher();
    launcher.commands[0]
        .capabilities
        .push("os:apps:launch".into());
    let id = registry.register(Origin::Linked, launcher, &all()).unwrap()[0].id();

    assert!(registry.revoke(&launcher_id(), AppsLaunch).is_empty());
    assert!(registry.is_live(id));
    assert!(!registry.is_granted(id, AppsLaunch));

    assert_eq!(registry.revoke(&launcher_id(), AppsRead), [id]);
    assert!(!registry.is_live(id));
    assert!(registry.is_granted(other, AppsRead) && registry.is_granted(other, AppsLaunch));
}

#[test]
fn a_plugin_is_disabled_as_a_whole_but_only_readers_need_the_read_grant() {
    let mut plugin = demo::app_launcher();
    let mut inert = plugin.commands[0].clone();
    inert.name = "inert".into();
    inert.capabilities.clear();
    inert.actions.clear();
    plugin.commands.push(inert);

    let mut registry = Registry::default();
    let accepted = registry
        .register(Origin::Linked, plugin.clone(), &all())
        .unwrap();
    let (open, inert) = (accepted[0].id(), accepted[1].id());
    assert_eq!(registry.revoke(&launcher_id(), AppsRead), [open]);
    assert!(registry.is_live(inert));
    registry.disable(&launcher_id());

    let accepted = registry.register(Origin::Linked, plugin, &all()).unwrap();
    assert_eq!(registry.disable(&launcher_id()).len(), 2);
    assert!(accepted.iter().all(|r| !registry.is_live(r.id())));
}

#[test]
fn a_handle_means_nothing_to_another_registry() {
    let mut first = Registry::default();
    let mut second = Registry::default();
    let id = first
        .register(Origin::Linked, demo::app_launcher(), &all())
        .unwrap()[0]
        .id();
    second
        .register(Origin::Linked, demo::app_launcher(), &all())
        .unwrap();
    assert!(!second.is_live(id));
    assert!(!second.is_granted(id, AppsRead));
}

#[test]
fn a_plugin_without_commands_is_rejected() {
    let mut plugin = demo::app_launcher();
    plugin.commands.clear();
    let result = Registry::default().register(Origin::Linked, plugin, &all());
    assert_eq!(result.err(), Some(RegistrationError::NoCommands));
}

#[test]
fn debug_output_omits_declared_text() {
    let mut plugin = demo::app_launcher();
    plugin.commands[0].actions[0].title = "/private/Demo.app".into();
    let accepted = Registry::default()
        .register(Origin::Linked, plugin, &all())
        .unwrap();
    assert!(!format!("{accepted:?}").contains("Demo.app"));
}

#[test]
fn one_bad_row_rejects_the_whole_batch() {
    let mut registry = Registry::default();
    let open = registry
        .register(Origin::Linked, demo::app_launcher(), &all())
        .unwrap()
        .remove(0);

    let mut rows = demo::rows();
    rows.push(rows[0].clone());
    assert_eq!(open.validate(&rows), Err(InvalidRows::DuplicateItem));

    let mut rows = demo::rows();
    rows.last_mut().unwrap().actions[0].name = "reveal".parse().unwrap();
    assert_eq!(open.validate(&rows), Err(InvalidRows::UndeclaredAction));

    let mut rows = demo::rows();
    let repeated = rows[1].actions[0].clone();
    rows[1].actions.push(repeated);
    assert_eq!(open.validate(&rows), Err(InvalidRows::RepeatedAction));

    let mut rows = demo::rows();
    rows[0].actions = rows[1].actions.clone();
    assert_eq!(open.validate(&rows), Err(InvalidRows::MismatchedTarget));
}

#[test]
fn batches_are_limited_in_rows_and_text() {
    let open = Registry::default()
        .register(Origin::Linked, demo::app_launcher(), &all())
        .unwrap()
        .remove(0);
    let row = |number: usize, title: usize| {
        let mut row = demo::rows().remove(0);
        row.id = format!("row-{number:04}").parse().unwrap();
        row.actions.clear();
        row.title = "x".repeat(title);
        row
    };
    let rows = |count: usize, title: usize| (0..count).map(|n| row(n, title)).collect::<Vec<_>>();

    assert_eq!(open.validate(&rows(5_000, 1)), Ok(()));
    assert_eq!(
        open.validate(&rows(5_001, 1)),
        Err(InvalidRows::LimitExceeded)
    );

    assert_eq!(open.validate(&rows(1, 64 * 1024)), Ok(()));
    assert_eq!(
        open.validate(&rows(1, 64 * 1024 + 1)),
        Err(InvalidRows::LimitExceeded)
    );

    // Each ID takes 8 bytes of the 4 MiB. Every other field must count towards it as well.
    let full = rows(128, 4 * 1024 * 1024 / 128 - 8);
    assert_eq!(open.validate(&full), Ok(()));
    let add: [fn(&mut Row); 4] = [
        |row| row.title.push('x'),
        |row| row.subtitle = Some("x".into()),
        |row| row.keywords.push("x".into()),
        |row| row.actions = demo::rows().remove(0).actions,
    ];
    for add in add {
        let mut over = full.clone();
        add(&mut over[127]);
        assert_eq!(open.validate(&over), Err(InvalidRows::LimitExceeded));
    }

    // An action counts its name and its target: here 6 bytes and 8.
    let mut exact = full;
    let mut action = demo::rows().remove(0).actions.remove(0);
    let Effect::LaunchApp(target) = &mut action.effect;
    target.id = exact[127].id.clone();
    exact[127].actions.push(action);
    let title = exact[127].title.len();
    exact[127].title.truncate(title - 14);
    assert_eq!(open.validate(&exact), Ok(()));
    exact[127].title.push('x');
    assert_eq!(open.validate(&exact), Err(InvalidRows::LimitExceeded));
}
