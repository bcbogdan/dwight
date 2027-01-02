use std::{fmt, str::FromStr};

/// A kind of access an operation needs. Declaring one grants nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Capability {
    AppsRead,
    AppsLaunch,
}

impl Capability {
    /// Whether this only reads, and so can be what a publisher depends on.
    pub fn is_read(self) -> bool {
        match self {
            Self::AppsRead => true,
            Self::AppsLaunch => false,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::AppsRead => "os:apps:read",
            Self::AppsLaunch => "os:apps:launch",
        }
    }
}

impl fmt::Display for Capability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnknownCapability;

impl fmt::Display for UnknownCapability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unknown capability")
    }
}

impl std::error::Error for UnknownCapability {}

impl FromStr for Capability {
    type Err = UnknownCapability;

    fn from_str(text: &str) -> Result<Self, UnknownCapability> {
        [Self::AppsRead, Self::AppsLaunch]
            .into_iter()
            .find(|capability| capability.as_str() == text)
            .ok_or(UnknownCapability)
    }
}
