use std::{fmt, str::FromStr};

use dwight_sdk::{ActionName, CommandId, IdError};

/// The canonical ID that grants, policy and logs use for an action, such as
/// `@builtin/app-launcher:open:launch`. Plugins declare only the local [`ActionName`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ActionId {
    pub command: CommandId,
    pub name: ActionName,
}

impl FromStr for ActionId {
    type Err = IdError;

    fn from_str(id: &str) -> Result<Self, IdError> {
        let (command, name) = id.rsplit_once(':').ok_or(IdError::MissingPart)?;
        Ok(Self {
            command: command.parse()?,
            name: name.parse()?,
        })
    }
}

impl fmt::Display for ActionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.command, self.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_exposes_its_parts() {
        for (id, command, name) in [
            (
                "@builtin/app-launcher:open:launch",
                "@builtin/app-launcher:open",
                "launch",
            ),
            (
                "example.hello:greet:choose",
                "example.hello:greet",
                "choose",
            ),
        ] {
            let parsed: ActionId = id.parse().unwrap();
            assert_eq!(parsed.to_string(), id);
            assert_eq!(parsed.command.to_string(), command);
            assert_eq!(parsed.name.as_str(), name);
        }
    }

    #[test]
    fn rejects_missing_empty_and_extra_parts() {
        for (id, error) in [
            ("", IdError::MissingPart),
            ("launch", IdError::MissingPart),
            ("@builtin/app-launcher:open", IdError::MissingPart),
            ("::", IdError::PluginForm),
            (":open:launch", IdError::PluginForm),
            ("app-launcher:open:launch", IdError::PluginForm),
            ("@builtin/app-launcher::launch", IdError::Name),
            ("@builtin/app-launcher:open:", IdError::Name),
            (":@builtin/app-launcher:open:launch", IdError::PluginForm),
            ("@builtin/app-launcher:open:launch:", IdError::Name),
            ("@builtin/app-launcher:open:launch:now", IdError::Name),
            (" example.hello:greet:choose", IdError::Name),
            ("example.hello:greet :choose", IdError::Name),
            ("example.hello:greet: choose", IdError::Name),
            ("example.hello:greet:choose ", IdError::Name),
        ] {
            assert_eq!(id.parse::<ActionId>(), Err(error), "{id:?}");
        }
    }
}
