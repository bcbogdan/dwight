//! Canonical IDs, as specified in `docs/cli.md#command-and-action-ids`.
//!
//! Grants and ranking history store these strings. Accepting more later is safe; rejecting an ID
//! that was once accepted orphans stored data.

use std::{fmt, str::FromStr, sync::Arc};

const MAX_PLUGIN_ID_LEN: usize = 128;
const MAX_NAME_LEN: usize = 64;
const MAX_ITEM_ID_LEN: usize = 128;

/// The stable owner of commands, such as `@builtin/app-launcher` or `com.example.git-branches`.
///
/// A valid ID proves nothing about its source. Whoever registers a plugin must check that it may
/// use the reserved `@builtin/` and `@core/` scopes.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PluginId(Arc<str>);

impl PluginId {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether the ID is in a scope that only Dwight's own plugins may use.
    pub fn is_reserved(&self) -> bool {
        self.0.starts_with('@')
    }
}

impl FromStr for PluginId {
    type Err = IdError;

    fn from_str(id: &str) -> Result<Self, IdError> {
        check_len(id, MAX_PLUGIN_ID_LEN)?;
        if let Some(scoped) = id.strip_prefix('@') {
            let (scope, name) = scoped.split_once('/').ok_or(IdError::PluginForm)?;
            if !matches!(scope, "builtin" | "core") {
                return Err(IdError::PluginForm);
            }
            check_name(name)?;
        } else {
            // A bare name would be ambiguous with the CLI shorthand for built-ins.
            if !id.contains('.') {
                return Err(IdError::PluginForm);
            }
            id.split('.').try_for_each(check_name)?;
        }
        Ok(Self(id.into()))
    }
}

impl fmt::Display for PluginId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A command and its owner, such as `@builtin/app-launcher:open`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CommandId {
    plugin: PluginId,
    name: Arc<str>,
}

impl CommandId {
    pub fn new(plugin: PluginId, name: &str) -> Result<Self, IdError> {
        check_name(name)?;
        Ok(Self {
            plugin,
            name: name.into(),
        })
    }

    pub fn plugin(&self) -> &PluginId {
        &self.plugin
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

impl FromStr for CommandId {
    type Err = IdError;

    fn from_str(id: &str) -> Result<Self, IdError> {
        let (plugin, name) = id.split_once(':').ok_or(IdError::MissingPart)?;
        Self::new(plugin.parse()?, name)
    }
}

impl fmt::Display for CommandId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.plugin, self.name)
    }
}

/// An action's name within its command, such as `launch`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ActionName(Arc<str>);

impl ActionName {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for ActionName {
    type Err = IdError;

    fn from_str(name: &str) -> Result<Self, IdError> {
        check_name(name)?;
        Ok(Self(name.into()))
    }
}

impl fmt::Display for ActionName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Why a string is not a canonical ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdError {
    PluginForm,
    MissingPart,
    Name,
    Item,
    TooLong { max: usize },
}

impl fmt::Display for IdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PluginForm => f.write_str(
                "a plugin ID must look like `@builtin/name`, `@core/name` or `com.example.name`",
            ),
            Self::MissingPart => f.write_str("the ID is missing a part separated by `:`"),
            Self::Name => f.write_str(
                "each name must start with a lowercase ASCII letter and contain only lowercase \
                 ASCII letters, digits and single hyphens between them",
            ),
            Self::Item => {
                f.write_str("an item ID must be one or more ASCII letters, digits, `.`, `_` or `-`")
            }
            Self::TooLong { max } => write!(f, "must be at most {max} bytes"),
        }
    }
}

impl std::error::Error for IdError {}

fn check_len(text: &str, max: usize) -> Result<(), IdError> {
    if text.len() > max {
        return Err(IdError::TooLong { max });
    }
    Ok(())
}

fn check_name(name: &str) -> Result<(), IdError> {
    check_len(name, MAX_NAME_LEN)?;
    let words_are_valid = name.split('-').all(|word| {
        !word.is_empty()
            && word
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    });
    if words_are_valid && name.starts_with(|c: char| c.is_ascii_lowercase()) {
        Ok(())
    } else {
        Err(IdError::Name)
    }
}

pub(crate) fn check_opaque_id(id: &str) -> Result<(), IdError> {
    check_len(id, MAX_ITEM_ID_LEN)?;
    let allowed = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-');
    if !id.is_empty() && id.bytes().all(allowed) {
        Ok(())
    } else {
        Err(IdError::Item)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::row::ItemId;

    #[test]
    fn plugin_ids_round_trip() {
        for id in [
            "@builtin/app-launcher",
            "@core/root-search",
            "com.user.git-branches",
            "example.hello",
            "org.example2.a-1",
        ] {
            let parsed: PluginId = id.parse().unwrap();
            assert_eq!(parsed.as_str(), id);
            assert_eq!(parsed.to_string(), id);
        }
    }

    #[test]
    fn plugin_ids_need_a_known_scope_or_a_dotted_name() {
        for id in [
            "",
            "app-launcher",
            "builtin/app-launcher",
            "@builtin",
            "@",
            "@/app-launcher",
            "@Builtin/app-launcher",
            "@acme/app-launcher",
        ] {
            assert_eq!(id.parse::<PluginId>(), Err(IdError::PluginForm), "{id:?}");
        }
    }

    #[test]
    fn plugin_ids_reject_invalid_names() {
        for id in [
            "@builtin/",
            "@builtin/app/launcher",
            "@builtin/app.launcher",
            "@builtin/..",
            "@builtin/app-launcher:open",
            ".",
            "..",
            ".com.example",
            "com.example.",
            "com..example",
            "com.Example.hello",
            "com.example/hello",
        ] {
            assert_eq!(id.parse::<PluginId>(), Err(IdError::Name), "{id:?}");
        }
    }

    #[test]
    fn names_are_lowercase_ascii_words_joined_by_hyphens() {
        for name in ["a", "launch", "search-file-contents", "a1", "mp3-2-wav"] {
            assert_eq!(name.parse::<ActionName>().unwrap().as_str(), name);
        }
        for name in [
            "", "Launch", "launcH", "1st", "-launch", "launch-", "re--open", "re_open", "re open",
            " launch", "launch\n", "launch\0", "re.open", "re/open", "re:open", "café", "ｌaunch",
            "аction",
        ] {
            assert_eq!(name.parse::<ActionName>(), Err(IdError::Name), "{name:?}");
        }
    }

    #[test]
    fn command_ids_expose_their_parts() {
        let id: CommandId = "@builtin/app-launcher:open".parse().unwrap();
        assert_eq!(id.plugin().as_str(), "@builtin/app-launcher");
        assert_eq!(id.name(), "open");
        assert_eq!(id.to_string(), "@builtin/app-launcher:open");
        assert_eq!(CommandId::new(id.plugin().clone(), "open"), Ok(id));
    }

    #[test]
    fn command_ids_reject_missing_empty_and_extra_parts() {
        for (id, error) in [
            ("@builtin/app-launcher", IdError::MissingPart),
            ("app-launcher:open", IdError::PluginForm),
            (":open", IdError::PluginForm),
            ("@builtin/app-launcher:", IdError::Name),
            ("@builtin/app-launcher::open", IdError::Name),
            ("@builtin/app-launcher:open:", IdError::Name),
            ("@builtin/app-launcher:open:launch", IdError::Name),
            ("example.hello: greet", IdError::Name),
            ("example.hello:greet ", IdError::Name),
            ("example.hello :greet", IdError::Name),
            (" example.hello:greet", IdError::Name),
        ] {
            assert_eq!(id.parse::<CommandId>(), Err(error), "{id:?}");
        }
    }

    #[test]
    fn item_ids_are_opaque_but_never_paths() {
        for id in ["mac-7f3a", "org.gnome.Terminal", "A_1", &"x".repeat(128)] {
            assert_eq!(id.parse::<ItemId>().unwrap().as_str(), id);
        }
        for id in [
            "",
            "/Applications/Demo.app",
            "a/b",
            "a\\b",
            "a b",
            "a:b",
            "~",
            "é",
        ] {
            assert_eq!(id.parse::<ItemId>(), Err(IdError::Item), "{id:?}");
        }
        assert_eq!(
            "x".repeat(129).parse::<ItemId>(),
            Err(IdError::TooLong { max: 128 })
        );
    }

    #[test]
    fn lengths_are_bounded() {
        let longest = "a".repeat(64);
        assert!(longest.parse::<ActionName>().is_ok());
        assert_eq!(
            format!("{longest}a").parse::<ActionName>(),
            Err(IdError::TooLong { max: 64 })
        );

        let prefix = format!("{longest}.");
        let plugin = format!("{prefix}{}", "b".repeat(63));
        assert!(plugin.parse::<PluginId>().is_ok());
        assert_eq!(
            format!("{plugin}b").parse::<PluginId>(),
            Err(IdError::TooLong { max: 128 })
        );
        assert!(format!("{plugin}:{longest}").parse::<CommandId>().is_ok());
    }
}
