use std::fmt;
use std::str::FromStr;

/// Error returned when a [`Timestamp`] cannot be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimestampError {
    /// The timestamp string is not a valid Unix timestamp.
    InvalidFormat,
}

impl fmt::Display for TimestampError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormat => write!(f, "invalid timestamp format, expected Unix seconds"),
        }
    }
}

impl std::error::Error for TimestampError {}

/// A UTC timestamp value object represented as Unix seconds.
///
/// This is an unambiguous instant in time, independent of local timezone,
/// suitable for audit and log fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Timestamp(i64);

impl Timestamp {
    /// Returns the current UTC timestamp.
    pub fn now() -> Self {
        Self(chrono::Utc::now().timestamp())
    }

    /// Creates a [`Timestamp`] from Unix seconds.
    pub const fn from_unix_seconds(seconds: i64) -> Self {
        Self(seconds)
    }

    /// Returns the timestamp as Unix seconds.
    pub const fn as_unix_seconds(self) -> i64 {
        self.0
    }
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for Timestamp {
    type Err = TimestampError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let seconds = value
            .trim()
            .parse::<i64>()
            .map_err(|_| TimestampError::InvalidFormat)?;
        Ok(Self(seconds))
    }
}

impl TryFrom<&str> for Timestamp {
    type Error = TimestampError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<String> for Timestamp {
    type Error = TimestampError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<i64> for Timestamp {
    fn from(value: i64) -> Self {
        Self::from_unix_seconds(value)
    }
}

impl From<Timestamp> for i64 {
    fn from(value: Timestamp) -> Self {
        value.as_unix_seconds()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_from_unix_seconds() {
        let ts = Timestamp::from_unix_seconds(1_777_550_400);

        assert_eq!(ts.as_unix_seconds(), 1_777_550_400);
    }

    #[test]
    fn parses_unix_seconds() {
        let ts = Timestamp::from_str("1777550400").unwrap();

        assert_eq!(ts, Timestamp::from_unix_seconds(1_777_550_400));
    }

    #[test]
    fn displays_as_unix_seconds() {
        let ts = Timestamp::from_unix_seconds(1_777_550_400);

        assert_eq!(ts.to_string(), "1777550400");
    }

    #[test]
    fn rejects_invalid_format() {
        let err = Timestamp::from_str("not-a-timestamp").unwrap_err();

        assert_eq!(err, TimestampError::InvalidFormat);
    }

    #[test]
    fn orders_chronologically() {
        let earlier = Timestamp::from_unix_seconds(100);
        let later = Timestamp::from_unix_seconds(101);

        assert!(earlier < later);
    }

    #[test]
    fn converts_to_and_from_i64() {
        let ts = Timestamp::from(123_i64);

        assert_eq!(i64::from(ts), 123);
    }
}
