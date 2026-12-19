use std::fmt;

/// Error returned when an [`AccountCode`] cannot be created.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountCodeError {
    /// The code is empty or contains only whitespace.
    Empty,
    /// The code exceeds the maximum allowed length.
    TooLong { max: usize, actual: usize },
}

impl fmt::Display for AccountCodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "account code cannot be empty"),
            Self::TooLong { max, actual } => {
                write!(
                    f,
                    "account code is too long: {actual} characters (max {max})"
                )
            }
        }
    }
}

impl std::error::Error for AccountCodeError {}

/// A validated account code, such as a account number.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AccountCode(String);

impl AccountCode {
    /// Maximum number of characters allowed in an account code.
    pub const MAX_LEN: usize = 32;

    /// Creates a new [`AccountCode`] after validating its contents.
    ///
    /// The input is trimmed of leading and trailing whitespace.
    pub fn new(value: impl Into<String>) -> Result<Self, AccountCodeError> {
        let value = value.into().trim().to_string();
        let actual = value.chars().count();

        if actual == 0 {
            return Err(AccountCodeError::Empty);
        }

        if actual > Self::MAX_LEN {
            return Err(AccountCodeError::TooLong {
                max: Self::MAX_LEN,
                actual,
            });
        }

        Ok(Self(value))
    }

    /// Returns the code as a string slice.
    pub fn value(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for AccountCode {
    fn as_ref(&self) -> &str {
        self.value()
    }
}

impl fmt::Display for AccountCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.value())
    }
}

impl TryFrom<&str> for AccountCode {
    type Error = AccountCodeError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<String> for AccountCode {
    type Error = AccountCodeError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_a_valid_account_code() {
        let code = AccountCode::new("1000").unwrap();

        assert_eq!(code.value(), "1000");
    }

    #[test]
    fn trims_account_code() {
        let code = AccountCode::new("  1000  ").unwrap();

        assert_eq!(code.value(), "1000");
    }

    #[test]
    fn rejects_empty_account_code() {
        let err = AccountCode::new("   ").unwrap_err();

        assert_eq!(err, AccountCodeError::Empty);
    }

    #[test]
    fn rejects_too_long_account_code() {
        let value = "a".repeat(AccountCode::MAX_LEN + 1);
        let err = AccountCode::new(value).unwrap_err();

        assert_eq!(
            err,
            AccountCodeError::TooLong {
                max: AccountCode::MAX_LEN,
                actual: AccountCode::MAX_LEN + 1
            }
        );
    }

    #[test]
    fn accepts_account_code_with_exactly_max_length() {
        let value = "a".repeat(AccountCode::MAX_LEN);
        let code = AccountCode::new(value.clone()).unwrap();

        assert_eq!(code.value(), value);
    }

    #[test]
    fn can_be_created_from_str_and_string() {
        let from_str = AccountCode::try_from("1000").unwrap();
        let from_string = AccountCode::try_from(String::from("1000")).unwrap();

        assert_eq!(from_str, from_string);
        assert_eq!(from_str.to_string(), "1000");
    }
}
