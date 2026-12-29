//! Use cases of the ledger context, grouped into commands (writes) and
//! statements (reads).

use std::fmt;

use crate::application::RepositoryError;
use crate::application::ports::LedgerRepository;
use crate::domain::account::account::Account;
use crate::domain::account::account_name::AccountName;
use crate::domain::book::book::Book;
use crate::domain::transaction::transaction::TransactionError;

pub mod commands;
pub mod statements;

#[cfg(test)]
pub(crate) mod test_support;

pub use commands::{NewAccount, SplitInput};
pub use statements::{
    AccountBalance, AccountEntry, AccountStatement, PendingEntry, PendingStatement, SplitAccount,
    TransactionDestination, TransactionSplitView, TransactionStatement,
};

/// Name of the derived virtual account that holds pending imbalances.
///
/// No account with this name is created or persisted; it is only a view over
/// the imbalances derived by the domain.
pub const PENDING_ACCOUNT_NAME: &str = "Pending";

/// Returns `true` when `name` refers to the virtual pending account.
pub fn is_pending_account_name(name: &str) -> bool {
    name.eq_ignore_ascii_case(PENDING_ACCOUNT_NAME)
}

/// Error returned when an application use case cannot be performed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplicationError {
    /// No book exists yet.
    NoBook,
    /// A book has already been created in this ledger.
    BookAlreadyExists,
    /// An account with the same name already exists in the book.
    DuplicateAccountName(AccountName),
    /// The name is reserved for the virtual pending account.
    ReservedAccountName(AccountName),
    /// No account with the given name exists in the book.
    UnknownAccount(AccountName),
    /// No account has the given identifier.
    AccountNotFound,
    /// No transaction has the given identifier.
    TransactionNotFound,
    /// No split has the given identifier.
    SplitNotFound,
    /// The running balance overflowed the supported money range.
    BalanceOverflow,
    /// The domain rejected the transaction.
    Transaction(TransactionError),
    /// The repository could not complete the operation.
    Repository(RepositoryError),
}

impl fmt::Display for ApplicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoBook => write!(f, "no book has been created"),
            Self::BookAlreadyExists => write!(f, "a book already exists"),
            Self::DuplicateAccountName(name) => {
                write!(f, "account already exists: {name}")
            }
            Self::ReservedAccountName(name) => {
                write!(f, "account name is reserved: {name}")
            }
            Self::UnknownAccount(name) => write!(f, "unknown account: {name}"),
            Self::AccountNotFound => write!(f, "no account has the given id"),
            Self::TransactionNotFound => write!(f, "no transaction has the given id"),
            Self::SplitNotFound => write!(f, "no split has the given id"),
            Self::BalanceOverflow => write!(f, "account balance overflowed"),
            Self::Transaction(err) => write!(f, "invalid transaction: {err}"),
            Self::Repository(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for ApplicationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Transaction(err) => Some(err),
            Self::Repository(err) => Some(err),
            _ => None,
        }
    }
}

impl From<TransactionError> for ApplicationError {
    fn from(err: TransactionError) -> Self {
        Self::Transaction(err)
    }
}

impl From<RepositoryError> for ApplicationError {
    fn from(err: RepositoryError) -> Self {
        Self::Repository(err)
    }
}

/// Application service orchestrating the domain for a single ledger.
pub struct Ledger<'a, R: LedgerRepository> {
    repository: &'a mut R,
}

impl<'a, R: LedgerRepository> Ledger<'a, R> {
    /// Creates a service backed by the given repository.
    pub fn new(repository: &'a mut R) -> Self {
        Self { repository }
    }

    /// Returns the book, if created.
    pub fn book(&self) -> Result<Option<Book>, RepositoryError> {
        self.repository.book()
    }

    /// Returns the accounts of the book.
    pub fn accounts(&self) -> Result<Vec<Account>, RepositoryError> {
        self.repository.accounts()
    }

    /// Returns the name of an account, if it exists.
    pub fn account_name(
        &self,
        id: crate::domain::account::account_id::AccountId,
    ) -> Result<Option<String>, RepositoryError> {
        Ok(self
            .repository
            .accounts()?
            .into_iter()
            .find(|account| account.id() == id)
            .map(|account| account.name().value().to_string()))
    }

    /// Returns the transactions of the book.
    pub fn transactions(
        &self,
    ) -> Result<Vec<crate::domain::transaction::transaction::Transaction>, RepositoryError> {
        self.repository.transactions()
    }
}
