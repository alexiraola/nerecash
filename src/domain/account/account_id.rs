use std::fmt;
use std::str::FromStr;

use uuid::Uuid;

/// Error returned when an [`AccountId`] cannot be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountIdError {
    /// The id is not a valid UUID.
    InvalidFormat,
}

impl fmt::Display for AccountIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormat => write!(f, "invalid account id format, expected a UUID"),
        }
    }
}

impl std::error::Error for AccountIdError {}

/// Unique identifier for an [`Account`](super::account::Account).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AccountId(Uuid);

impl AccountId {
    /// Generates a new random account identifier.
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// Creates an [`AccountId`] from an existing UUID.
    pub const fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// Returns the underlying UUID.
    pub const fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl Default for AccountId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for AccountId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for AccountId {
    type Err = AccountIdError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let uuid = Uuid::parse_str(value.trim()).map_err(|_| AccountIdError::InvalidFormat)?;
        Ok(Self(uuid))
    }
}

impl TryFrom<&str> for AccountId {
    type Error = AccountIdError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<String> for AccountId {
    type Error = AccountIdError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<Uuid> for AccountId {
    fn from(value: Uuid) -> Self {
        Self::from_uuid(value)
    }
}

impl From<AccountId> for Uuid {
    fn from(value: AccountId) -> Self {
        value.as_uuid()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_account_id() {
        let id = AccountId::new();

        assert_eq!(id.to_string().len(), 36);
    }

    #[test]
    fn parses_account_id_from_uuid_string() {
        let id = AccountId::new();
        let parsed = AccountId::from_str(&id.to_string()).unwrap();

        assert_eq!(parsed, id);
    }

    #[test]
    fn rejects_invalid_account_id() {
        let err = AccountId::from_str("not-a-uuid").unwrap_err();

        assert_eq!(err, AccountIdError::InvalidFormat);
    }
}
