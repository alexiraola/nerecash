use std::fmt;
use std::str::FromStr;

use uuid::Uuid;

/// Error returned when a [`SplitId`] cannot be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SplitIdError {
    /// The id is not a valid UUID.
    InvalidFormat,
}

impl fmt::Display for SplitIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormat => write!(f, "invalid split id format, expected a UUID"),
        }
    }
}

impl std::error::Error for SplitIdError {}

/// Unique identifier for a [`Split`](super::split::Split) within a transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SplitId(Uuid);

impl SplitId {
    /// Generates a new random split identifier.
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// Creates a [`SplitId`] from an existing UUID.
    pub const fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// Returns the underlying UUID.
    pub const fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl Default for SplitId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for SplitId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for SplitId {
    type Err = SplitIdError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let uuid = Uuid::parse_str(value.trim()).map_err(|_| SplitIdError::InvalidFormat)?;
        Ok(Self(uuid))
    }
}

impl TryFrom<&str> for SplitId {
    type Error = SplitIdError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<String> for SplitId {
    type Error = SplitIdError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<Uuid> for SplitId {
    fn from(value: Uuid) -> Self {
        Self::from_uuid(value)
    }
}

impl From<SplitId> for Uuid {
    fn from(value: SplitId) -> Self {
        value.as_uuid()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_split_id() {
        let id = SplitId::new();

        assert_eq!(id.to_string().len(), 36);
    }

    #[test]
    fn parses_split_id_from_uuid_string() {
        let id = SplitId::new();
        let parsed = SplitId::from_str(&id.to_string()).unwrap();

        assert_eq!(parsed, id);
    }

    #[test]
    fn rejects_invalid_split_id() {
        let err = SplitId::from_str("not-a-uuid").unwrap_err();

        assert_eq!(err, SplitIdError::InvalidFormat);
    }
}
