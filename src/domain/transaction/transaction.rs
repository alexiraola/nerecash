use std::collections::HashSet;

use crate::domain::account::account_id::AccountId;
use crate::domain::currency::Currency;
use crate::domain::date::Date;
use crate::domain::money::Money;

use super::direction::Direction;
use super::imbalance::Imbalance;
use super::split::{Split, SplitError};
use super::split_id::SplitId;
use super::transaction_description::TransactionDescription;
use super::transaction_id::TransactionId;

/// Error returned when a [`Transaction`] cannot be created or changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransactionError {
    /// The transaction would have no assigned splits.
    NotEnoughSplits { actual: usize },
    /// Not all splits use the currency passed for the imbalance.
    CurrencyMismatch,
    /// Two splits share the same identifier.
    DuplicateSplitId,
    /// The sum of debits or credits overflowed.
    Overflow,
    /// No split has the given identifier.
    SplitNotFound,
    /// A supplied split amount is invalid.
    InvalidSplit(SplitError),
}

impl std::fmt::Display for TransactionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotEnoughSplits { actual } => {
                write!(
                    f,
                    "transaction needs at least one assigned split, got {actual}"
                )
            }
            Self::CurrencyMismatch => write!(f, "all splits must use the same currency"),
            Self::DuplicateSplitId => write!(f, "split ids must be unique within a transaction"),
            Self::Overflow => write!(f, "transaction amounts overflowed"),
            Self::SplitNotFound => write!(f, "no split has the given id"),
            Self::InvalidSplit(err) => write!(f, "invalid split: {err}"),
        }
    }
}

impl std::error::Error for TransactionError {}

/// A double-entry transaction made of balanced splits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    id: TransactionId,
    date: Date,
    description: TransactionDescription,
    splits: Vec<Split>,
    imbalance: Option<Imbalance>,
    // Currency used for the imbalance. It is resolved from the book by the
    // application at construction time; it is not an accounting currency of
    // the transaction itself.
    pending_currency: Currency,
}

impl Transaction {
    /// Creates a new [`Transaction`].
    ///
    /// If the supplied splits do not balance, an imbalance is created with the
    /// remainder and `pending_currency`. The application resolves that
    /// currency from the book; the transaction itself has no currency.
    pub fn new(
        id: TransactionId,
        date: Date,
        description: TransactionDescription,
        splits: Vec<Split>,
        pending_currency: Currency,
    ) -> Result<Self, TransactionError> {
        if splits.is_empty() {
            return Err(TransactionError::NotEnoughSplits { actual: 0 });
        }

        if splits
            .iter()
            .any(|split| split.currency() != &pending_currency)
        {
            return Err(TransactionError::CurrencyMismatch);
        }

        let mut ids = HashSet::with_capacity(splits.len());
        for split in &splits {
            if !ids.insert(split.id()) {
                return Err(TransactionError::DuplicateSplitId);
            }
        }

        let mut transaction = Self {
            id,
            date,
            description,
            splits,
            imbalance: None,
            pending_currency,
        };
        transaction.recalculate_imbalance()?;
        Ok(transaction)
    }

    /// Returns the transaction identifier.
    pub fn id(&self) -> TransactionId {
        self.id
    }

    /// Returns the accounting date.
    pub fn date(&self) -> Date {
        self.date
    }

    /// Changes the accounting date.
    pub fn set_date(&mut self, date: Date) {
        self.date = date;
    }

    /// Returns the transaction description.
    pub fn description(&self) -> &TransactionDescription {
        &self.description
    }

    /// Changes the transaction description.
    pub fn set_description(&mut self, description: TransactionDescription) {
        self.description = description;
    }

    /// Returns the assigned splits of the transaction.
    pub fn splits(&self) -> &[Split] {
        &self.splits
    }

    /// Returns the unbalanced remainder, if any.
    pub fn imbalance(&self) -> Option<&Imbalance> {
        self.imbalance.as_ref()
    }

    /// Returns `true` while the transaction has an unbalanced remainder.
    pub fn has_imbalance(&self) -> bool {
        self.imbalance.is_some()
    }

    /// Changes the account of an assigned split.
    ///
    /// The application must ensure that the account uses the same currency as
    /// the split; only the account id is available in the domain.
    pub fn set_account(
        &mut self,
        split_id: SplitId,
        account_id: AccountId,
    ) -> Result<(), TransactionError> {
        let split = self
            .splits
            .iter_mut()
            .find(|split| split.id() == split_id)
            .ok_or(TransactionError::SplitNotFound)?;

        split.set_account(account_id);
        Ok(())
    }

    /// Adds an assigned split and recalculates the imbalance.
    pub fn add_split(
        &mut self,
        account_id: AccountId,
        direction: Direction,
        amount: Money,
    ) -> Result<SplitId, TransactionError> {
        let id = SplitId::new();
        let split = Split::new(
            id,
            account_id,
            self.pending_currency.clone(),
            direction,
            amount,
        )
        .map_err(TransactionError::InvalidSplit)?;

        self.splits.push(split);
        if let Err(err) = self.recalculate_imbalance() {
            self.splits.pop();
            return Err(err);
        }

        Ok(id)
    }

    /// Changes the direction or amount of an assigned split and recalculates
    /// the imbalance.
    pub fn update_split(
        &mut self,
        split_id: SplitId,
        direction: Direction,
        amount: Money,
    ) -> Result<(), TransactionError> {
        if !amount.is_positive() {
            return Err(TransactionError::InvalidSplit(
                SplitError::NonPositiveAmount,
            ));
        }

        let index = self
            .splits
            .iter()
            .position(|split| split.id() == split_id)
            .ok_or(TransactionError::SplitNotFound)?;

        let previous = (self.splits[index].direction(), self.splits[index].amount());
        self.splits[index].set_movement(direction, amount);
        if let Err(err) = self.recalculate_imbalance() {
            self.splits[index].set_movement(previous.0, previous.1);
            return Err(err);
        }

        Ok(())
    }

    /// Removes an assigned split and recalculates the imbalance.
    ///
    /// Removing the last assigned split is rejected because it would be
    /// equivalent to deleting the transaction.
    pub fn remove_split(&mut self, split_id: SplitId) -> Result<(), TransactionError> {
        let index = self
            .splits
            .iter()
            .position(|split| split.id() == split_id)
            .ok_or(TransactionError::SplitNotFound)?;

        if self.splits.len() == 1 {
            return Err(TransactionError::NotEnoughSplits {
                actual: self.splits.len(),
            });
        }

        let removed = self.splits.remove(index);
        if let Err(err) = self.recalculate_imbalance() {
            self.splits.insert(index, removed);
            return Err(err);
        }

        Ok(())
    }

    /// Recomputes the imbalance from the assigned splits.
    fn recalculate_imbalance(&mut self) -> Result<(), TransactionError> {
        let mut debits = Money::ZERO;
        let mut credits = Money::ZERO;

        for split in &self.splits {
            let total = match split.direction() {
                Direction::Debit => &mut debits,
                Direction::Credit => &mut credits,
            };
            *total = total
                .checked_add(split.amount())
                .map_err(|_| TransactionError::Overflow)?;
        }

        let remainder = debits
            .checked_sub(credits)
            .map_err(|_| TransactionError::Overflow)?;

        if self.splits.is_empty() {
            return Err(TransactionError::NotEnoughSplits { actual: 0 });
        }

        self.imbalance = if remainder.is_zero() {
            None
        } else {
            Some(balancing_imbalance(remainder))
        };

        Ok(())
    }
}

/// Returns the imbalance that cancels a positive or negative remainder.
fn balancing_imbalance(remainder: Money) -> Imbalance {
    if remainder.is_positive() {
        Imbalance::new(Direction::Credit, remainder)
    } else {
        Imbalance::new(Direction::Debit, remainder.abs())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eur() -> Currency {
        Currency::new("EUR").unwrap()
    }

    fn split(account_id: AccountId, direction: Direction, cents: i64) -> Split {
        Split::new(
            SplitId::new(),
            account_id,
            eur(),
            direction,
            Money::from_cents(cents),
        )
        .unwrap()
    }

    fn transaction(splits: Vec<Split>) -> Transaction {
        Transaction::new(
            TransactionId::new(),
            Date::new(2026, 12, 19).unwrap(),
            TransactionDescription::new("Groceries").unwrap(),
            splits,
            eur(),
        )
        .unwrap()
    }

    fn imbalance(transaction: &Transaction) -> &Imbalance {
        transaction.imbalance().unwrap()
    }

    #[test]
    fn creates_balanced_transaction_without_imbalance() {
        let id = TransactionId::new();
        let date = Date::new(2026, 12, 19).unwrap();
        let description = TransactionDescription::new("Groceries").unwrap();
        let splits = vec![
            split(AccountId::new(), Direction::Debit, 1000),
            split(AccountId::new(), Direction::Credit, 1000),
        ];

        let transaction = Transaction::new(id, date, description.clone(), splits, eur()).unwrap();

        assert_eq!(transaction.id(), id);
        assert_eq!(transaction.date(), date);
        assert_eq!(transaction.description(), &description);
        assert_eq!(transaction.splits().len(), 2);
        assert!(!transaction.has_imbalance());
    }

    #[test]
    fn creates_transaction_from_single_split_and_adds_imbalance() {
        let transaction = transaction(vec![split(AccountId::new(), Direction::Debit, 1000)]);

        let imbalance = imbalance(&transaction);
        assert_eq!(imbalance.direction(), Direction::Credit);
        assert_eq!(imbalance.amount(), Money::from_cents(1000));
        assert_eq!(transaction.splits().len(), 1);
        assert!(transaction.has_imbalance());
    }

    #[test]
    fn adds_imbalance_debit_when_credits_exceed_debits() {
        let transaction = transaction(vec![split(AccountId::new(), Direction::Credit, 1000)]);

        let imbalance = imbalance(&transaction);
        assert_eq!(imbalance.direction(), Direction::Debit);
        assert_eq!(imbalance.amount(), Money::from_cents(1000));
    }

    #[test]
    fn rejects_currency_mismatch() {
        let usd_split = Split::new(
            SplitId::new(),
            AccountId::new(),
            Currency::new("USD").unwrap(),
            Direction::Debit,
            Money::from_cents(1000),
        )
        .unwrap();
        let err = Transaction::new(
            TransactionId::new(),
            Date::new(2026, 12, 19).unwrap(),
            TransactionDescription::new("Groceries").unwrap(),
            vec![usd_split],
            eur(),
        )
        .unwrap_err();

        assert_eq!(err, TransactionError::CurrencyMismatch);
    }

    #[test]
    fn rejects_duplicate_split_ids() {
        let id = SplitId::new();
        let first = Split::new(
            id,
            AccountId::new(),
            eur(),
            Direction::Debit,
            Money::from_cents(1000),
        )
        .unwrap();
        let second = Split::new(
            id,
            AccountId::new(),
            eur(),
            Direction::Credit,
            Money::from_cents(1000),
        )
        .unwrap();
        let err = Transaction::new(
            TransactionId::new(),
            Date::new(2026, 12, 19).unwrap(),
            TransactionDescription::new("Groceries").unwrap(),
            vec![first, second],
            eur(),
        )
        .unwrap_err();

        assert_eq!(err, TransactionError::DuplicateSplitId);
    }

    #[test]
    fn rejects_transactions_without_splits() {
        let err = Transaction::new(
            TransactionId::new(),
            Date::new(2026, 12, 19).unwrap(),
            TransactionDescription::new("Groceries").unwrap(),
            vec![],
            eur(),
        )
        .unwrap_err();

        assert_eq!(err, TransactionError::NotEnoughSplits { actual: 0 });
    }

    #[test]
    fn reports_overflow_when_totals_cannot_be_added() {
        let err = Transaction::new(
            TransactionId::new(),
            Date::new(2026, 12, 19).unwrap(),
            TransactionDescription::new("Groceries").unwrap(),
            vec![
                split(AccountId::new(), Direction::Debit, i64::MAX),
                split(AccountId::new(), Direction::Debit, 1),
            ],
            eur(),
        )
        .unwrap_err();

        assert_eq!(err, TransactionError::Overflow);
    }

    #[test]
    fn sets_account_on_an_assigned_split() {
        let mut transaction = transaction(vec![
            split(AccountId::new(), Direction::Debit, 1000),
            split(AccountId::new(), Direction::Credit, 1000),
        ]);
        let split_id = transaction.splits()[0].id();
        let replacement = AccountId::new();

        transaction.set_account(split_id, replacement).unwrap();

        assert_eq!(transaction.splits()[0].account_id(), replacement);
        assert!(!transaction.has_imbalance());
    }

    #[test]
    fn rejects_setting_account_for_an_unknown_split() {
        let mut transaction = transaction(vec![
            split(AccountId::new(), Direction::Debit, 1000),
            split(AccountId::new(), Direction::Credit, 1000),
        ]);

        assert_eq!(
            transaction
                .set_account(SplitId::new(), AccountId::new())
                .unwrap_err(),
            TransactionError::SplitNotFound
        );
    }

    #[test]
    fn add_split_that_balances_removes_imbalance() {
        let mut transaction = transaction(vec![split(AccountId::new(), Direction::Debit, 10000)]);

        transaction
            .add_split(
                AccountId::new(),
                Direction::Credit,
                Money::from_cents(10000),
            )
            .unwrap();

        assert_eq!(transaction.splits().len(), 2);
        assert!(!transaction.has_imbalance());
    }

    #[test]
    fn add_split_reduces_imbalance_when_it_partially_resolves_it() {
        let mut transaction = transaction(vec![split(AccountId::new(), Direction::Debit, 10000)]);

        transaction
            .add_split(AccountId::new(), Direction::Credit, Money::from_cents(4000))
            .unwrap();

        assert_eq!(transaction.splits().len(), 2);
        let imbalance = imbalance(&transaction);
        assert_eq!(imbalance.direction(), Direction::Credit);
        assert_eq!(imbalance.amount(), Money::from_cents(6000));
    }

    #[test]
    fn update_split_recalculates_imbalance() {
        let mut transaction = transaction(vec![split(AccountId::new(), Direction::Debit, 10000)]);
        let assigned_id = transaction.splits()[0].id();

        transaction
            .update_split(assigned_id, Direction::Debit, Money::from_cents(8000))
            .unwrap();

        let imbalance = imbalance(&transaction);
        assert_eq!(imbalance.direction(), Direction::Credit);
        assert_eq!(imbalance.amount(), Money::from_cents(8000));
    }

    #[test]
    fn update_split_rejects_unknown_split() {
        let mut transaction = transaction(vec![
            split(AccountId::new(), Direction::Debit, 1000),
            split(AccountId::new(), Direction::Credit, 1000),
        ]);

        assert_eq!(
            transaction
                .update_split(SplitId::new(), Direction::Debit, Money::from_cents(1000))
                .unwrap_err(),
            TransactionError::SplitNotFound
        );
    }

    #[test]
    fn remove_split_from_balanced_transaction_creates_imbalance() {
        let origin = split(AccountId::new(), Direction::Debit, 1000);
        let destination = split(AccountId::new(), Direction::Credit, 1000);
        let destination_id = destination.id();
        let mut transaction = transaction(vec![origin, destination]);

        transaction.remove_split(destination_id).unwrap();

        assert_eq!(transaction.splits().len(), 1);
        let imbalance = imbalance(&transaction);
        assert_eq!(imbalance.direction(), Direction::Credit);
        assert_eq!(imbalance.amount(), Money::from_cents(1000));
    }

    #[test]
    fn remove_split_recalculates_existing_imbalance() {
        let first = split(AccountId::new(), Direction::Debit, 10000);
        let second = split(AccountId::new(), Direction::Credit, 4000);
        let second_id = second.id();
        let mut transaction = transaction(vec![first, second]);
        assert!(transaction.has_imbalance());

        transaction.remove_split(second_id).unwrap();

        assert_eq!(transaction.splits().len(), 1);
        let imbalance = imbalance(&transaction);
        assert_eq!(imbalance.direction(), Direction::Credit);
        assert_eq!(imbalance.amount(), Money::from_cents(10000));
    }

    #[test]
    fn remove_split_rejects_when_it_is_the_last_assigned_split() {
        let mut transaction = transaction(vec![split(AccountId::new(), Direction::Debit, 1000)]);
        let assigned_id = transaction.splits()[0].id();
        let before = transaction.clone();

        assert_eq!(
            transaction.remove_split(assigned_id).unwrap_err(),
            TransactionError::NotEnoughSplits { actual: 1 }
        );
        assert_eq!(transaction, before);
    }

    #[test]
    fn remove_split_rejects_unknown_split() {
        let mut transaction = transaction(vec![
            split(AccountId::new(), Direction::Debit, 1000),
            split(AccountId::new(), Direction::Credit, 1000),
        ]);
        let before = transaction.clone();

        assert_eq!(
            transaction.remove_split(SplitId::new()).unwrap_err(),
            TransactionError::SplitNotFound
        );
        assert_eq!(transaction, before);
    }

    #[test]
    fn rejects_invalid_split_amounts_without_changing_the_transaction() {
        let mut transaction = transaction(vec![
            split(AccountId::new(), Direction::Debit, 1000),
            split(AccountId::new(), Direction::Credit, 1000),
        ]);
        let before = transaction.clone();

        assert_eq!(
            transaction
                .add_split(AccountId::new(), Direction::Debit, Money::ZERO)
                .unwrap_err(),
            TransactionError::InvalidSplit(SplitError::NonPositiveAmount)
        );
        let assigned_id = transaction.splits()[0].id();
        assert_eq!(
            transaction
                .update_split(assigned_id, Direction::Debit, Money::from_cents(-1))
                .unwrap_err(),
            TransactionError::InvalidSplit(SplitError::NonPositiveAmount)
        );
        assert_eq!(transaction, before);
    }

    #[test]
    fn set_date_and_description_update_transaction() {
        let mut transaction = transaction(vec![
            split(AccountId::new(), Direction::Debit, 1000),
            split(AccountId::new(), Direction::Credit, 1000),
        ]);
        let new_date = Date::new(2026, 12, 20).unwrap();
        let new_description = TransactionDescription::new("Rent").unwrap();

        transaction.set_date(new_date);
        transaction.set_description(new_description.clone());

        assert_eq!(transaction.date(), new_date);
        assert_eq!(transaction.description(), &new_description);
    }
}
