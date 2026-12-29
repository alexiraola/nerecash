use crate::application::RepositoryError;
use crate::application::ledger::{Ledger, NewAccount, SplitInput};
use crate::application::ports::LedgerRepository;
use crate::domain::account::account::Account;
use crate::domain::account::account_name::AccountName;
use crate::domain::account::account_type::AccountType;
use crate::domain::book::book::Book;
use crate::domain::book::book_name::BookName;
use crate::domain::currency::Currency;
use crate::domain::money::Money;
use crate::domain::transaction::direction::Direction;
use crate::domain::transaction::split_id::SplitId;
use crate::domain::transaction::transaction::Transaction;

#[derive(Default)]
pub(crate) struct TestRepository {
    book: Option<Book>,
    accounts: Vec<Account>,
    transactions: Vec<Transaction>,
}

impl LedgerRepository for TestRepository {
    fn book(&self) -> Result<Option<Book>, RepositoryError> {
        Ok(self.book.clone())
    }

    fn save_book(&mut self, book: Book) -> Result<(), RepositoryError> {
        self.book = Some(book);
        Ok(())
    }

    fn accounts(&self) -> Result<Vec<Account>, RepositoryError> {
        Ok(self.accounts.clone())
    }

    fn find_account_by_name(&self, name: &str) -> Result<Option<Account>, RepositoryError> {
        Ok(self
            .accounts
            .iter()
            .find(|a| a.name().value() == name)
            .cloned())
    }

    fn save_account(&mut self, account: Account) -> Result<(), RepositoryError> {
        self.accounts.push(account);
        Ok(())
    }

    fn transactions(&self) -> Result<Vec<Transaction>, RepositoryError> {
        Ok(self.transactions.clone())
    }

    fn find_transaction_by_split(
        &self,
        split_id: SplitId,
    ) -> Result<Option<Transaction>, RepositoryError> {
        Ok(self
            .transactions
            .iter()
            .find(|tx| tx.splits().iter().any(|split| split.id() == split_id))
            .cloned())
    }

    fn save_transaction(&mut self, transaction: Transaction) -> Result<(), RepositoryError> {
        self.transactions.push(transaction);
        Ok(())
    }

    fn replace_transaction(&mut self, transaction: Transaction) -> Result<(), RepositoryError> {
        if let Some(existing) = self
            .transactions
            .iter_mut()
            .find(|existing| existing.id() == transaction.id())
        {
            *existing = transaction;
        }
        Ok(())
    }
}

pub(crate) fn ledger(repository: &mut TestRepository) -> Ledger<'_, TestRepository> {
    let mut ledger = Ledger::new(repository);
    ledger
        .create_book(
            BookName::new("Personal").unwrap(),
            Currency::new("EUR").unwrap(),
        )
        .unwrap();
    ledger
        .create_account(NewAccount {
            code: None,
            name: AccountName::new("Checking").unwrap(),
            description: None,
            parent: None,
            account_type: AccountType::Asset,
        })
        .unwrap();
    ledger
        .create_account(NewAccount {
            code: None,
            name: AccountName::new("Groceries").unwrap(),
            description: None,
            parent: None,
            account_type: AccountType::Expense,
        })
        .unwrap();
    ledger
}

pub(crate) fn split(name: &str, direction: Direction, cents: i64) -> SplitInput {
    SplitInput {
        account_name: AccountName::new(name).unwrap(),
        direction,
        amount: Money::from_cents(cents),
    }
}
