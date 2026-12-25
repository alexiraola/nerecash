use crate::application::RepositoryError;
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
            .find(|account| account.name().value() == name)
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
            .find(|transaction| {
                transaction
                    .splits()
                    .iter()
                    .any(|split| split.id() == split_id)
            })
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
