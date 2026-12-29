//! Write use cases of the ledger context.

use crate::application::ledger::{ApplicationError, Ledger, is_pending_account_name};
use crate::application::ports::LedgerRepository;
use crate::domain::account::account::Account;
use crate::domain::account::account_code::AccountCode;
use crate::domain::account::account_description::AccountDescription;
use crate::domain::account::account_id::AccountId;
use crate::domain::account::account_name::AccountName;
use crate::domain::account::account_type::AccountType;
use crate::domain::book::book::Book;
use crate::domain::book::book_id::BookId;
use crate::domain::book::book_name::BookName;
use crate::domain::currency::Currency;
use crate::domain::date::Date;
use crate::domain::money::Money;
use crate::domain::timestamp::Timestamp;
use crate::domain::transaction::direction::Direction;
use crate::domain::transaction::split::Split;
use crate::domain::transaction::split_id::SplitId;
use crate::domain::transaction::transaction::Transaction;
use crate::domain::transaction::transaction::TransactionError;
use crate::domain::transaction::transaction_description::TransactionDescription;
use crate::domain::transaction::transaction_id::TransactionId;

/// One requested split before account names are resolved to identifiers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitInput {
    pub account_name: AccountName,
    pub direction: Direction,
    pub amount: Money,
}

/// Input for creating an account in the book.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewAccount {
    pub code: Option<AccountCode>,
    pub name: AccountName,
    pub description: Option<AccountDescription>,
    pub parent: Option<AccountId>,
    pub account_type: AccountType,
}

impl<'a, R: LedgerRepository> Ledger<'a, R> {
    /// Creates the book of the ledger with its base currency.
    pub fn create_book(
        &mut self,
        name: BookName,
        base_currency: Currency,
    ) -> Result<Book, ApplicationError> {
        if self.repository.book()?.is_some() {
            return Err(ApplicationError::BookAlreadyExists);
        }

        let book = Book::new(BookId::new(), name, base_currency, Timestamp::now());
        self.repository.save_book(book.clone())?;
        Ok(book)
    }

    /// Adds an account to the book.
    pub fn create_account(&mut self, input: NewAccount) -> Result<Account, ApplicationError> {
        if self.repository.book()?.is_none() {
            return Err(ApplicationError::NoBook);
        }
        if is_pending_account_name(input.name.value()) {
            return Err(ApplicationError::ReservedAccountName(input.name));
        }
        if self
            .repository
            .find_account_by_name(input.name.value())?
            .is_some()
        {
            return Err(ApplicationError::DuplicateAccountName(input.name));
        }
        if let Some(parent) = input.parent {
            let exists = self
                .repository
                .accounts()?
                .into_iter()
                .any(|account| account.id() == parent);
            if !exists {
                return Err(ApplicationError::AccountNotFound);
            }
        }

        let account = Account::new(
            AccountId::new(),
            input.code,
            input.name,
            input.description,
            input.parent,
            input.account_type,
            Timestamp::now(),
        );
        self.repository.save_account(account.clone())?;
        Ok(account)
    }

    /// Records a transaction, resolving split account names and deriving its
    /// imbalance from the assigned splits.
    pub fn add_transaction(
        &mut self,
        date: Date,
        description: TransactionDescription,
        splits: Vec<SplitInput>,
    ) -> Result<Transaction, ApplicationError> {
        if self.repository.book()?.is_none() {
            return Err(ApplicationError::NoBook);
        }
        if splits.is_empty() {
            return Err(TransactionError::NotEnoughSplits { actual: 0 }.into());
        }

        let mut domain_splits = Vec::with_capacity(splits.len());
        for input in splits {
            let account = self
                .repository
                .find_account_by_name(input.account_name.value())?
                .ok_or_else(|| ApplicationError::UnknownAccount(input.account_name.clone()))?;
            let split = Split::new(SplitId::new(), account.id(), input.direction, input.amount)
                .map_err(TransactionError::InvalidSplit)?;
            domain_splits.push(split);
        }

        let transaction = Transaction::new(TransactionId::new(), date, description, domain_splits)?;
        self.repository.save_transaction(transaction.clone())?;
        Ok(transaction)
    }

    /// Changes the direction and amount of a split, recalculating the
    /// transaction's imbalance.
    pub fn update_split(
        &mut self,
        split_id: SplitId,
        direction: Direction,
        amount: Money,
    ) -> Result<Transaction, ApplicationError> {
        let mut transaction = self
            .repository
            .find_transaction_by_split(split_id)?
            .ok_or(ApplicationError::SplitNotFound)?;

        match transaction.update_split(split_id, direction, amount) {
            Ok(()) => {}
            Err(TransactionError::SplitNotFound) => return Err(ApplicationError::SplitNotFound),
            Err(err) => return Err(err.into()),
        }

        self.repository.replace_transaction(transaction.clone())?;
        Ok(transaction)
    }

    /// Changes the account of a split, recalculating the transaction's
    /// imbalance when needed.
    pub fn set_split_account(
        &mut self,
        split_id: SplitId,
        account_name: &AccountName,
    ) -> Result<Transaction, ApplicationError> {
        let account = self
            .repository
            .find_account_by_name(account_name.value())?
            .ok_or_else(|| ApplicationError::UnknownAccount(account_name.clone()))?;

        let mut transaction = self
            .repository
            .find_transaction_by_split(split_id)?
            .ok_or(ApplicationError::SplitNotFound)?;

        match transaction.set_account(split_id, account.id()) {
            Ok(()) => {}
            Err(TransactionError::SplitNotFound) => return Err(ApplicationError::SplitNotFound),
            Err(err) => return Err(err.into()),
        }

        self.repository.replace_transaction(transaction.clone())?;
        Ok(transaction)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::ledger::test_support::{ledger, split};
    use crate::domain::transaction::imbalance::Imbalance;

    #[test]
    fn rejects_duplicate_book() {
        let mut repository = crate::application::ledger::test_support::TestRepository::default();
        let mut ledger = ledger(&mut repository);

        assert_eq!(
            ledger.create_book(
                BookName::new("Other").unwrap(),
                Currency::new("USD").unwrap()
            ),
            Err(ApplicationError::BookAlreadyExists)
        );
    }

    fn account_input(name: &str, account_type: AccountType) -> super::NewAccount {
        super::NewAccount {
            code: None,
            name: AccountName::new(name).unwrap(),
            description: None,
            parent: None,
            account_type,
        }
    }

    #[test]
    fn rejects_duplicate_and_reserved_account_names() {
        let mut repository = crate::application::ledger::test_support::TestRepository::default();
        let mut ledger = ledger(&mut repository);

        assert_eq!(
            ledger.create_account(account_input("Checking", AccountType::Asset)),
            Err(ApplicationError::DuplicateAccountName(
                AccountName::new("Checking").unwrap()
            ))
        );
        assert_eq!(
            ledger.create_account(account_input("pending", AccountType::Asset)),
            Err(ApplicationError::ReservedAccountName(
                AccountName::new("pending").unwrap()
            ))
        );
        assert!(
            ledger
                .accounts()
                .unwrap()
                .iter()
                .all(|a| a.name().value() != "pending")
        );
    }

    #[test]
    fn creates_account_with_optional_fields_and_parent() {
        let mut repository = crate::application::ledger::test_support::TestRepository::default();
        let mut ledger = ledger(&mut repository);
        let parent = ledger
            .accounts()
            .unwrap()
            .into_iter()
            .find(|a| a.name().value() == "Checking")
            .unwrap();

        let account = ledger
            .create_account(super::NewAccount {
                code: Some(crate::domain::account::account_code::AccountCode::new("1.1").unwrap()),
                name: AccountName::new("Wallet").unwrap(),
                description: Some(
                    crate::domain::account::account_description::AccountDescription::new(
                        "Cash in wallet",
                    )
                    .unwrap(),
                ),
                parent: Some(parent.id()),
                account_type: AccountType::Asset,
            })
            .unwrap();

        assert_eq!(account.code().unwrap().value(), "1.1");
        assert_eq!(account.description().unwrap().value(), "Cash in wallet");
        assert_eq!(account.parent(), Some(parent.id()));
    }

    #[test]
    fn rejects_unknown_parent_account() {
        let mut repository = crate::application::ledger::test_support::TestRepository::default();
        let mut ledger = ledger(&mut repository);

        assert_eq!(
            ledger.create_account(super::NewAccount {
                code: None,
                name: AccountName::new("Wallet").unwrap(),
                description: None,
                parent: Some(AccountId::new()),
                account_type: AccountType::Asset,
            }),
            Err(ApplicationError::AccountNotFound)
        );
    }

    #[test]
    fn requires_a_book_before_creating_accounts_or_transactions() {
        let mut repository = crate::application::ledger::test_support::TestRepository::default();
        let mut ledger = Ledger::new(&mut repository);

        assert_eq!(
            ledger.create_account(account_input("Checking", AccountType::Asset)),
            Err(ApplicationError::NoBook)
        );
        assert_eq!(
            ledger.add_transaction(
                Date::new(2026, 12, 20).unwrap(),
                TransactionDescription::new("Coffee").unwrap(),
                vec![split("Checking", Direction::Debit, 100)],
            ),
            Err(ApplicationError::NoBook)
        );
    }

    #[test]
    fn resolves_account_names_and_derives_imbalance() {
        let mut repository = crate::application::ledger::test_support::TestRepository::default();
        let mut ledger = ledger(&mut repository);

        let transaction = ledger
            .add_transaction(
                Date::new(2026, 12, 20).unwrap(),
                TransactionDescription::new("Coffee").unwrap(),
                vec![split("Groceries", Direction::Debit, 350)],
            )
            .unwrap();

        assert_eq!(
            ledger.account_name(transaction.splits()[0].account_id()),
            Ok(Some("Groceries".to_string()))
        );
        assert_eq!(
            transaction.imbalance(),
            Some(&Imbalance::new(Direction::Credit, Money::from_cents(350)))
        );
        assert_eq!(ledger.transactions().unwrap().len(), 1);
    }

    #[test]
    fn rejects_unknown_account_and_invalid_amounts() {
        let mut repository = crate::application::ledger::test_support::TestRepository::default();
        let mut ledger = ledger(&mut repository);

        assert_eq!(
            ledger.add_transaction(
                Date::new(2026, 12, 20).unwrap(),
                TransactionDescription::new("Coffee").unwrap(),
                vec![split("Missing", Direction::Debit, 350)],
            ),
            Err(ApplicationError::UnknownAccount(
                AccountName::new("Missing").unwrap()
            ))
        );
        assert_eq!(
            ledger.add_transaction(
                Date::new(2026, 12, 20).unwrap(),
                TransactionDescription::new("Coffee").unwrap(),
                vec![
                    split("Checking", Direction::Debit, 350),
                    SplitInput {
                        account_name: AccountName::new("Groceries").unwrap(),
                        direction: Direction::Credit,
                        amount: Money::ZERO,
                    },
                ],
            ),
            Err(ApplicationError::Transaction(
                TransactionError::InvalidSplit(
                    crate::domain::transaction::split::SplitError::NonPositiveAmount
                )
            ))
        );
        assert!(ledger.transactions().unwrap().is_empty());
    }

    #[test]
    fn updates_split_movement_and_recalculates_imbalance() {
        let mut repository = crate::application::ledger::test_support::TestRepository::default();
        let mut ledger = ledger(&mut repository);
        let transaction = ledger
            .add_transaction(
                Date::new(2026, 12, 20).unwrap(),
                TransactionDescription::new("Coffee").unwrap(),
                vec![split("Groceries", Direction::Debit, 350)],
            )
            .unwrap();
        let split_id = transaction.splits()[0].id();

        let updated = ledger
            .update_split(split_id, Direction::Debit, Money::from_cents(500))
            .unwrap();

        assert_eq!(updated.id(), transaction.id());
        assert_eq!(
            updated.imbalance(),
            Some(&Imbalance::new(Direction::Credit, Money::from_cents(500)))
        );
        assert_eq!(ledger.transactions().unwrap().len(), 1);
    }

    #[test]
    fn changes_split_account_and_rejects_unknown_ids_or_accounts() {
        let mut repository = crate::application::ledger::test_support::TestRepository::default();
        let mut ledger = ledger(&mut repository);
        let transaction = ledger
            .add_transaction(
                Date::new(2026, 12, 20).unwrap(),
                TransactionDescription::new("Coffee").unwrap(),
                vec![split("Groceries", Direction::Debit, 350)],
            )
            .unwrap();
        let split_id = transaction.splits()[0].id();

        assert_eq!(
            ledger.update_split(SplitId::new(), Direction::Debit, Money::from_cents(100)),
            Err(ApplicationError::SplitNotFound)
        );
        assert_eq!(
            ledger.set_split_account(split_id, &AccountName::new("Missing").unwrap()),
            Err(ApplicationError::UnknownAccount(
                AccountName::new("Missing").unwrap()
            ))
        );

        let updated = ledger
            .set_split_account(split_id, &AccountName::new("Checking").unwrap())
            .unwrap();
        assert_eq!(
            ledger.account_name(updated.splits()[0].account_id()),
            Ok(Some("Checking".to_string()))
        );
        assert!(
            ledger
                .account_statement(&AccountName::new("Groceries").unwrap())
                .unwrap()
                .entries
                .is_empty()
        );
    }
}
