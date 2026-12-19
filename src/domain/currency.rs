use std::fmt;
use std::str::FromStr;

/// Error returned when a [`Currency`] cannot be created.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CurrencyError {
    /// The currency code is empty or contains only whitespace.
    Empty,
    /// The currency code does not have the expected length (3 letters).
    InvalidLength { actual: usize },
    /// The currency code contains non-alphabetic characters.
    InvalidCharacters,
}

impl fmt::Display for CurrencyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "currency code cannot be empty"),
            Self::InvalidLength { actual } => {
                write!(f, "currency code must be 3 letters, got {actual}")
            }
            Self::InvalidCharacters => {
                write!(f, "currency code must contain only ASCII letters")
            }
        }
    }
}

impl std::error::Error for CurrencyError {}

/// A currency value object represented by an ISO 4217 alphabetic code.
///
/// The code is normalized to uppercase (for example, `eur` becomes `EUR`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Currency(String);

impl Currency {
    /// Expected length of an ISO 4217 alphabetic currency code.
    pub const CODE_LEN: usize = 3;

    /// Creates a new [`Currency`] after validating its contents.
    ///
    /// The input is trimmed and normalized to uppercase. Returns an error if
    /// the value is not a three-letter ASCII alphabetic code.
    pub fn new(value: impl Into<String>) -> Result<Self, CurrencyError> {
        let value = value.into().trim().to_uppercase();

        if value.is_empty() {
            return Err(CurrencyError::Empty);
        }

        let actual = value.chars().count();
        if actual != Self::CODE_LEN {
            return Err(CurrencyError::InvalidLength { actual });
        }

        if !value.chars().all(|c| c.is_ascii_alphabetic()) {
            return Err(CurrencyError::InvalidCharacters);
        }

        Ok(Self(value))
    }

    /// Returns the currency code as a string slice.
    pub fn code(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for Currency {
    fn as_ref(&self) -> &str {
        self.code()
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl FromStr for Currency {
    type Err = CurrencyError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

impl TryFrom<&str> for Currency {
    type Error = CurrencyError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<String> for Currency {
    type Error = CurrencyError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_a_valid_currency() {
        let currency = Currency::new("EUR").unwrap();

        assert_eq!(currency.code(), "EUR");
    }

    #[test]
    fn normalizes_to_uppercase() {
        let currency = Currency::new("eur").unwrap();

        assert_eq!(currency.code(), "EUR");
    }

    #[test]
    fn trims_surrounding_whitespace() {
        let currency = Currency::new("  usd  ").unwrap();

        assert_eq!(currency.code(), "USD");
    }

    #[test]
    fn rejects_an_empty_code() {
        let err = Currency::new("").unwrap_err();

        assert_eq!(err, CurrencyError::Empty);
    }

    #[test]
    fn rejects_a_whitespace_only_code() {
        let err = Currency::new("   ").unwrap_err();

        assert_eq!(err, CurrencyError::Empty);
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(
            Currency::new("EU").unwrap_err(),
            CurrencyError::InvalidLength { actual: 2 }
        );
        assert_eq!(
            Currency::new("EURO").unwrap_err(),
            CurrencyError::InvalidLength { actual: 4 }
        );
    }

    #[test]
    fn rejects_non_alphabetic_characters() {
        let err = Currency::new("E1R").unwrap_err();

        assert_eq!(err, CurrencyError::InvalidCharacters);
    }

    #[test]
    fn can_be_created_from_str_and_string() {
        let from_str = Currency::try_from("USD").unwrap();
        let from_string = Currency::try_from(String::from("USD")).unwrap();

        assert_eq!(from_str, from_string);
    }

    #[test]
    fn displays_as_the_code() {
        let currency = Currency::new("GBP").unwrap();

        assert_eq!(currency.to_string(), "GBP");
    }
}
