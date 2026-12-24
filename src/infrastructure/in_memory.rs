use crate::application::ports::LedgerRepository;
use crate::domain::account::account::Account;
use crate::domain::book::book::Book;
use crate::domain::transaction::split_id::SplitId;
use crate::domain::transaction::transaction::Transaction;

/// In-memory implementation of [`LedgerRepository`].
#[derive(Debug, Default)]
pub struct InMemoryLedger {
    book: Option<Book>,
    accounts: Vec<Account>,
    transactions: Vec<Transaction>,
}

impl LedgerRepository for InMemoryLedger {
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
        self.accounts
            .iter()
            .find(|account| account.name().value() == name)
    }

    fn save_account(&mut self, account: Account) {
        self.accounts.push(account);
    }

    fn transactions(&self) -> &[Transaction] {
        &self.transactions
    }

    fn find_transaction_by_split(&self, split_id: SplitId) -> Option<&Transaction> {
        self.transactions.iter().find(|transaction| {
            transaction
                .splits()
                .iter()
                .any(|split| split.id() == split_id)
        })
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
