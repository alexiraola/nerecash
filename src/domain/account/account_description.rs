use std::fmt;

/// Error returned when an [`AccountDescription`] cannot be created.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountDescriptionError {
    /// The description is empty or contains only whitespace.
    Empty,
    /// The description exceeds the maximum allowed length.
    TooLong { max: usize, actual: usize },
}

impl fmt::Display for AccountDescriptionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "account description cannot be empty"),
            Self::TooLong { max, actual } => {
                write!(
                    f,
                    "account description is too long: {actual} characters (max {max})"
                )
            }
        }
    }
}

impl std::error::Error for AccountDescriptionError {}

/// A validated account description.
///
/// An account without a description should be represented by `None` rather
/// than by an empty [`AccountDescription`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AccountDescription(String);

impl AccountDescription {
    /// Maximum number of characters allowed in an account description.
    pub const MAX_LEN: usize = 500;

    /// Creates a new [`AccountDescription`] after validating its contents.
    ///
    /// The input is trimmed of leading and trailing whitespace.
    pub fn new(value: impl Into<String>) -> Result<Self, AccountDescriptionError> {
        let value = value.into().trim().to_string();
        let actual = value.chars().count();

        if actual == 0 {
            return Err(AccountDescriptionError::Empty);
        }

        if actual > Self::MAX_LEN {
            return Err(AccountDescriptionError::TooLong {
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

impl AsRef<str> for AccountDescription {
    fn as_ref(&self) -> &str {
        self.value()
    }
}

impl fmt::Display for AccountDescription {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.value())
    }
}

impl TryFrom<&str> for AccountDescription {
    type Error = AccountDescriptionError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<String> for AccountDescription {
    type Error = AccountDescriptionError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_a_valid_account_description() {
        let description = AccountDescription::new("Main checking account").unwrap();

        assert_eq!(description.value(), "Main checking account");
    }

    #[test]
    fn trims_account_description() {
        let description = AccountDescription::new("  Some notes  ").unwrap();

        assert_eq!(description.value(), "Some notes");
    }

    #[test]
    fn rejects_empty_account_description() {
        let err = AccountDescription::new("   ").unwrap_err();

        assert_eq!(err, AccountDescriptionError::Empty);
    }

    #[test]
    fn rejects_too_long_account_description() {
        let value = "a".repeat(AccountDescription::MAX_LEN + 1);
        let err = AccountDescription::new(value).unwrap_err();

        assert_eq!(
            err,
            AccountDescriptionError::TooLong {
                max: AccountDescription::MAX_LEN,
                actual: AccountDescription::MAX_LEN + 1
            }
        );
    }

    #[test]
    fn accepts_account_description_with_exactly_max_length() {
        let value = "a".repeat(AccountDescription::MAX_LEN);
        let description = AccountDescription::new(value.clone()).unwrap();

        assert_eq!(description.value(), value);
    }

    #[test]
    fn can_be_created_from_str_and_string() {
        let from_str = AccountDescription::try_from("Notes").unwrap();
        let from_string = AccountDescription::try_from(String::from("Notes")).unwrap();

        assert_eq!(from_str, from_string);
        assert_eq!(from_str.to_string(), "Notes");
    }
}
