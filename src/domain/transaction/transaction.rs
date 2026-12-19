use std::collections::HashSet;

use crate::domain::account::account_id::AccountId;
use crate::domain::currency::Currency;
use crate::domain::date::Date;
use crate::domain::money::Money;

use super::direction::Direction;
use super::split::{Split, SplitError};
use super::split_id::SplitId;
use super::transaction_description::TransactionDescription;
use super::transaction_id::TransactionId;

/// Error returned when a [`Transaction`] cannot be created or changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransactionError {
    /// The transaction would have fewer than two splits.
    NotEnoughSplits { actual: usize },
    /// More than one split has no account assigned.
    MultiplePendingSplits,
    /// Not all splits use the currency passed for the pending split.
    CurrencyMismatch,
    /// Two splits share the same identifier.
    DuplicateSplitId,
    /// The sum of debits or credits overflowed.
    Overflow,
    /// An existing pending split does not represent the unbalanced remainder.
    Unbalanced { debits: Money, credits: Money },
    /// No split has the given identifier.
    SplitNotFound,
    /// A supplied split amount is invalid.
    InvalidSplit(SplitError),
}

impl std::fmt::Display for TransactionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotEnoughSplits { actual } => {
                write!(f, "transaction needs at least two splits, got {actual}")
            }
            Self::MultiplePendingSplits => {
                write!(f, "transaction cannot have more than one pending split")
            }
            Self::CurrencyMismatch => write!(f, "all splits must use the same currency"),
            Self::DuplicateSplitId => write!(f, "split ids must be unique within a transaction"),
            Self::Overflow => write!(f, "transaction amounts overflowed"),
            Self::Unbalanced { debits, credits } => {
                write!(
                    f,
                    "pending split does not balance debits {debits} and credits {credits}"
                )
            }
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
    // Currency used for a pending split. It is resolved from the book by the
    // application at construction time; it is not an accounting currency of
    // the transaction itself.
    pending_currency: Currency,
}

impl Transaction {
    /// Creates a new [`Transaction`].
    ///
    /// If the supplied splits do not balance, a single pending split is added
    /// with the remainder and `pending_currency`. The application resolves that
    /// currency from the book; the transaction itself has no currency.
    pub fn new(
        id: TransactionId,
        date: Date,
        description: TransactionDescription,
        mut splits: Vec<Split>,
        pending_currency: Currency,
    ) -> Result<Self, TransactionError> {
        if splits.is_empty() {
            return Err(TransactionError::NotEnoughSplits { actual: 0 });
        }

        if splits.iter().filter(|split| split.is_pending()).count() > 1 {
            return Err(TransactionError::MultiplePendingSplits);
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

        // A pending split is the balancing leg, so the remainder is computed
        // only from splits that already have an account.
        let mut debits = Money::ZERO;
        let mut credits = Money::ZERO;
        for split in splits.iter().filter(|split| !split.is_pending()) {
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

        let adds_pending = !remainder.is_zero() && !splits.iter().any(Split::is_pending);
        let final_len = splits.len() + usize::from(adds_pending);
        if final_len < 2 {
            return Err(TransactionError::NotEnoughSplits { actual: final_len });
        }

        if let Some(pending) = splits.iter_mut().find(|split| split.is_pending()) {
            if remainder.is_zero() {
                return Err(TransactionError::Unbalanced { debits, credits });
            }

            let (direction, amount) = balancing_entry(remainder);
            if pending.direction() != direction || pending.amount() != amount {
                return Err(TransactionError::Unbalanced { debits, credits });
            }
        } else if !remainder.is_zero() {
            let (direction, amount) = balancing_entry(remainder);
            let pending = Split::new(
                SplitId::new(),
                None,
                pending_currency.clone(),
                direction,
                amount,
            )
            .map_err(|_| TransactionError::Unbalanced { debits, credits })?;
            splits.push(pending);
        }

        Ok(Self {
            id,
            date,
            description,
            splits,
            pending_currency,
        })
    }

    /// Returns the transaction identifier.
    pub fn id(&self) -> TransactionId {
        self.id
    }

    /// Returns the accounting date.
    pub fn date(&self) -> Date {
        self.date
    }

    /// Returns the transaction description.
    pub fn description(&self) -> &TransactionDescription {
        &self.description
    }

    /// Returns the splits of the transaction.
    pub fn splits(&self) -> &[Split] {
        &self.splits
    }

    /// Returns `true` while any split is waiting for an account.
    pub fn has_pending_splits(&self) -> bool {
        self.splits.iter().any(Split::is_pending)
    }

    /// Sets or clears the account of a split.
    ///
    /// `Some` assigns or replaces the account; `None` makes the split pending
    /// again. The pending split is recalculated afterwards. The application
    /// must ensure that the account uses the same currency as the split; only
    /// the account id is available in the domain.
    pub fn set_account(
        &mut self,
        split_id: SplitId,
        account_id: Option<AccountId>,
    ) -> Result<(), TransactionError> {
        let index = self
            .splits
            .iter()
            .position(|split| split.id() == split_id)
            .ok_or(TransactionError::SplitNotFound)?;

        let previous = self.splits[index].account_id();
        self.splits[index].set_account(account_id);

        // When clearing an account, keep an already pending split as the anchor
        // so the released movement is merged into it instead of replacing it.
        let excluded = account_id.is_none().then_some(split_id);
        if let Err(err) = self.recalculate_pending(excluded) {
            self.splits[index].set_account(previous);
            return Err(err);
        }

        Ok(())
    }

    /// Adds an assigned split and recalculates the pending split.
    ///
    /// This resolves part of the pending balance: the new movement is included
    /// in the assigned totals and the pending split is reduced accordingly.
    pub fn add_split(
        &mut self,
        account_id: AccountId,
        direction: Direction,
        amount: Money,
    ) -> Result<SplitId, TransactionError> {
        let id = SplitId::new();
        let split = Split::new(
            id,
            Some(account_id),
            self.pending_currency.clone(),
            direction,
            amount,
        )
        .map_err(TransactionError::InvalidSplit)?;

        self.splits.push(split);
        if let Err(err) = self.recalculate_pending(None) {
            self.splits.pop();
            return Err(err);
        }

        Ok(id)
    }

    /// Changes the direction or amount of a split and recalculates the pending
    /// split.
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
        if let Err(err) = self.recalculate_pending(None) {
            self.splits[index].set_movement(previous.0, previous.1);
            return Err(err);
        }

        Ok(())
    }

    /// Recomputes the pending split from the assigned splits.
    ///
    /// At most one pending split remains. `excluded` identifies a split that
    /// just became pending and should be removed when another pending split
    /// already exists.
    fn recalculate_pending(&mut self, excluded: Option<SplitId>) -> Result<(), TransactionError> {
        let mut debits = Money::ZERO;
        let mut credits = Money::ZERO;
        let mut assigned_count = 0usize;
        let mut anchor = None;

        for split in &self.splits {
            if split.is_pending() {
                if excluded != Some(split.id()) && anchor.is_none() {
                    anchor = Some(split.id());
                }
                continue;
            }

            assigned_count += 1;
            let total = match split.direction() {
                Direction::Debit => &mut debits,
                Direction::Credit => &mut credits,
            };
            *total = total
                .checked_add(split.amount())
                .map_err(|_| TransactionError::Overflow)?;
        }

        if anchor.is_none() {
            anchor = self
                .splits
                .iter()
                .find(|split| split.is_pending())
                .map(Split::id);
        }

        let remainder = debits
            .checked_sub(credits)
            .map_err(|_| TransactionError::Overflow)?;
        let keep_pending = !remainder.is_zero();
        let final_len = assigned_count + usize::from(keep_pending);

        if final_len < 2 {
            return Err(TransactionError::NotEnoughSplits { actual: final_len });
        }

        let new_pending = if keep_pending && anchor.is_none() {
            let (direction, amount) = balancing_entry(remainder);
            Some(
                Split::new(
                    SplitId::new(),
                    None,
                    self.pending_currency.clone(),
                    direction,
                    amount,
                )
                .map_err(|_| TransactionError::Overflow)?,
            )
        } else {
            None
        };

        let anchor = if keep_pending { anchor } else { None };
        self.splits
            .retain(|split| !split.is_pending() || Some(split.id()) == anchor);

        if let Some(pending) = new_pending {
            self.splits.push(pending);
        } else if let Some(id) = anchor {
            let (direction, amount) = balancing_entry(remainder);
            if let Some(split) = self.splits.iter_mut().find(|split| split.id() == id) {
                split.set_movement(direction, amount);
            }
        }

        Ok(())
    }
}

/// Returns the split that cancels a positive or negative remainder.
fn balancing_entry(remainder: Money) -> (Direction, Money) {
    if remainder.is_positive() {
        (Direction::Credit, remainder)
    } else {
        (Direction::Debit, remainder.abs())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eur() -> Currency {
        Currency::new("EUR").unwrap()
    }

    fn split(account_id: Option<AccountId>, direction: Direction, cents: i64) -> Split {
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

    fn pending_split(transaction: &Transaction) -> &Split {
        transaction
            .splits()
            .iter()
            .find(|split| split.is_pending())
            .unwrap()
    }

    #[test]
    fn creates_balanced_transaction_without_pending_splits() {
        let id = TransactionId::new();
        let date = Date::new(2026, 12, 19).unwrap();
        let description = TransactionDescription::new("Groceries").unwrap();
        let splits = vec![
            split(Some(AccountId::new()), Direction::Debit, 1000),
            split(Some(AccountId::new()), Direction::Credit, 1000),
        ];

        let transaction = Transaction::new(id, date, description.clone(), splits, eur()).unwrap();

        assert_eq!(transaction.id(), id);
        assert_eq!(transaction.date(), date);
        assert_eq!(transaction.description(), &description);
        assert_eq!(transaction.splits().len(), 2);
        assert!(!transaction.has_pending_splits());
    }

    #[test]
    fn adds_a_pending_credit_when_debits_exceed_credits() {
        let transaction = transaction(vec![split(Some(AccountId::new()), Direction::Debit, 1000)]);

        let pending = pending_split(&transaction);
        assert_eq!(pending.direction(), Direction::Credit);
        assert_eq!(pending.amount(), Money::from_cents(1000));
        assert_eq!(pending.currency(), &eur());
        assert_eq!(transaction.splits().len(), 2);
    }

    #[test]
    fn adds_a_pending_debit_when_credits_exceed_debits() {
        let transaction = transaction(vec![split(Some(AccountId::new()), Direction::Credit, 1000)]);

        let pending = pending_split(&transaction);
        assert_eq!(pending.direction(), Direction::Debit);
        assert_eq!(pending.amount(), Money::from_cents(1000));
    }

    #[test]
    fn accepts_an_existing_pending_split_that_matches_the_remainder() {
        let transaction = transaction(vec![
            split(Some(AccountId::new()), Direction::Debit, 1000),
            split(None, Direction::Credit, 1000),
        ]);

        assert_eq!(transaction.splits().len(), 2);
        assert_eq!(
            pending_split(&transaction).amount(),
            Money::from_cents(1000)
        );
    }

    #[test]
    fn rejects_a_pending_split_that_does_not_balance_the_transaction() {
        let err = Transaction::new(
            TransactionId::new(),
            Date::new(2026, 12, 19).unwrap(),
            TransactionDescription::new("Groceries").unwrap(),
            vec![
                split(Some(AccountId::new()), Direction::Debit, 1000),
                split(None, Direction::Credit, 900),
            ],
            eur(),
        )
        .unwrap_err();

        assert_eq!(
            err,
            TransactionError::Unbalanced {
                debits: Money::from_cents(1000),
                credits: Money::ZERO,
            }
        );
    }

    #[test]
    fn rejects_a_pending_split_when_assigned_splits_already_balance() {
        let err = Transaction::new(
            TransactionId::new(),
            Date::new(2026, 12, 19).unwrap(),
            TransactionDescription::new("Groceries").unwrap(),
            vec![
                split(Some(AccountId::new()), Direction::Debit, 1000),
                split(Some(AccountId::new()), Direction::Credit, 1000),
                split(None, Direction::Credit, 1),
            ],
            eur(),
        )
        .unwrap_err();

        assert_eq!(
            err,
            TransactionError::Unbalanced {
                debits: Money::from_cents(1000),
                credits: Money::from_cents(1000),
            }
        );
    }

    #[test]
    fn rejects_a_pending_split_with_the_wrong_direction() {
        let err = Transaction::new(
            TransactionId::new(),
            Date::new(2026, 12, 19).unwrap(),
            TransactionDescription::new("Groceries").unwrap(),
            vec![
                split(Some(AccountId::new()), Direction::Debit, 1000),
                split(None, Direction::Debit, 1000),
            ],
            eur(),
        )
        .unwrap_err();

        assert_eq!(
            err,
            TransactionError::Unbalanced {
                debits: Money::from_cents(1000),
                credits: Money::ZERO,
            }
        );
    }

    #[test]
    fn rejects_more_than_one_pending_split() {
        let err = Transaction::new(
            TransactionId::new(),
            Date::new(2026, 12, 19).unwrap(),
            TransactionDescription::new("Groceries").unwrap(),
            vec![
                split(Some(AccountId::new()), Direction::Debit, 1000),
                split(None, Direction::Credit, 500),
                split(None, Direction::Credit, 500),
            ],
            eur(),
        )
        .unwrap_err();

        assert_eq!(err, TransactionError::MultiplePendingSplits);
    }

    #[test]
    fn rejects_currency_mismatch() {
        let usd_split = Split::new(
            SplitId::new(),
            Some(AccountId::new()),
            Currency::new("USD").unwrap(),
            Direction::Debit,
            Money::from_cents(1000),
        )
        .unwrap();
        let err = Transaction::new(
            TransactionId::new(),
            Date::new(2026, 12, 19).unwrap(),
            TransactionDescription::new("Groceries").unwrap(),
            vec![usd_split, split(None, Direction::Credit, 1000)],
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
            Some(AccountId::new()),
            eur(),
            Direction::Debit,
            Money::from_cents(1000),
        )
        .unwrap();
        let second = Split::new(
            id,
            Some(AccountId::new()),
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
    fn rejects_transactions_with_fewer_than_two_splits() {
        let description = || TransactionDescription::new("Groceries").unwrap();
        let date = Date::new(2026, 12, 19).unwrap();

        assert_eq!(
            Transaction::new(TransactionId::new(), date, description(), vec![], eur(),)
                .unwrap_err(),
            TransactionError::NotEnoughSplits { actual: 0 }
        );
        assert_eq!(
            Transaction::new(
                TransactionId::new(),
                date,
                description(),
                vec![split(None, Direction::Debit, 1000)],
                eur(),
            )
            .unwrap_err(),
            TransactionError::NotEnoughSplits { actual: 1 }
        );
    }

    #[test]
    fn reports_overflow_when_totals_cannot_be_added() {
        let err = Transaction::new(
            TransactionId::new(),
            Date::new(2026, 12, 19).unwrap(),
            TransactionDescription::new("Groceries").unwrap(),
            vec![
                split(Some(AccountId::new()), Direction::Debit, i64::MAX),
                split(Some(AccountId::new()), Direction::Debit, 1),
            ],
            eur(),
        )
        .unwrap_err();

        assert_eq!(err, TransactionError::Overflow);
    }

    #[test]
    fn sets_and_clears_split_accounts() {
        let mut transaction =
            transaction(vec![split(Some(AccountId::new()), Direction::Debit, 1000)]);
        let pending_id = pending_split(&transaction).id();
        let assigned_id = transaction.splits()[0].id();
        let new_account = AccountId::new();

        transaction
            .set_account(pending_id, Some(new_account))
            .unwrap();
        assert!(!transaction.has_pending_splits());
        assert_eq!(
            transaction
                .splits()
                .iter()
                .find(|split| split.id() == pending_id)
                .unwrap()
                .account_id(),
            Some(new_account)
        );

        let replacement = AccountId::new();
        transaction
            .set_account(assigned_id, Some(replacement))
            .unwrap();
        assert_eq!(transaction.splits()[0].account_id(), Some(replacement));

        transaction.set_account(assigned_id, None).unwrap();
        assert!(transaction.has_pending_splits());
        assert_eq!(transaction.splits()[0].account_id(), None);
    }

    #[test]
    fn rejects_setting_an_unknown_split() {
        let mut transaction = transaction(vec![
            split(Some(AccountId::new()), Direction::Debit, 1000),
            split(Some(AccountId::new()), Direction::Credit, 1000),
        ]);

        assert_eq!(
            transaction
                .set_account(SplitId::new(), Some(AccountId::new()))
                .unwrap_err(),
            TransactionError::SplitNotFound
        );
    }

    #[test]
    fn merges_a_cleared_split_into_the_existing_pending_split() {
        let cleared = split(Some(AccountId::new()), Direction::Credit, 6000);
        let cleared_id = cleared.id();
        let pending = split(None, Direction::Credit, 4000);
        let pending_id = pending.id();
        let mut transaction = transaction(vec![
            split(Some(AccountId::new()), Direction::Debit, 10000),
            cleared,
            pending,
        ]);

        transaction.set_account(cleared_id, None).unwrap();

        assert_eq!(transaction.splits().len(), 2);
        assert!(
            transaction
                .splits()
                .iter()
                .all(|split| split.id() != cleared_id)
        );
        let pending = transaction
            .splits()
            .iter()
            .find(|split| split.id() == pending_id)
            .unwrap();
        assert_eq!(pending.direction(), Direction::Credit);
        assert_eq!(pending.amount(), Money::from_cents(10000));
    }

    #[test]
    fn reduces_the_pending_split_when_an_assigned_split_is_added() {
        let mut transaction =
            transaction(vec![split(Some(AccountId::new()), Direction::Debit, 10000)]);
        let pending_id = pending_split(&transaction).id();

        transaction
            .add_split(AccountId::new(), Direction::Credit, Money::from_cents(4000))
            .unwrap();

        assert_eq!(transaction.splits().len(), 3);
        let pending = transaction
            .splits()
            .iter()
            .find(|split| split.id() == pending_id)
            .unwrap();
        assert_eq!(pending.direction(), Direction::Credit);
        assert_eq!(pending.amount(), Money::from_cents(6000));
    }

    #[test]
    fn recalculates_the_pending_split_after_an_amount_change() {
        let mut transaction =
            transaction(vec![split(Some(AccountId::new()), Direction::Debit, 10000)]);
        let assigned_id = transaction.splits()[0].id();
        let pending_id = pending_split(&transaction).id();

        transaction
            .update_split(assigned_id, Direction::Debit, Money::from_cents(8000))
            .unwrap();

        let pending = transaction
            .splits()
            .iter()
            .find(|split| split.id() == pending_id)
            .unwrap();
        assert_eq!(pending.direction(), Direction::Credit);
        assert_eq!(pending.amount(), Money::from_cents(8000));
    }

    #[test]
    fn rejects_invalid_split_amounts_without_changing_the_transaction() {
        let mut transaction = transaction(vec![
            split(Some(AccountId::new()), Direction::Debit, 1000),
            split(Some(AccountId::new()), Direction::Credit, 1000),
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
    fn rejects_clearing_the_only_assigned_split_without_changing_the_transaction() {
        let mut transaction =
            transaction(vec![split(Some(AccountId::new()), Direction::Debit, 1000)]);
        let assigned_id = transaction.splits()[0].id();
        let before = transaction.clone();

        assert_eq!(
            transaction.set_account(assigned_id, None).unwrap_err(),
            TransactionError::NotEnoughSplits { actual: 0 }
        );
        assert_eq!(transaction, before);
    }
}
