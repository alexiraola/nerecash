use std::fmt;
use std::str::FromStr;

/// Error returned when an [`AccountType`] cannot be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountTypeError {
    /// The text does not name a known account type.
    Unknown,
}

impl fmt::Display for AccountTypeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown => write!(f, "unknown account type"),
        }
    }
}

impl std::error::Error for AccountTypeError {}

/// The accounting classification of an [`Account`](super::account::Account).
///
/// The type does not change the arithmetic of a balance, which is always
/// debits minus credits in the book's base currency. It determines which side
/// increases the balance and how the balance is presented in reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccountType {
    Asset,
    Liability,
    Equity,
    Income,
    Expense,
}

/// The side of a ledger that increases an account's balance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NormalBalance {
    Debit,
    Credit,
}

impl AccountType {
    /// Returns the canonical textual representation of the account type.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Asset => "asset",
            Self::Liability => "liability",
            Self::Equity => "equity",
            Self::Income => "income",
            Self::Expense => "expense",
        }
    }

    /// Returns the side that increases the balance of accounts of this type.
    pub const fn normal_balance(self) -> NormalBalance {
        match self {
            Self::Asset | Self::Expense => NormalBalance::Debit,
            Self::Liability | Self::Equity | Self::Income => NormalBalance::Credit,
        }
    }
}

impl fmt::Display for AccountType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for AccountType {
    type Err = AccountTypeError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "asset" => Ok(Self::Asset),
            "liability" => Ok(Self::Liability),
            "equity" => Ok(Self::Equity),
            "income" => Ok(Self::Income),
            "expense" => Ok(Self::Expense),
            _ => Err(AccountTypeError::Unknown),
        }
    }
}

impl TryFrom<&str> for AccountType {
    type Error = AccountTypeError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<String> for AccountType {
    type Error = AccountTypeError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl fmt::Display for NormalBalance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Debit => f.write_str("debit"),
            Self::Credit => f.write_str("credit"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_balance_is_debit_for_asset_and_expense() {
        assert_eq!(AccountType::Asset.normal_balance(), NormalBalance::Debit);
        assert_eq!(AccountType::Expense.normal_balance(), NormalBalance::Debit);
    }

    #[test]
    fn normal_balance_is_credit_for_liability_equity_and_income() {
        assert_eq!(
            AccountType::Liability.normal_balance(),
            NormalBalance::Credit
        );
        assert_eq!(AccountType::Equity.normal_balance(), NormalBalance::Credit);
        assert_eq!(AccountType::Income.normal_balance(), NormalBalance::Credit);
    }

    #[test]
    fn displays_canonical_names() {
        assert_eq!(AccountType::Asset.to_string(), "asset");
        assert_eq!(AccountType::Liability.to_string(), "liability");
        assert_eq!(AccountType::Equity.to_string(), "equity");
        assert_eq!(AccountType::Income.to_string(), "income");
        assert_eq!(AccountType::Expense.to_string(), "expense");
        assert_eq!(NormalBalance::Debit.to_string(), "debit");
        assert_eq!(NormalBalance::Credit.to_string(), "credit");
    }

    #[test]
    fn parses_all_account_types() {
        for account_type in [
            AccountType::Asset,
            AccountType::Liability,
            AccountType::Equity,
            AccountType::Income,
            AccountType::Expense,
        ] {
            assert_eq!(
                AccountType::from_str(account_type.as_str()).unwrap(),
                account_type
            );
        }
    }

    #[test]
    fn parses_type_ignoring_case_and_surrounding_whitespace() {
        assert_eq!(
            AccountType::from_str("  ASSET ").unwrap(),
            AccountType::Asset
        );
        assert_eq!(
            AccountType::try_from("Credit Card").unwrap_err(),
            AccountTypeError::Unknown
        );
    }

    #[test]
    fn rejects_unknown_account_type() {
        assert_eq!(
            AccountType::from_str("bank").unwrap_err(),
            AccountTypeError::Unknown
        );
        assert_eq!(
            AccountType::from_str("").unwrap_err(),
            AccountTypeError::Unknown
        );
        assert_eq!(
            AccountType::try_from(String::from("unknown")).unwrap_err(),
            AccountTypeError::Unknown
        );
    }
}
