use chrono::{Datelike, NaiveDate};
use std::fmt;
use std::str::FromStr;

/// Error returned when a [`Date`] cannot be created or parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DateError {
    /// The date string is not in the expected `YYYY-MM-DD` format.
    InvalidFormat,
    /// The date is not a valid calendar date.
    InvalidDate { year: i32, month: u8, day: u8 },
}

impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormat => write!(f, "invalid date format, expected YYYY-MM-DD"),
            Self::InvalidDate { year, month, day } => {
                write!(f, "invalid calendar date: {year:04}-{month:02}-{day:02}")
            }
        }
    }
}

impl std::error::Error for DateError {}

/// A calendar date value object representing an accounting date.
///
/// This is a timezone-independent date (year, month, day) backed by
/// [`chrono::NaiveDate`], suitable for accounting entries and journal ordering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Date(NaiveDate);

impl Date {
    /// Creates a new [`Date`] after validating it as a Gregorian calendar date.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self, DateError> {
        if !(1..=9999).contains(&year) {
            return Err(DateError::InvalidDate { year, month, day });
        }

        NaiveDate::from_ymd_opt(year, u32::from(month), u32::from(day))
            .map(Self)
            .ok_or(DateError::InvalidDate { year, month, day })
    }

    /// Returns the year component.
    pub fn year(self) -> i32 {
        self.0.year()
    }

    /// Returns the month component (`1..=12`).
    pub fn month(self) -> u8 {
        self.0.month() as u8
    }

    /// Returns the day component (`1..=31`).
    pub fn day(self) -> u8 {
        self.0.day() as u8
    }

    /// Returns the underlying [`NaiveDate`].
    pub const fn as_naive_date(self) -> NaiveDate {
        self.0
    }

    /// Creates a [`Date`] from a [`NaiveDate`].
    pub const fn from_naive_date(date: NaiveDate) -> Self {
        Self(date)
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.format("%Y-%m-%d"))
    }
}

impl FromStr for Date {
    type Err = DateError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let value = value.trim();

        // Enforce strict `YYYY-MM-DD` shape to keep parsing predictable.
        let bytes = value.as_bytes();
        if bytes.len() != 10
            || bytes[4] != b'-'
            || bytes[7] != b'-'
            || !bytes[0..4].iter().all(u8::is_ascii_digit)
            || !bytes[5..7].iter().all(u8::is_ascii_digit)
            || !bytes[8..10].iter().all(u8::is_ascii_digit)
        {
            return Err(DateError::InvalidFormat);
        }

        let year: i32 = value[0..4].parse().map_err(|_| DateError::InvalidFormat)?;
        let month: u8 = value[5..7].parse().map_err(|_| DateError::InvalidFormat)?;
        let day: u8 = value[8..10].parse().map_err(|_| DateError::InvalidFormat)?;

        Self::new(year, month, day)
    }
}

impl TryFrom<&str> for Date {
    type Error = DateError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<String> for Date {
    type Error = DateError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<NaiveDate> for Date {
    fn from(value: NaiveDate) -> Self {
        Self::from_naive_date(value)
    }
}

impl From<Date> for NaiveDate {
    fn from(value: Date) -> Self {
        value.as_naive_date()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_a_valid_date() {
        let date = Date::new(2026, 4, 30).unwrap();

        assert_eq!(date.year(), 2026);
        assert_eq!(date.month(), 4);
        assert_eq!(date.day(), 30);
    }

    #[test]
    fn parses_iso_date() {
        let date = Date::from_str("2026-04-30").unwrap();

        assert_eq!(date, Date::new(2026, 4, 30).unwrap());
    }

    #[test]
    fn trims_whitespace_when_parsing() {
        let date = Date::from_str("  2026-04-30  ").unwrap();

        assert_eq!(date, Date::new(2026, 4, 30).unwrap());
    }

    #[test]
    fn displays_as_iso_date() {
        let date = Date::new(2026, 1, 5).unwrap();

        assert_eq!(date.to_string(), "2026-01-05");
    }

    #[test]
    fn accepts_leap_day_in_leap_year() {
        let date = Date::new(2024, 2, 29).unwrap();

        assert_eq!(date.to_string(), "2024-02-29");
    }

    #[test]
    fn rejects_leap_day_in_non_leap_year() {
        let err = Date::new(2025, 2, 29).unwrap_err();

        assert_eq!(
            err,
            DateError::InvalidDate {
                year: 2025,
                month: 2,
                day: 29
            }
        );
    }

    #[test]
    fn rejects_invalid_calendar_dates() {
        assert_eq!(
            Date::new(2026, 13, 1).unwrap_err(),
            DateError::InvalidDate {
                year: 2026,
                month: 13,
                day: 1
            }
        );
        assert_eq!(
            Date::new(2026, 4, 31).unwrap_err(),
            DateError::InvalidDate {
                year: 2026,
                month: 4,
                day: 31
            }
        );
        assert_eq!(
            Date::new(2026, 0, 1).unwrap_err(),
            DateError::InvalidDate {
                year: 2026,
                month: 0,
                day: 1
            }
        );
    }

    #[test]
    fn rejects_invalid_formats() {
        assert_eq!(Date::from_str("").unwrap_err(), DateError::InvalidFormat);
        assert_eq!(
            Date::from_str("2026-4-30").unwrap_err(),
            DateError::InvalidFormat
        );
        assert_eq!(
            Date::from_str("26-04-30").unwrap_err(),
            DateError::InvalidFormat
        );
        assert_eq!(
            Date::from_str("2026/04/30").unwrap_err(),
            DateError::InvalidFormat
        );
        assert_eq!(
            Date::from_str("2026-04-30T00:00:00").unwrap_err(),
            DateError::InvalidFormat
        );
    }

    #[test]
    fn can_be_created_from_str_and_string() {
        let from_str = Date::try_from("2026-04-30").unwrap();
        let from_string = Date::try_from(String::from("2026-04-30")).unwrap();

        assert_eq!(from_str, from_string);
    }

    #[test]
    fn orders_chronologically() {
        let earlier = Date::new(2025, 12, 31).unwrap();
        let later = Date::new(2026, 1, 1).unwrap();

        assert!(earlier < later);
    }

    #[test]
    fn converts_to_and_from_naive_date() {
        let naive = NaiveDate::from_ymd_opt(2026, 4, 30).unwrap();
        let date = Date::from_naive_date(naive);

        assert_eq!(date.as_naive_date(), naive);
        assert_eq!(Date::from(naive), date);
        assert_eq!(NaiveDate::from(date), naive);
    }
}
