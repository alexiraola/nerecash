use crate::domain::account::account_id::AccountId;
use crate::domain::currency::Currency;
use crate::domain::money::Money;

use super::direction::Direction;
use super::split_id::SplitId;

/// Error returned when a [`Split`] cannot be created or changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SplitError {
    /// The amount must be greater than zero.
    NonPositiveAmount,
}

impl std::fmt::Display for SplitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NonPositiveAmount => write!(f, "split amount must be greater than zero"),
        }
    }
}

impl std::error::Error for SplitError {}

/// One debit or credit movement of a transaction.
///
/// An `account_id` of `None` means the destination is not known yet. Such a
/// split is a pending posting and is shown as an imbalance until a real
/// account is set with [`Transaction::set_account`](super::transaction::Transaction::set_account).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Split {
    id: SplitId,
    account_id: Option<AccountId>,
    currency: Currency,
    direction: Direction,
    amount: Money,
}

impl Split {
    /// Creates a new [`Split`] after validating its amount.
    pub fn new(
        id: SplitId,
        account_id: Option<AccountId>,
        currency: Currency,
        direction: Direction,
        amount: Money,
    ) -> Result<Self, SplitError> {
        if !amount.is_positive() {
            return Err(SplitError::NonPositiveAmount);
        }

        Ok(Self {
            id,
            account_id,
            currency,
            direction,
            amount,
        })
    }

    /// Returns the split identifier.
    pub fn id(&self) -> SplitId {
        self.id
    }

    /// Returns the account identifier, or `None` for a pending posting.
    pub fn account_id(&self) -> Option<AccountId> {
        self.account_id
    }

    /// Returns the currency of the split.
    pub fn currency(&self) -> &Currency {
        &self.currency
    }

    /// Returns the direction of the movement.
    pub fn direction(&self) -> Direction {
        self.direction
    }

    /// Returns the positive amount of the movement.
    pub fn amount(&self) -> Money {
        self.amount
    }

    /// Returns `true` while the split has no account assigned.
    pub fn is_pending(&self) -> bool {
        self.account_id.is_none()
    }

    /// Sets or clears the account of the split.
    ///
    /// The application must ensure that the account uses the same currency as
    /// the split; only the account id is available in the domain.
    pub fn set_account(&mut self, account_id: Option<AccountId>) {
        self.account_id = account_id;
    }

    /// Replaces the direction and amount of the movement.
    pub fn set_movement(&mut self, direction: Direction, amount: Money) {
        self.direction = direction;
        self.amount = amount;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eur() -> Currency {
        Currency::new("EUR").unwrap()
    }

    #[test]
    fn creates_a_split() {
        let id = SplitId::new();
        let account_id = AccountId::new();
        let amount = Money::from_cents(1234);
        let split = Split::new(id, Some(account_id), eur(), Direction::Debit, amount).unwrap();

        assert_eq!(split.id(), id);
        assert_eq!(split.account_id(), Some(account_id));
        assert_eq!(split.currency(), &eur());
        assert_eq!(split.direction(), Direction::Debit);
        assert_eq!(split.amount(), amount);
        assert!(!split.is_pending());
    }

    #[test]
    fn creates_a_pending_split() {
        let split = Split::new(
            SplitId::new(),
            None,
            eur(),
            Direction::Credit,
            Money::from_cents(500),
        )
        .unwrap();

        assert!(split.is_pending());
        assert_eq!(split.account_id(), None);
    }

    #[test]
    fn rejects_non_positive_amounts() {
        for amount in [Money::ZERO, Money::from_cents(-1)] {
            let err =
                Split::new(SplitId::new(), None, eur(), Direction::Debit, amount).unwrap_err();

            assert_eq!(err, SplitError::NonPositiveAmount);
        }
    }

    #[test]
    fn sets_and_clears_the_account() {
        let mut split = Split::new(
            SplitId::new(),
            None,
            eur(),
            Direction::Credit,
            Money::from_cents(500),
        )
        .unwrap();
        let first = AccountId::new();
        let second = AccountId::new();

        split.set_account(Some(first));
        assert_eq!(split.account_id(), Some(first));
        assert!(!split.is_pending());

        split.set_account(Some(second));
        assert_eq!(split.account_id(), Some(second));

        split.set_account(None);
        assert_eq!(split.account_id(), None);
        assert!(split.is_pending());
    }
}
