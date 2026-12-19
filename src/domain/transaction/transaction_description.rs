use std::fmt;

/// Error returned when a [`TransactionDescription`] cannot be created.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransactionDescriptionError {
    /// The description is empty or contains only whitespace.
    Empty,
    /// The description exceeds the maximum allowed length.
    TooLong { max: usize, actual: usize },
}

impl fmt::Display for TransactionDescriptionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "transaction description cannot be empty"),
            Self::TooLong { max, actual } => {
                write!(
                    f,
                    "transaction description is too long: {actual} characters (max {max})"
                )
            }
        }
    }
}

impl std::error::Error for TransactionDescriptionError {}

/// A validated transaction description.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TransactionDescription(String);

impl TransactionDescription {
    /// Maximum number of characters allowed in a transaction description.
    pub const MAX_LEN: usize = 500;

    /// Creates a new [`TransactionDescription`] after validating its contents.
    ///
    /// The input is trimmed of leading and trailing whitespace.
    pub fn new(value: impl Into<String>) -> Result<Self, TransactionDescriptionError> {
        let value = value.into().trim().to_string();
        let actual = value.chars().count();

        if actual == 0 {
            return Err(TransactionDescriptionError::Empty);
        }

        if actual > Self::MAX_LEN {
            return Err(TransactionDescriptionError::TooLong {
                max: Self::MAX_LEN,
                actual,
            });
        }

        Ok(Self(value))
    }

    /// Returns the description as a string slice.
    pub fn value(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for TransactionDescription {
    fn as_ref(&self) -> &str {
        self.value()
    }
}

impl fmt::Display for TransactionDescription {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.value())
    }
}

impl TryFrom<&str> for TransactionDescription {
    type Error = TransactionDescriptionError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<String> for TransactionDescription {
    type Error = TransactionDescriptionError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_a_valid_transaction_description() {
        let description = TransactionDescription::new("Groceries").unwrap();

        assert_eq!(description.value(), "Groceries");
    }

    #[test]
    fn trims_transaction_description() {
        let description = TransactionDescription::new("  Groceries  ").unwrap();

        assert_eq!(description.value(), "Groceries");
    }

    #[test]
    fn rejects_empty_transaction_description() {
        let err = TransactionDescription::new("   ").unwrap_err();

        assert_eq!(err, TransactionDescriptionError::Empty);
    }

    #[test]
    fn rejects_too_long_transaction_description() {
        let value = "a".repeat(TransactionDescription::MAX_LEN + 1);
        let err = TransactionDescription::new(value).unwrap_err();

        assert_eq!(
            err,
            TransactionDescriptionError::TooLong {
                max: TransactionDescription::MAX_LEN,
                actual: TransactionDescription::MAX_LEN + 1
            }
        );
    }

    #[test]
    fn accepts_description_with_exactly_max_length() {
        let value = "a".repeat(TransactionDescription::MAX_LEN);
        let description = TransactionDescription::new(value.clone()).unwrap();

        assert_eq!(description.value(), value);
    }

    #[test]
    fn can_be_created_from_str_and_string() {
        let from_str = TransactionDescription::try_from("Rent").unwrap();
        let from_string = TransactionDescription::try_from(String::from("Rent")).unwrap();

        assert_eq!(from_str, from_string);
        assert_eq!(from_str.to_string(), "Rent");
    }
}
