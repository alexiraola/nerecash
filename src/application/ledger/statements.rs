//! Read use cases (statements and derived views) of the ledger context.

use crate::application::ledger::{ApplicationError, Ledger};
use crate::application::ports::LedgerRepository;
use crate::domain::account::account::Account;
use crate::domain::account::account_name::AccountName;
use crate::domain::account::account_type::AccountType;
use crate::domain::currency::Currency;
use crate::domain::date::Date;
use crate::domain::money::Money;
use crate::domain::transaction::direction::Direction;
use crate::domain::transaction::split_id::SplitId;
use crate::domain::transaction::transaction::Transaction;
use crate::domain::transaction::transaction_description::TransactionDescription;
use crate::domain::transaction::transaction_id::TransactionId;

/// The other side of a transaction as seen from an account statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransactionDestination {
    /// One other account is involved.
    Account(AccountName),
    /// More than two assigned splits; use the transaction detail view.
    Multiple,
    /// The derived pending imbalance, held by the virtual `Pending` account.
    Pending,
}

/// Account named by a split in a transaction detail view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SplitAccount {
    /// A real account of the book.
    Account(AccountName),
    /// The derived pending imbalance, held by the virtual `Pending` account.
    Pending,
}

/// One transaction of an account's ledger (asiento), with its net movement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountEntry {
    pub transaction_id: TransactionId,
    pub date: Date,
    pub description: TransactionDescription,
    pub destination: TransactionDestination,
    pub direction: Direction,
    pub amount: Money,
    /// Running balance after this transaction, in the book's base currency.
    pub balance: Money,
}

/// An account's ledger in the book's base currency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountStatement {
    pub account_name: AccountName,
    pub account_type: AccountType,
    pub base_currency: Currency,
    pub entries: Vec<AccountEntry>,
}

/// One derived pending imbalance in the virtual `Pending` account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingEntry {
    pub transaction_id: TransactionId,
    pub date: Date,
    pub description: TransactionDescription,
    pub direction: Direction,
    pub amount: Money,
    /// Running balance of the virtual account (debits minus credits).
    pub balance: Money,
}

/// Ledger of all derived pending imbalances in the book's base currency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingStatement {
    pub base_currency: Currency,
    pub entries: Vec<PendingEntry>,
}

/// One split of a transaction, including the derived pending imbalance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransactionSplitView {
    /// `None` for the derived pending imbalance, which has no identifier.
    pub split_id: Option<SplitId>,
    pub account: SplitAccount,
    pub direction: Direction,
    pub amount: Money,
}

/// All splits of one transaction in the book's base currency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransactionStatement {
    pub transaction_id: TransactionId,
    pub date: Date,
    pub description: TransactionDescription,
    pub base_currency: Currency,
    pub splits: Vec<TransactionSplitView>,
}

/// An account with its net balance in the book's base currency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountBalance {
    pub account: Account,
    /// Net balance computed as debits minus credits.
    pub balance: Money,
}

impl<'a, R: LedgerRepository> Ledger<'a, R> {
    /// Returns every account with its net balance (debits minus credits) in the
    /// book's base currency.
    pub fn account_balances(&self) -> Result<Vec<AccountBalance>, ApplicationError> {
        if self.repository.book()?.is_none() {
            return Err(ApplicationError::NoBook);
        }
        let accounts = self.repository.accounts()?;
        let transactions = self.repository.transactions()?;

        let mut result = Vec::with_capacity(accounts.len());
        for account in accounts {
            let mut balance = Money::ZERO;
            for transaction in &transactions {
                for split in transaction
                    .splits()
                    .iter()
                    .filter(|split| split.account_id() == account.id())
                {
                    let signed = match split.direction() {
                        Direction::Debit => split.amount(),
                        Direction::Credit => -split.amount(),
                    };
                    balance = balance
                        .checked_add(signed)
                        .map_err(|_| ApplicationError::BalanceOverflow)?;
                }
            }
            result.push(AccountBalance { account, balance });
        }

        Ok(result)
    }

    /// Returns the ledger of one account, with one row per transaction and a
    /// running balance computed as debits minus credits in the book's base
    /// currency.
    ///
    /// All assigned splits of the account in a transaction are aggregated into
    /// one net movement. Derived pending imbalances are excluded here; they
    /// belong to the virtual `Pending` account returned by
    /// [`Ledger::pending_statement`].
    pub fn account_statement(
        &self,
        name: &AccountName,
    ) -> Result<AccountStatement, ApplicationError> {
        let book = self.repository.book()?.ok_or(ApplicationError::NoBook)?;
        let account = self
            .repository
            .find_account_by_name(name.value())?
            .ok_or_else(|| ApplicationError::UnknownAccount(name.clone()))?;
        let accounts = self.repository.accounts()?;

        let mut balance = Money::ZERO;
        let mut entries = Vec::new();

        for transaction in self.repository.transactions()? {
            let mut debits = Money::ZERO;
            let mut credits = Money::ZERO;
            for split in transaction
                .splits()
                .iter()
                .filter(|split| split.account_id() == account.id())
            {
                match split.direction() {
                    Direction::Debit => {
                        debits = debits
                            .checked_add(split.amount())
                            .map_err(|_| ApplicationError::BalanceOverflow)?
                    }
                    Direction::Credit => {
                        credits = credits
                            .checked_add(split.amount())
                            .map_err(|_| ApplicationError::BalanceOverflow)?
                    }
                }
            }
            if debits.is_zero() && credits.is_zero() {
                continue;
            }

            let net = debits
                .checked_sub(credits)
                .map_err(|_| ApplicationError::BalanceOverflow)?;
            balance = balance
                .checked_add(net)
                .map_err(|_| ApplicationError::BalanceOverflow)?;

            let (direction, amount) = if net.is_negative() {
                (Direction::Credit, net.abs())
            } else {
                (Direction::Debit, net)
            };
            entries.push(AccountEntry {
                transaction_id: transaction.id(),
                date: transaction.date(),
                description: transaction.description().clone(),
                destination: destination_for(&transaction, &account, &accounts)?,
                direction,
                amount,
                balance,
            });
        }

        Ok(AccountStatement {
            account_name: account.name().clone(),
            account_type: account.account_type(),
            base_currency: book.base_currency().clone(),
            entries,
        })
    }

    /// Returns the virtual `Pending` account's ledger: every derived imbalance
    /// of the book, with a running balance of debits minus credits.
    pub fn pending_statement(&self) -> Result<PendingStatement, ApplicationError> {
        let book = self.repository.book()?.ok_or(ApplicationError::NoBook)?;
        let mut balance = Money::ZERO;
        let mut entries = Vec::new();

        for transaction in self.repository.pending_transactions()? {
            let Some(imbalance) = transaction.imbalance() else {
                continue;
            };
            let net = match imbalance.direction() {
                Direction::Debit => imbalance.amount(),
                Direction::Credit => -imbalance.amount(),
            };
            balance = balance
                .checked_add(net)
                .map_err(|_| ApplicationError::BalanceOverflow)?;
            entries.push(PendingEntry {
                transaction_id: transaction.id(),
                date: transaction.date(),
                description: transaction.description().clone(),
                direction: imbalance.direction(),
                amount: imbalance.amount(),
                balance,
            });
        }

        Ok(PendingStatement {
            base_currency: book.base_currency().clone(),
            entries,
        })
    }

    /// Returns all splits of one transaction, including its derived pending
    /// imbalance when present.
    pub fn transaction_statement(
        &self,
        id: TransactionId,
    ) -> Result<TransactionStatement, ApplicationError> {
        let book = self.repository.book()?.ok_or(ApplicationError::NoBook)?;
        let transaction = self
            .repository
            .transactions()?
            .into_iter()
            .find(|transaction| transaction.id() == id)
            .ok_or(ApplicationError::TransactionNotFound)?;
        let accounts = self.repository.accounts()?;

        let mut splits = Vec::with_capacity(transaction.splits().len() + 1);
        for split in transaction.splits() {
            let account = accounts
                .iter()
                .find(|account| account.id() == split.account_id())
                .ok_or(ApplicationError::AccountNotFound)?;
            splits.push(TransactionSplitView {
                split_id: Some(split.id()),
                account: SplitAccount::Account(account.name().clone()),
                direction: split.direction(),
                amount: split.amount(),
            });
        }
        if let Some(imbalance) = transaction.imbalance() {
            splits.push(TransactionSplitView {
                split_id: None,
                account: SplitAccount::Pending,
                direction: imbalance.direction(),
                amount: imbalance.amount(),
            });
        }

        Ok(TransactionStatement {
            transaction_id: transaction.id(),
            date: transaction.date(),
            description: transaction.description().clone(),
            base_currency: book.base_currency().clone(),
            splits,
        })
    }
}

/// Resolves the destination of a transaction as seen from `account`.
fn destination_for(
    transaction: &Transaction,
    account: &Account,
    accounts: &[Account],
) -> Result<TransactionDestination, ApplicationError> {
    if transaction.splits().len() > 2 {
        return Ok(TransactionDestination::Multiple);
    }

    let other = transaction
        .splits()
        .iter()
        .find(|split| split.account_id() != account.id());
    match other {
        Some(split) => {
            let name = accounts
                .iter()
                .find(|candidate| candidate.id() == split.account_id())
                .ok_or(ApplicationError::AccountNotFound)?;
            Ok(TransactionDestination::Account(name.name().clone()))
        }
        None if transaction.has_imbalance() => Ok(TransactionDestination::Pending),
        None => Ok(TransactionDestination::Account(account.name().clone())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::ledger::test_support::{TestRepository, ledger, split};

    #[test]
    fn builds_one_row_per_transaction_without_imbalance_in_real_accounts() {
        let mut repository = TestRepository::default();
        let mut ledger = ledger(&mut repository);

        let first = ledger
            .add_transaction(
                Date::new(2026, 12, 1).unwrap(),
                TransactionDescription::new("Salary").unwrap(),
                vec![
                    split("Checking", Direction::Debit, 100_000),
                    split("Groceries", Direction::Credit, 100_000),
                ],
            )
            .unwrap();
        let second = ledger
            .add_transaction(
                Date::new(2026, 12, 5).unwrap(),
                TransactionDescription::new("Coffee").unwrap(),
                vec![split("Checking", Direction::Credit, 300)],
            )
            .unwrap();

        let statement = ledger
            .account_statement(&AccountName::new("Checking").unwrap())
            .unwrap();

        assert_eq!(statement.account_type, AccountType::Asset);
        assert_eq!(statement.base_currency, Currency::new("EUR").unwrap());
        assert_eq!(statement.entries.len(), 2);
        assert_eq!(statement.entries[0].transaction_id, first.id());
        assert_eq!(
            statement.entries[0].destination,
            TransactionDestination::Account(AccountName::new("Groceries").unwrap())
        );
        assert_eq!(statement.entries[0].direction, Direction::Debit);
        assert_eq!(statement.entries[0].amount, Money::from_cents(100_000));
        assert_eq!(statement.entries[0].balance, Money::from_cents(100_000));
        assert_eq!(statement.entries[1].transaction_id, second.id());
        assert_eq!(
            statement.entries[1].destination,
            TransactionDestination::Pending
        );
        assert_eq!(statement.entries[1].direction, Direction::Credit);
        assert_eq!(statement.entries[1].amount, Money::from_cents(300));
        assert_eq!(statement.entries[1].balance, Money::from_cents(99_700));
    }

    #[test]
    fn aggregates_multiple_splits_of_the_same_account_into_one_row() {
        let mut repository = TestRepository::default();
        let mut ledger = ledger(&mut repository);

        let transaction = ledger
            .add_transaction(
                Date::new(2026, 12, 6).unwrap(),
                TransactionDescription::new("Shopping").unwrap(),
                vec![
                    split("Checking", Direction::Debit, 1000),
                    split("Groceries", Direction::Debit, 400),
                    split("Checking", Direction::Credit, 1500),
                    split("Groceries", Direction::Credit, 100),
                ],
            )
            .unwrap();

        let statement = ledger
            .account_statement(&AccountName::new("Checking").unwrap())
            .unwrap();
        assert_eq!(statement.entries.len(), 1);
        assert_eq!(statement.entries[0].transaction_id, transaction.id());
        assert_eq!(
            statement.entries[0].destination,
            TransactionDestination::Multiple
        );
        assert_eq!(statement.entries[0].direction, Direction::Credit);
        assert_eq!(statement.entries[0].amount, Money::from_cents(500));
        assert_eq!(statement.entries[0].balance, Money::from_cents(-500));
    }

    #[test]
    fn returns_balances_for_all_accounts() {
        let mut repository = TestRepository::default();
        let mut ledger = ledger(&mut repository);

        ledger
            .add_transaction(
                Date::new(2026, 12, 1).unwrap(),
                TransactionDescription::new("Salary").unwrap(),
                vec![
                    split("Checking", Direction::Debit, 100_000),
                    split("Groceries", Direction::Credit, 100_000),
                ],
            )
            .unwrap();
        ledger
            .add_transaction(
                Date::new(2026, 12, 5).unwrap(),
                TransactionDescription::new("Coffee").unwrap(),
                vec![split("Checking", Direction::Credit, 300)],
            )
            .unwrap();

        let balances = ledger.account_balances().unwrap();
        let checking = balances
            .iter()
            .find(|balance| balance.account.name().value() == "Checking")
            .unwrap();
        let groceries = balances
            .iter()
            .find(|balance| balance.account.name().value() == "Groceries")
            .unwrap();

        assert_eq!(checking.balance, Money::from_cents(99_700));
        assert_eq!(groceries.balance, Money::from_cents(-100_000));
    }

    #[test]
    fn marks_transactions_with_more_than_two_splits_as_multiple() {
        let mut repository = TestRepository::default();
        let mut ledger = ledger(&mut repository);

        ledger
            .add_transaction(
                Date::new(2026, 12, 6).unwrap(),
                TransactionDescription::new("Shared dinner").unwrap(),
                vec![
                    split("Checking", Direction::Credit, 900),
                    split("Groceries", Direction::Debit, 500),
                    split("Groceries", Direction::Debit, 400),
                ],
            )
            .unwrap();

        let statement = ledger
            .account_statement(&AccountName::new("Checking").unwrap())
            .unwrap();
        assert_eq!(statement.entries.len(), 1);
        assert_eq!(
            statement.entries[0].destination,
            TransactionDestination::Multiple
        );
    }

    #[test]
    fn exposes_derived_imbalances_in_the_virtual_pending_account() {
        let mut repository = TestRepository::default();
        let mut ledger = ledger(&mut repository);

        let first = ledger
            .add_transaction(
                Date::new(2026, 12, 5).unwrap(),
                TransactionDescription::new("Coffee").unwrap(),
                vec![split("Groceries", Direction::Debit, 350)],
            )
            .unwrap();
        let second = ledger
            .add_transaction(
                Date::new(2026, 12, 6).unwrap(),
                TransactionDescription::new("Refund").unwrap(),
                vec![split("Checking", Direction::Credit, 100)],
            )
            .unwrap();
        ledger
            .add_transaction(
                Date::new(2026, 12, 7).unwrap(),
                TransactionDescription::new("Balanced").unwrap(),
                vec![
                    split("Checking", Direction::Debit, 100),
                    split("Groceries", Direction::Credit, 100),
                ],
            )
            .unwrap();

        let pending = ledger.pending_statement().unwrap();
        assert_eq!(pending.base_currency, Currency::new("EUR").unwrap());
        assert_eq!(pending.entries.len(), 2);
        assert_eq!(pending.entries[0].transaction_id, first.id());
        assert_eq!(pending.entries[0].direction, Direction::Credit);
        assert_eq!(pending.entries[0].amount, Money::from_cents(350));
        assert_eq!(pending.entries[0].balance, Money::from_cents(-350));
        assert_eq!(pending.entries[1].transaction_id, second.id());
        assert_eq!(pending.entries[1].direction, Direction::Debit);
        assert_eq!(pending.entries[1].amount, Money::from_cents(100));
        assert_eq!(pending.entries[1].balance, Money::from_cents(-250));
    }

    #[test]
    fn builds_a_transaction_detail_with_every_split_and_the_pending_imbalance() {
        let mut repository = TestRepository::default();
        let mut ledger = ledger(&mut repository);

        let transaction = ledger
            .add_transaction(
                Date::new(2026, 12, 6).unwrap(),
                TransactionDescription::new("Coffee").unwrap(),
                vec![
                    split("Checking", Direction::Credit, 500),
                    split("Groceries", Direction::Debit, 350),
                ],
            )
            .unwrap();

        let detail = ledger.transaction_statement(transaction.id()).unwrap();
        assert_eq!(detail.transaction_id, transaction.id());
        assert_eq!(detail.base_currency, Currency::new("EUR").unwrap());
        assert_eq!(detail.splits.len(), 3);
        assert_eq!(
            detail.splits[0].split_id,
            Some(transaction.splits()[0].id())
        );
        assert_eq!(
            detail.splits[0].account,
            SplitAccount::Account(AccountName::new("Checking").unwrap())
        );
        assert_eq!(detail.splits[2].account, SplitAccount::Pending);
        assert_eq!(detail.splits[2].split_id, None);
        assert_eq!(detail.splits[2].direction, Direction::Debit);
        assert_eq!(detail.splits[2].amount, Money::from_cents(150));

        assert_eq!(
            ledger.transaction_statement(TransactionId::new()),
            Err(ApplicationError::TransactionNotFound)
        );
    }

    #[test]
    fn rejects_statement_for_unknown_account() {
        let mut repository = TestRepository::default();
        let ledger = ledger(&mut repository);

        assert_eq!(
            ledger.account_statement(&AccountName::new("Missing").unwrap()),
            Err(ApplicationError::UnknownAccount(
                AccountName::new("Missing").unwrap()
            ))
        );
    }
}
