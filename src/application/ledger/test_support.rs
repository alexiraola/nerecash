use crate::application::ledger::{Ledger, SplitInput};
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
    fn book(&self) -> Option<&Book> {
        self.book.as_ref()
    }

    fn save_book(&mut self, book: Book) {
        self.book = Some(book);
    }

    fn accounts(&self) -> &[Account] {
        &self.accounts
    }

    fn find_account_by_name(&self, name: &str) -> Option<&Account> {
        self.accounts.iter().find(|a| a.name().value() == name)
    }

    fn save_account(&mut self, account: Account) {
        self.accounts.push(account);
    }

    fn transactions(&self) -> &[Transaction] {
        &self.transactions
    }

    fn find_transaction_by_split(&self, split_id: SplitId) -> Option<&Transaction> {
        self.transactions
            .iter()
            .find(|tx| tx.splits().iter().any(|split| split.id() == split_id))
    }

    fn save_transaction(&mut self, transaction: Transaction) {
        self.transactions.push(transaction);
    }

    fn replace_transaction(&mut self, transaction: Transaction) {
        if let Some(existing) = self
            .transactions
            .iter_mut()
            .find(|existing| existing.id() == transaction.id())
        {
            *existing = transaction;
        }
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
        .create_account(AccountName::new("Checking").unwrap(), AccountType::Asset)
        .unwrap();
    ledger
        .create_account(AccountName::new("Groceries").unwrap(), AccountType::Expense)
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
