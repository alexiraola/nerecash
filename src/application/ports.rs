use crate::domain::account::account::Account;
use crate::domain::book::book::Book;
use crate::domain::transaction::split_id::SplitId;
use crate::domain::transaction::transaction::Transaction;

/// Persistence boundary for a book, its accounts and its transactions.
///
/// The trait is owned by the application and expressed only in domain types so
/// use cases stay independent of any storage technology. Implementations live
/// in `infrastructure`.
pub trait LedgerRepository {
    /// Returns the book, if one has been created.
    fn book(&self) -> Option<&Book>;

    /// Stores the book of the ledger.
    fn save_book(&mut self, book: Book);

    /// Returns all accounts of the book.
    fn accounts(&self) -> &[Account];

    /// Finds an account by its exact name.
    fn find_account_by_name(&self, name: &str) -> Option<&Account>;

    /// Stores a new account.
    fn save_account(&mut self, account: Account);

    /// Returns all transactions of the book.
    fn transactions(&self) -> &[Transaction];

    /// Finds the transaction that contains the given split identifier.
    fn find_transaction_by_split(&self, split_id: SplitId) -> Option<&Transaction>;

    /// Stores a new transaction.
    fn save_transaction(&mut self, transaction: Transaction);

    /// Replaces an existing transaction with the same identifier.
    fn replace_transaction(&mut self, transaction: Transaction);
}
