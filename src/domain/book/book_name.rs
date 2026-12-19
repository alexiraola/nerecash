use std::fmt;

/// Error returned when a [`BookName`] cannot be created.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BookNameError {
    /// The name is empty or contains only whitespace.
    Empty,
    /// The name exceeds the maximum allowed length.
    TooLong { max: usize, actual: usize },
}

impl fmt::Display for BookNameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "book name cannot be empty"),
            Self::TooLong { max, actual } => {
                write!(f, "book name is too long: {actual} characters (max {max})")
            }
        }
    }
}

impl std::error::Error for BookNameError {}

/// A validated book name.
///
/// A book name must not be empty and must not exceed [`BookName::MAX_LEN`] characters.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BookName(String);

impl BookName {
    /// Maximum number of characters allowed in a book name.
    pub const MAX_LEN: usize = 100;

    /// Creates a new [`BookName`] after validating its contents.
    ///
    /// The input is trimmed of leading and trailing whitespace.
    pub fn new(value: impl Into<String>) -> Result<Self, BookNameError> {
        let value = value.into().trim().to_string();
        let actual = value.chars().count();

        if actual == 0 {
            return Err(BookNameError::Empty);
        }

        if actual > Self::MAX_LEN {
            return Err(BookNameError::TooLong {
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

impl AsRef<str> for BookName {
    fn as_ref(&self) -> &str {
        self.value()
    }
}

impl fmt::Display for BookName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.value())
    }
}

impl TryFrom<&str> for BookName {
    type Error = BookNameError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<String> for BookName {
    type Error = BookNameError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_a_valid_book_name() {
        let name = BookName::new("Personal accounts").unwrap();

        assert_eq!(name.value(), "Personal accounts");
    }

    #[test]
    fn trims_book_name() {
        let name = BookName::new("  Personal accounts  ").unwrap();

        assert_eq!(name.value(), "Personal accounts");
    }

    #[test]
    fn rejects_empty_book_name() {
        let err = BookName::new("   ").unwrap_err();

        assert_eq!(err, BookNameError::Empty);
    }

    #[test]
    fn rejects_too_long_book_name() {
        let value = "a".repeat(BookName::MAX_LEN + 1);
        let err = BookName::new(value).unwrap_err();

        assert_eq!(
            err,
            BookNameError::TooLong {
                max: BookName::MAX_LEN,
                actual: BookName::MAX_LEN + 1
            }
        );
    }

    #[test]
    fn accepts_book_name_with_exactly_max_length() {
        let value = "a".repeat(BookName::MAX_LEN);
        let name = BookName::new(value.clone()).unwrap();

        assert_eq!(name.value(), value);
    }
}
