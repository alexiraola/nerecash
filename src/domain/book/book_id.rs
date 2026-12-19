use std::fmt;
use std::str::FromStr;

use uuid::Uuid;

/// Error returned when a [`BookId`] cannot be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BookIdError {
    /// The id is not a valid UUID.
    InvalidFormat,
}

impl fmt::Display for BookIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormat => write!(f, "invalid book id format, expected a UUID"),
        }
    }
}

impl std::error::Error for BookIdError {}

/// Unique identifier for a [`Book`](super::book::Book).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BookId(Uuid);

impl BookId {
    /// Generates a new random book identifier.
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// Creates a [`BookId`] from an existing UUID.
    pub const fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// Returns the underlying UUID.
    pub const fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl Default for BookId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for BookId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for BookId {
    type Err = BookIdError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let uuid = Uuid::parse_str(value.trim()).map_err(|_| BookIdError::InvalidFormat)?;
        Ok(Self(uuid))
    }
}

impl TryFrom<&str> for BookId {
    type Error = BookIdError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<String> for BookId {
    type Error = BookIdError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<Uuid> for BookId {
    fn from(value: Uuid) -> Self {
        Self::from_uuid(value)
    }
}

impl From<BookId> for Uuid {
    fn from(value: BookId) -> Self {
        value.as_uuid()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_book_id() {
        let id = BookId::new();

        assert_eq!(id.to_string().len(), 36);
    }

    #[test]
    fn parses_book_id_from_uuid_string() {
        let id = BookId::new();
        let parsed = BookId::from_str(&id.to_string()).unwrap();

        assert_eq!(parsed, id);
    }

    #[test]
    fn rejects_invalid_book_id() {
        let err = BookId::from_str("not-a-uuid").unwrap_err();

        assert_eq!(err, BookIdError::InvalidFormat);
    }
}
