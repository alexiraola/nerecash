use std::fmt;
use std::ops::{Add, Mul, Neg, Sub};
use std::str::FromStr;

/// Error returned when a [`Money`] value cannot be created or parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoneyError {
    /// The amount string is not a valid money representation.
    InvalidFormat,
    /// The minor units value is outside the valid range (`0..=99`).
    InvalidMinorUnits(u32),
    /// A ratio used for allocation is invalid.
    InvalidRatio,
    /// The operation overflowed the supported amount range.
    Overflow,
}

impl fmt::Display for MoneyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormat => write!(f, "invalid money format"),
            Self::InvalidMinorUnits(minor) => {
                write!(f, "invalid minor units: {minor} (expected 0..=99)")
            }
            Self::InvalidRatio => write!(f, "allocation ratios must be non-negative"),
            Self::Overflow => write!(f, "money operation overflowed"),
        }
    }
}

impl std::error::Error for MoneyError {}

/// A money value object represented as integer minor units (cents).
///
/// This type stores amounts as `i64` cents to avoid floating-point rounding
/// issues. For example, `12.34` is stored as `1234` cents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Money {
    cents: i64,
}

impl Money {
    /// Zero amount.
    pub const ZERO: Self = Self { cents: 0 };

    /// Number of minor units in one major unit.
    pub const MINOR_UNITS: i64 = 100;

    /// Creates a [`Money`] value from a total number of minor units (cents).
    pub const fn from_cents(cents: i64) -> Self {
        Self { cents }
    }

    /// Creates a [`Money`] value from whole major units.
    ///
    /// Returns [`MoneyError::Overflow`] if the amount cannot be represented.
    pub fn from_major(major: i64) -> Result<Self, MoneyError> {
        major
            .checked_mul(Self::MINOR_UNITS)
            .map(Self::from_cents)
            .ok_or(MoneyError::Overflow)
    }

    /// Creates a [`Money`] value from major and minor units.
    ///
    /// `minor` must be in the range `0..=99`. When `major` is negative, the
    /// minor units are subtracted (for example, `(-1, 25)` represents `-1.25`).
    pub fn new(major: i64, minor: u32) -> Result<Self, MoneyError> {
        if minor > 99 {
            return Err(MoneyError::InvalidMinorUnits(minor));
        }

        let major_cents = major
            .checked_mul(Self::MINOR_UNITS)
            .ok_or(MoneyError::Overflow)?;
        let minor = i64::from(minor);

        let cents = if major_cents < 0 {
            major_cents.checked_sub(minor)
        } else {
            major_cents.checked_add(minor)
        }
        .ok_or(MoneyError::Overflow)?;

        Ok(Self::from_cents(cents))
    }

    /// Returns the total amount in minor units (cents).
    pub const fn cents(self) -> i64 {
        self.cents
    }

    /// Returns `true` if the amount is zero.
    pub const fn is_zero(self) -> bool {
        self.cents == 0
    }

    /// Returns `true` if the amount is greater than zero.
    pub const fn is_positive(self) -> bool {
        self.cents > 0
    }

    /// Returns `true` if the amount is less than zero.
    pub const fn is_negative(self) -> bool {
        self.cents < 0
    }

    /// Returns the absolute value.
    pub fn abs(self) -> Self {
        Self::from_cents(self.cents.abs())
    }

    /// Adds another amount, returning [`MoneyError::Overflow`] on overflow.
    pub fn checked_add(self, other: Self) -> Result<Self, MoneyError> {
        self.cents
            .checked_add(other.cents)
            .map(Self::from_cents)
            .ok_or(MoneyError::Overflow)
    }

    /// Subtracts another amount, returning [`MoneyError::Overflow`] on overflow.
    pub fn checked_sub(self, other: Self) -> Result<Self, MoneyError> {
        self.cents
            .checked_sub(other.cents)
            .map(Self::from_cents)
            .ok_or(MoneyError::Overflow)
    }

    /// Multiplies the amount by a scalar, returning [`MoneyError::Overflow`] on overflow.
    pub fn checked_mul(self, factor: i64) -> Result<Self, MoneyError> {
        self.cents
            .checked_mul(factor)
            .map(Self::from_cents)
            .ok_or(MoneyError::Overflow)
    }

    /// Allocates the amount proportionally by the given ratios.
    ///
    /// Remainder cents are distributed one by one to the first allocations,
    /// preserving the total amount. Returns an empty vector when `ratios` is
    /// empty or when the sum of ratios is zero.
    pub fn allocate(self, ratios: &[i64]) -> Result<Vec<Self>, MoneyError> {
        if ratios.is_empty() {
            return Ok(Vec::new());
        }

        let total: i64 = ratios.iter().try_fold(0i64, |acc, &r| {
            if r < 0 {
                return Err(MoneyError::InvalidRatio);
            }
            acc.checked_add(r).ok_or(MoneyError::Overflow)
        })?;

        if total == 0 {
            return Ok(Vec::new());
        }

        let mut allocations = Vec::with_capacity(ratios.len());
        let mut remainder = self.cents;

        for &ratio in ratios {
            let share = self.cents.checked_mul(ratio).ok_or(MoneyError::Overflow)? / total;
            remainder -= share;
            allocations.push(Self::from_cents(share));
        }

        // Distribute leftover cents to preserve the total.
        for allocation in allocations
            .iter_mut()
            .take(remainder.unsigned_abs() as usize)
        {
            if remainder > 0 {
                allocation.cents += 1;
                remainder -= 1;
            } else if remainder < 0 {
                allocation.cents -= 1;
                remainder += 1;
            }
        }

        debug_assert!(remainder == 0);
        Ok(allocations)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.cents < 0 { "-" } else { "" };
        let abs = self.cents.unsigned_abs();
        let major = abs / (Self::MINOR_UNITS as u64);
        let minor = abs % (Self::MINOR_UNITS as u64);
        write!(f, "{sign}{major}.{minor:02}")
    }
}

impl FromStr for Money {
    type Err = MoneyError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let value = value.trim();
        if value.is_empty() {
            return Err(MoneyError::InvalidFormat);
        }

        let (sign, rest) = match value.strip_prefix('-') {
            Some(rest) => (-1i64, rest),
            None => (1i64, value.strip_prefix('+').unwrap_or(value)),
        };

        if rest.is_empty() || rest == "." {
            return Err(MoneyError::InvalidFormat);
        }

        let (major_str, minor_str) = match rest.split_once('.') {
            Some((major, minor)) => (major, minor),
            None => (rest, ""),
        };

        if major_str.is_empty() && minor_str.is_empty() {
            return Err(MoneyError::InvalidFormat);
        }

        if !major_str.chars().all(|c| c.is_ascii_digit()) {
            return Err(MoneyError::InvalidFormat);
        }
        if !minor_str.chars().all(|c| c.is_ascii_digit()) {
            return Err(MoneyError::InvalidFormat);
        }

        if minor_str.len() > 2 {
            return Err(MoneyError::InvalidFormat);
        }

        let major: i64 = if major_str.is_empty() {
            0
        } else {
            major_str.parse().map_err(|_| MoneyError::Overflow)?
        };

        let minor: i64 = match minor_str.len() {
            0 => 0,
            1 => {
                let digit: i64 = minor_str.parse().map_err(|_| MoneyError::InvalidFormat)?;
                digit * 10
            }
            2 => minor_str.parse().map_err(|_| MoneyError::InvalidFormat)?,
            _ => return Err(MoneyError::InvalidFormat),
        };

        let major_cents = major
            .checked_mul(Self::MINOR_UNITS)
            .ok_or(MoneyError::Overflow)?;
        let cents = major_cents
            .checked_add(minor)
            .ok_or(MoneyError::Overflow)?
            .checked_mul(sign)
            .ok_or(MoneyError::Overflow)?;

        Ok(Self::from_cents(cents))
    }
}

impl TryFrom<&str> for Money {
    type Error = MoneyError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<String> for Money {
    type Error = MoneyError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl Add for Money {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        self.checked_add(rhs).expect("money addition overflowed")
    }
}

impl Sub for Money {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        self.checked_sub(rhs).expect("money subtraction overflowed")
    }
}

impl Mul<i64> for Money {
    type Output = Self;

    fn mul(self, rhs: i64) -> Self::Output {
        self.checked_mul(rhs)
            .expect("money multiplication overflowed")
    }
}

impl Neg for Money {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::from_cents(self.cents.checked_neg().expect("money negation overflowed"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_from_cents() {
        let money = Money::from_cents(1234);

        assert_eq!(money.cents(), 1234);
        assert_eq!(money.to_string(), "12.34");
    }

    #[test]
    fn creates_from_major_and_minor() {
        let money = Money::new(12, 34).unwrap();

        assert_eq!(money.cents(), 1234);
    }

    #[test]
    fn creates_negative_from_major_and_minor() {
        let money = Money::new(-12, 34).unwrap();

        assert_eq!(money.cents(), -1234);
        assert_eq!(money.to_string(), "-12.34");
    }

    #[test]
    fn creates_zero_with_minor_units() {
        let money = Money::new(0, 50).unwrap();

        assert_eq!(money.cents(), 50);
        assert_eq!(money.to_string(), "0.50");
    }

    #[test]
    fn rejects_invalid_minor_units() {
        let err = Money::new(1, 100).unwrap_err();

        assert_eq!(err, MoneyError::InvalidMinorUnits(100));
    }

    #[test]
    fn parses_decimal_amounts() {
        assert_eq!(Money::from_str("12.34").unwrap(), Money::from_cents(1234));
        assert_eq!(Money::from_str("12.3").unwrap(), Money::from_cents(1230));
        assert_eq!(Money::from_str("12").unwrap(), Money::from_cents(1200));
        assert_eq!(Money::from_str("-0.99").unwrap(), Money::from_cents(-99));
        assert_eq!(Money::from_str("+2.50").unwrap(), Money::from_cents(250));
    }

    #[test]
    fn trims_whitespace_when_parsing() {
        let money = Money::from_str("  10.00  ").unwrap();

        assert_eq!(money, Money::from_cents(1000));
    }

    #[test]
    fn rejects_invalid_formats() {
        assert_eq!(Money::from_str("").unwrap_err(), MoneyError::InvalidFormat);
        assert_eq!(Money::from_str(".").unwrap_err(), MoneyError::InvalidFormat);
        assert_eq!(
            Money::from_str("1.234").unwrap_err(),
            MoneyError::InvalidFormat
        );
        assert_eq!(
            Money::from_str("abc").unwrap_err(),
            MoneyError::InvalidFormat
        );
        assert_eq!(
            Money::from_str("1.2.3").unwrap_err(),
            MoneyError::InvalidFormat
        );
    }

    #[test]
    fn supports_checked_arithmetic() {
        let a = Money::from_cents(150);
        let b = Money::from_cents(25);

        assert_eq!(a.checked_add(b).unwrap(), Money::from_cents(175));
        assert_eq!(a.checked_sub(b).unwrap(), Money::from_cents(125));
        assert_eq!(b.checked_mul(3).unwrap(), Money::from_cents(75));
    }

    #[test]
    fn supports_operators() {
        let a = Money::from_cents(150);
        let b = Money::from_cents(25);

        assert_eq!(a + b, Money::from_cents(175));
        assert_eq!(a - b, Money::from_cents(125));
        assert_eq!(b * 3, Money::from_cents(75));
        assert_eq!(-b, Money::from_cents(-25));
    }

    #[test]
    fn reports_overflow() {
        let err = Money::from_cents(i64::MAX)
            .checked_add(Money::from_cents(1))
            .unwrap_err();

        assert_eq!(err, MoneyError::Overflow);
    }

    #[test]
    fn allocates_without_losing_cents() {
        let allocations = Money::from_cents(100).allocate(&[1, 1, 1]).unwrap();

        assert_eq!(
            allocations,
            vec![
                Money::from_cents(34),
                Money::from_cents(33),
                Money::from_cents(33),
            ]
        );
        let total = allocations
            .iter()
            .copied()
            .fold(Money::ZERO, |acc, value| acc + value);
        assert_eq!(total, Money::from_cents(100));
    }

    #[test]
    fn displays_negative_amounts() {
        assert_eq!(Money::from_cents(-5).to_string(), "-0.05");
        assert_eq!(Money::from_cents(-105).to_string(), "-1.05");
    }

    #[test]
    fn can_be_created_from_str_and_string() {
        let from_str = Money::try_from("12.34").unwrap();
        let from_string = Money::try_from(String::from("12.34")).unwrap();

        assert_eq!(from_str, from_string);
        assert_eq!(from_str, Money::from_cents(1234));
    }
}
