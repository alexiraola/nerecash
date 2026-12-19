use std::fmt;
use std::str::FromStr;

use uuid::Uuid;

/// Error returned when a [`TransactionId`] cannot be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransactionIdError {
    /// The id is not a valid UUID.
    InvalidFormat,
}

impl fmt::Display for TransactionIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormat => write!(f, "invalid transaction id format, expected a UUID"),
        }
    }
}

impl std::error::Error for TransactionIdError {}

/// Unique identifier for a [`Transaction`](super::transaction::Transaction).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TransactionId(Uuid);

impl TransactionId {
    /// Generates a new random transaction identifier.
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// Creates a [`TransactionId`] from an existing UUID.
    pub const fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// Returns the underlying UUID.
    pub const fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl Default for TransactionId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for TransactionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for TransactionId {
    type Err = TransactionIdError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let uuid = Uuid::parse_str(value.trim()).map_err(|_| TransactionIdError::InvalidFormat)?;
        Ok(Self(uuid))
    }
}

impl TryFrom<&str> for TransactionId {
    type Error = TransactionIdError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<String> for TransactionId {
    type Error = TransactionIdError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<Uuid> for TransactionId {
    fn from(value: Uuid) -> Self {
        Self::from_uuid(value)
    }
}

impl From<TransactionId> for Uuid {
    fn from(value: TransactionId) -> Self {
        value.as_uuid()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_transaction_id() {
        let id = TransactionId::new();

        assert_eq!(id.to_string().len(), 36);
    }

    #[test]
    fn parses_transaction_id_from_uuid_string() {
        let id = TransactionId::new();
        let parsed = TransactionId::from_str(&id.to_string()).unwrap();

        assert_eq!(parsed, id);
    }

    #[test]
    fn rejects_invalid_transaction_id() {
        let err = TransactionId::from_str("not-a-uuid").unwrap_err();

        assert_eq!(err, TransactionIdError::InvalidFormat);
    }
}
