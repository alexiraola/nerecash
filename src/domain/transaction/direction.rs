use std::fmt;
use std::str::FromStr;

/// Error returned when a [`Direction`] cannot be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DirectionError {
    /// The text is neither `debit` nor `credit`.
    Unknown,
}

impl fmt::Display for DirectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown => write!(f, "unknown split direction, expected 'debit' or 'credit'"),
        }
    }
}

impl std::error::Error for DirectionError {}

/// The side of the ledger affected by a [`Split`](super::split::Split).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Debit,
    Credit,
}

impl Direction {
    /// Returns the canonical textual representation of the direction.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Debit => "debit",
            Self::Credit => "credit",
        }
    }

    /// Returns the opposite direction.
    pub const fn opposite(self) -> Self {
        match self {
            Self::Debit => Self::Credit,
            Self::Credit => Self::Debit,
        }
    }
}

impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Direction {
    type Err = DirectionError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "debit" => Ok(Self::Debit),
            "credit" => Ok(Self::Credit),
            _ => Err(DirectionError::Unknown),
        }
    }
}

impl TryFrom<&str> for Direction {
    type Error = DirectionError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<String> for Direction {
    type Error = DirectionError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_opposite_direction() {
        assert_eq!(Direction::Debit.opposite(), Direction::Credit);
        assert_eq!(Direction::Credit.opposite(), Direction::Debit);
    }

    #[test]
    fn displays_canonical_names() {
        assert_eq!(Direction::Debit.to_string(), "debit");
        assert_eq!(Direction::Credit.to_string(), "credit");
    }

    #[test]
    fn parses_direction_ignoring_case_and_whitespace() {
        assert_eq!(Direction::from_str("  DEBIT ").unwrap(), Direction::Debit);
        assert_eq!(Direction::try_from("Credit").unwrap(), Direction::Credit);
    }

    #[test]
    fn rejects_unknown_direction() {
        assert_eq!(
            Direction::from_str("").unwrap_err(),
            DirectionError::Unknown
        );
        assert_eq!(
            Direction::from_str("debt").unwrap_err(),
            DirectionError::Unknown
        );
    }
}
