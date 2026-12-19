use std::fmt;

/// Error returned when an [`AccountName`] cannot be created.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountNameError {
    /// The name is empty or contains only whitespace.
    Empty,
    /// The name exceeds the maximum allowed length.
    TooLong { max: usize, actual: usize },
}

impl fmt::Display for AccountNameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "account name cannot be empty"),
            Self::TooLong { max, actual } => {
                write!(
                    f,
                    "account name is too long: {actual} characters (max {max})"
                )
            }
        }
    }
}

impl std::error::Error for AccountNameError {}

/// A validated account name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AccountName(String);

impl AccountName {
    /// Maximum number of characters allowed in an account name.
    pub const MAX_LEN: usize = 100;

    /// Creates a new [`AccountName`] after validating its contents.
    ///
    /// The input is trimmed of leading and trailing whitespace.
    pub fn new(value: impl Into<String>) -> Result<Self, AccountNameError> {
        let value = value.into().trim().to_string();
        let actual = value.chars().count();

        if actual == 0 {
            return Err(AccountNameError::Empty);
        }

        if actual > Self::MAX_LEN {
            return Err(AccountNameError::TooLong {
                max: Self::MAX_LEN,
                actual,
            });
        }

        Ok(Self(value))
    }

    /// Returns the name as a string slice.
    pub fn value(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for AccountName {
    fn as_ref(&self) -> &str {
        self.value()
    }
}

impl fmt::Display for AccountName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.value())
    }
}

impl TryFrom<&str> for AccountName {
    type Error = AccountNameError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<String> for AccountName {
    type Error = AccountNameError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_a_valid_account_name() {
        let name = AccountName::new("Checking account").unwrap();

        assert_eq!(name.value(), "Checking account");
    }

    #[test]
    fn trims_account_name() {
        let name = AccountName::new("  Checking account  ").unwrap();

        assert_eq!(name.value(), "Checking account");
    }

    #[test]
    fn rejects_empty_account_name() {
        let err = AccountName::new("   ").unwrap_err();

        assert_eq!(err, AccountNameError::Empty);
    }

    #[test]
    fn rejects_too_long_account_name() {
        let value = "a".repeat(AccountName::MAX_LEN + 1);
        let err = AccountName::new(value).unwrap_err();

        assert_eq!(
            err,
            AccountNameError::TooLong {
                max: AccountName::MAX_LEN,
                actual: AccountName::MAX_LEN + 1
            }
        );
    }

    #[test]
    fn accepts_account_name_with_exactly_max_length() {
        let value = "a".repeat(AccountName::MAX_LEN);
        let name = AccountName::new(value.clone()).unwrap();

        assert_eq!(name.value(), value);
    }

    #[test]
    fn can_be_created_from_str_and_string() {
        let from_str = AccountName::try_from("Cash").unwrap();
        let from_string = AccountName::try_from(String::from("Cash")).unwrap();

        assert_eq!(from_str, from_string);
        assert_eq!(from_str.to_string(), "Cash");
    }
}
