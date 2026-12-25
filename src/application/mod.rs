pub mod ledger;
pub mod ports;
pub mod use_cases;

use std::fmt;

/// Error returned by a [`ports::LedgerRepository`] implementation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepositoryError {
    /// The underlying storage operation failed.
    Storage(String),
    /// Stored data could not be decoded into domain types.
    InvalidData(String),
}

impl fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Storage(message) => write!(f, "storage error: {message}"),
            Self::InvalidData(message) => write!(f, "invalid stored data: {message}"),
        }
    }
}

impl std::error::Error for RepositoryError {}
