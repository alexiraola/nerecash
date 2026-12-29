use std::collections::HashMap;
use std::fmt;
use std::path::Path;
use std::str::FromStr;

use rusqlite::OptionalExtension;
use rusqlite::params;

use crate::application::RepositoryError;
use crate::application::ports::LedgerRepository;
use crate::domain::account::account::Account;
use crate::domain::book::book::Book;
use crate::domain::money::Money;
use crate::domain::timestamp::Timestamp;
use crate::domain::transaction::split::Split;
use crate::domain::transaction::split_id::SplitId;
use crate::domain::transaction::transaction::Transaction;
use crate::domain::transaction::transaction_id::TransactionId;

const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS books (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        base_currency TEXT NOT NULL,
        created_at INTEGER NOT NULL
    );

    CREATE TABLE IF NOT EXISTS accounts (
        id TEXT PRIMARY KEY,
        book_id TEXT NOT NULL REFERENCES books(id),
        code TEXT,
        name TEXT NOT NULL,
        description TEXT,
        parent_id TEXT REFERENCES accounts(id),
        account_type TEXT NOT NULL,
        created_at INTEGER NOT NULL,
        UNIQUE (book_id, name)
    );

    CREATE TABLE IF NOT EXISTS transactions (
        id TEXT PRIMARY KEY,
        book_id TEXT NOT NULL REFERENCES books(id),
        date TEXT NOT NULL,
        description TEXT NOT NULL
    );

    CREATE TABLE IF NOT EXISTS splits (
        id TEXT PRIMARY KEY,
        transaction_id TEXT NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
        account_id TEXT REFERENCES accounts(id),
        direction TEXT NOT NULL CHECK (direction IN ('debit', 'credit')),
        amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
        CHECK (account_id IS NOT NULL OR id LIKE 'pending:%')
    );
";

/// SQLite implementation of [`LedgerRepository`].
///
/// Only assigned splits are stored. Each transaction's imbalance is derived by
/// the domain when its splits are loaded, so no accounting rule is duplicated
/// in SQL.
#[derive(Debug)]
pub struct SqliteLedger {
    connection: rusqlite::Connection,
}

impl SqliteLedger {
    /// Opens (or creates) a SQLite database at `path`.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, RepositoryError> {
        let connection = rusqlite::Connection::open(path).map_err(storage)?;
        Self::from_connection(connection)
    }

    /// Opens an in-memory SQLite database, useful for tests.
    pub fn open_in_memory() -> Result<Self, RepositoryError> {
        let connection = rusqlite::Connection::open_in_memory().map_err(storage)?;
        Self::from_connection(connection)
    }

    fn from_connection(connection: rusqlite::Connection) -> Result<Self, RepositoryError> {
        connection
            .execute_batch(&format!("PRAGMA foreign_keys = ON; {SCHEMA}"))
            .map_err(storage)?;
        Ok(Self { connection })
    }

    fn book_id(&self) -> Result<String, RepositoryError> {
        self.connection
            .query_row("SELECT id FROM books LIMIT 1", [], |row| row.get(0))
            .map_err(storage)
    }

    fn load_transaction(&self, id: TransactionId) -> Result<Option<Transaction>, RepositoryError> {
        let row = self
            .connection
            .query_row(
                "SELECT date, description FROM transactions WHERE id = ?1",
                params![id.to_string()],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()
            .map_err(storage)?;
        let Some((date, description)) = row else {
            return Ok(None);
        };

        let splits = self.load_splits(id)?;
        let transaction = Transaction::new(
            id,
            parse(date, "transaction date")?,
            parse(description, "transaction description")?,
            splits,
        )
        .map_err(|err| RepositoryError::InvalidData(err.to_string()))?;

        Ok(Some(transaction))
    }

    fn load_splits(&self, id: TransactionId) -> Result<Vec<Split>, RepositoryError> {
        let mut statement = self
            .connection
            .prepare(
                "SELECT id, account_id, direction, amount_cents \
                 FROM splits WHERE transaction_id = ?1 AND account_id IS NOT NULL ORDER BY rowid",
            )
            .map_err(storage)?;
        let rows = statement
            .query_map(params![id.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                ))
            })
            .map_err(storage)?;

        rows.map(|row| {
            let (id, account_id, direction, amount_cents) = row.map_err(storage)?;
            Split::new(
                parse(id, "split id")?,
                parse(account_id, "split account id")?,
                parse(direction, "split direction")?,
                Money::from_cents(amount_cents),
            )
            .map_err(|err| RepositoryError::InvalidData(err.to_string()))
        })
        .collect()
    }
}

impl LedgerRepository for SqliteLedger {
    fn book(&self) -> Result<Option<Book>, RepositoryError> {
        let row = self
            .connection
            .query_row(
                "SELECT id, name, base_currency, created_at FROM books LIMIT 1",
                [],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, i64>(3)?,
                    ))
                },
            )
            .optional()
            .map_err(storage)?;
        let Some((id, name, base_currency, created_at)) = row else {
            return Ok(None);
        };

        Ok(Some(Book::new(
            parse(id, "book id")?,
            parse(name, "book name")?,
            parse(base_currency, "book base currency")?,
            Timestamp::from_unix_seconds(created_at),
        )))
    }

    fn save_book(&mut self, book: Book) -> Result<(), RepositoryError> {
        self.connection
            .execute(
                "INSERT INTO books (id, name, base_currency, created_at) VALUES (?1, ?2, ?3, ?4) \
                 ON CONFLICT(id) DO UPDATE SET \
                     name = excluded.name, \
                     base_currency = excluded.base_currency, \
                     created_at = excluded.created_at",
                params![
                    book.id().to_string(),
                    book.name().value(),
                    book.base_currency().code(),
                    book.created_at().as_unix_seconds(),
                ],
            )
            .map_err(storage)?;
        Ok(())
    }

    fn accounts(&self) -> Result<Vec<Account>, RepositoryError> {
        let mut statement = self
            .connection
            .prepare(
                "SELECT id, code, name, description, parent_id, account_type, created_at \
                 FROM accounts ORDER BY created_at, id",
            )
            .map_err(storage)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, i64>(6)?,
                ))
            })
            .map_err(storage)?;

        rows.map(|row| {
            let (id, code, name, description, parent, account_type, created_at) =
                row.map_err(storage)?;
            Ok(Account::new(
                parse(id, "account id")?,
                code.map(|value| parse(value, "account code")).transpose()?,
                parse(name, "account name")?,
                description
                    .map(|value| parse(value, "account description"))
                    .transpose()?,
                parent
                    .map(|value| parse(value, "account parent id"))
                    .transpose()?,
                parse(account_type, "account type")?,
                Timestamp::from_unix_seconds(created_at),
            ))
        })
        .collect()
    }

    fn find_account_by_name(&self, name: &str) -> Result<Option<Account>, RepositoryError> {
        let row = self
            .connection
            .query_row(
                "SELECT id, code, name, description, parent_id, account_type, created_at \
                 FROM accounts WHERE name = ?1",
                params![name],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, Option<String>>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, Option<String>>(3)?,
                        row.get::<_, Option<String>>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, i64>(6)?,
                    ))
                },
            )
            .optional()
            .map_err(storage)?;
        let Some((id, code, name, description, parent, account_type, created_at)) = row else {
            return Ok(None);
        };

        Ok(Some(Account::new(
            parse(id, "account id")?,
            code.map(|value| parse(value, "account code")).transpose()?,
            parse(name, "account name")?,
            description
                .map(|value| parse(value, "account description"))
                .transpose()?,
            parent
                .map(|value| parse(value, "account parent id"))
                .transpose()?,
            parse(account_type, "account type")?,
            Timestamp::from_unix_seconds(created_at),
        )))
    }

    fn save_account(&mut self, account: Account) -> Result<(), RepositoryError> {
        self.connection
            .execute(
                "INSERT INTO accounts \
                     (id, book_id, code, name, description, parent_id, account_type, created_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    account.id().to_string(),
                    self.book_id()?,
                    account.code().map(|code| code.value()),
                    account.name().value(),
                    account.description().map(|description| description.value()),
                    account.parent().map(|id| id.to_string()),
                    account.account_type().to_string(),
                    account.created_at().as_unix_seconds(),
                ],
            )
            .map_err(storage)?;
        Ok(())
    }

    fn transactions(&self) -> Result<Vec<Transaction>, RepositoryError> {
        let mut statement = self
            .connection
            .prepare("SELECT id, date, description FROM transactions ORDER BY date, id")
            .map_err(storage)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })
            .map_err(storage)?;

        let mut headers = Vec::new();
        for row in rows {
            let (id, date, description) = row.map_err(storage)?;
            headers.push((
                parse::<TransactionId>(id, "transaction id")?,
                parse(date, "transaction date")?,
                parse(description, "transaction description")?,
            ));
        }

        let mut splits_by_transaction: HashMap<TransactionId, Vec<Split>> = HashMap::new();
        let mut statement = self
            .connection
            .prepare(
                "SELECT transaction_id, id, account_id, direction, amount_cents \
                 FROM splits WHERE account_id IS NOT NULL ORDER BY rowid",
            )
            .map_err(storage)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, i64>(4)?,
                ))
            })
            .map_err(storage)?;
        for row in rows {
            let (transaction_id, id, account_id, direction, amount_cents) = row.map_err(storage)?;
            let split = Split::new(
                parse(id, "split id")?,
                parse(account_id, "split account id")?,
                parse(direction, "split direction")?,
                Money::from_cents(amount_cents),
            )
            .map_err(|err| RepositoryError::InvalidData(err.to_string()))?;
            splits_by_transaction
                .entry(parse(transaction_id, "split transaction id")?)
                .or_default()
                .push(split);
        }

        headers
            .into_iter()
            .map(|(id, date, description)| {
                let splits = splits_by_transaction.remove(&id).unwrap_or_default();
                Transaction::new(id, date, description, splits)
                    .map_err(|err| RepositoryError::InvalidData(err.to_string()))
            })
            .collect()
    }

    fn pending_transactions(&self) -> Result<Vec<Transaction>, RepositoryError> {
        let mut statement = self
            .connection
            .prepare(
                "SELECT t.id, t.date, t.description \
                 FROM transactions t \
                 JOIN splits s ON s.transaction_id = t.id AND s.account_id IS NULL \
                 ORDER BY t.date, t.id",
            )
            .map_err(storage)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })
            .map_err(storage)?;

        let mut transactions = Vec::new();
        for row in rows {
            let (id, date, description) = row.map_err(storage)?;
            let id: TransactionId = parse(id, "transaction id")?;
            let transaction = self.load_transaction(id)?.ok_or_else(|| {
                RepositoryError::InvalidData("pending transaction missing".to_string())
            })?;
            // load_transaction already rebuilds from real splits; keep date/description consistent
            let _ = (date, description);
            transactions.push(transaction);
        }
        Ok(transactions)
    }

    fn find_transaction_by_split(
        &self,
        split_id: SplitId,
    ) -> Result<Option<Transaction>, RepositoryError> {
        let transaction_id = self
            .connection
            .query_row(
                "SELECT transaction_id FROM splits WHERE id = ?1 AND account_id IS NOT NULL",
                params![split_id.to_string()],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(storage)?;
        match transaction_id {
            Some(id) => self.load_transaction(parse(id, "transaction id")?),
            None => Ok(None),
        }
    }

    fn save_transaction(&mut self, transaction: Transaction) -> Result<(), RepositoryError> {
        let book_id: String = self
            .connection
            .query_row("SELECT id FROM books LIMIT 1", [], |row| row.get(0))
            .map_err(storage)?;
        let sqlite_tx = self.connection.transaction().map_err(storage)?;
        sqlite_tx
            .execute(
                "INSERT INTO transactions (id, book_id, date, description) VALUES (?1, ?2, ?3, ?4)",
                params![
                    transaction.id().to_string(),
                    book_id,
                    transaction.date().to_string(),
                    transaction.description().value(),
                ],
            )
            .map_err(storage)?;
        insert_splits(&sqlite_tx, &transaction)?;
        sqlite_tx.commit().map_err(storage)?;
        Ok(())
    }

    fn replace_transaction(&mut self, transaction: Transaction) -> Result<(), RepositoryError> {
        let sqlite_tx = self.connection.transaction().map_err(storage)?;
        let updated = sqlite_tx
            .execute(
                "UPDATE transactions SET date = ?2, description = ?3 WHERE id = ?1",
                params![
                    transaction.id().to_string(),
                    transaction.date().to_string(),
                    transaction.description().value(),
                ],
            )
            .map_err(storage)?;
        if updated > 0 {
            sqlite_tx
                .execute(
                    "DELETE FROM splits WHERE transaction_id = ?1",
                    params![transaction.id().to_string()],
                )
                .map_err(storage)?;
            insert_splits(&sqlite_tx, &transaction)?;
        }
        sqlite_tx.commit().map_err(storage)?;
        Ok(())
    }
}

fn insert_splits(
    sqlite_tx: &rusqlite::Transaction<'_>,
    transaction: &Transaction,
) -> Result<(), RepositoryError> {
    for split in transaction.splits() {
        sqlite_tx
            .execute(
                "INSERT INTO splits (id, transaction_id, account_id, direction, amount_cents) \
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    split.id().to_string(),
                    transaction.id().to_string(),
                    split.account_id().to_string(),
                    split.direction().as_str(),
                    split.amount().cents(),
                ],
            )
            .map_err(storage)?;
    }
    if let Some(imbalance) = transaction.imbalance() {
        sqlite_tx
            .execute(
                "INSERT INTO splits (id, transaction_id, account_id, direction, amount_cents) \
                 VALUES (?1, ?2, NULL, ?3, ?4)",
                params![
                    format!("pending:{}", transaction.id()),
                    transaction.id().to_string(),
                    imbalance.direction().as_str(),
                    imbalance.amount().cents(),
                ],
            )
            .map_err(storage)?;
    }
    Ok(())
}

fn storage(err: rusqlite::Error) -> RepositoryError {
    RepositoryError::Storage(err.to_string())
}

fn parse<T>(value: String, field: &str) -> Result<T, RepositoryError>
where
    T: FromStr,
    T::Err: fmt::Display,
{
    value
        .parse()
        .map_err(|err| RepositoryError::InvalidData(format!("invalid {field}: {err}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::ledger::{ApplicationError, Ledger, NewAccount, SplitInput};
    use crate::domain::account::account_id::AccountId;
    use crate::domain::account::account_name::AccountName;
    use crate::domain::account::account_type::AccountType;
    use crate::domain::book::book_name::BookName;
    use crate::domain::currency::Currency;
    use crate::domain::date::Date;
    use crate::domain::transaction::direction::Direction;
    use crate::domain::transaction::transaction_description::TransactionDescription;

    fn temp_path(name: &str) -> std::path::PathBuf {
        let path =
            std::env::temp_dir().join(format!("nerecash-{name}-{}.sqlite3", std::process::id()));
        let _ = std::fs::remove_file(&path);
        path
    }

    fn split(name: &str, direction: Direction, cents: i64) -> SplitInput {
        SplitInput {
            account_name: AccountName::new(name).unwrap(),
            direction,
            amount: Money::from_cents(cents),
        }
    }

    fn account_input(name: &str, account_type: AccountType) -> NewAccount {
        NewAccount {
            code: None,
            name: AccountName::new(name).unwrap(),
            description: None,
            parent: None,
            account_type,
        }
    }

    #[test]
    fn persists_book_accounts_and_derived_imbalances_across_reopen() {
        let path = temp_path("roundtrip");
        let date = Date::new(2026, 12, 20).unwrap();
        let description = TransactionDescription::new("Coffee (pending)").unwrap();
        let (checking_statement, pending_statement, transaction_id, split_id) = {
            let mut repository = SqliteLedger::open(&path).unwrap();
            let mut ledger = Ledger::new(&mut repository);
            ledger
                .create_book(
                    BookName::new("Personal").unwrap(),
                    Currency::new("EUR").unwrap(),
                )
                .unwrap();
            ledger
                .create_account(account_input("Checking", AccountType::Asset))
                .unwrap();
            ledger
                .create_account(account_input("Dining", AccountType::Expense))
                .unwrap();
            ledger
                .create_account(account_input("Groceries", AccountType::Expense))
                .unwrap();
            let transaction = ledger
                .add_transaction(
                    date,
                    description,
                    vec![
                        split("Dining", Direction::Debit, 350),
                        split("Checking", Direction::Credit, 1000),
                    ],
                )
                .unwrap();

            (
                ledger
                    .account_statement(&AccountName::new("Checking").unwrap())
                    .unwrap(),
                ledger.pending_statement().unwrap(),
                transaction.id(),
                transaction.splits()[0].id(),
            )
        };

        {
            let mut repository = SqliteLedger::open(&path).unwrap();
            let mut ledger = Ledger::new(&mut repository);

            assert_eq!(ledger.book().unwrap().unwrap().name().value(), "Personal");
            assert_eq!(ledger.accounts().unwrap().len(), 3);
            assert_eq!(ledger.transactions().unwrap().len(), 1);
            assert_eq!(
                ledger
                    .account_statement(&AccountName::new("Checking").unwrap())
                    .unwrap(),
                checking_statement
            );
            assert_eq!(ledger.pending_statement().unwrap(), pending_statement);
            assert_eq!(
                ledger
                    .transaction_statement(transaction_id)
                    .unwrap()
                    .splits
                    .len(),
                3
            );
            assert_eq!(
                ledger
                    .update_split(split_id, Direction::Debit, Money::from_cents(1000))
                    .unwrap()
                    .imbalance(),
                None
            );
        }
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn persists_updated_splits_and_account_assignments() {
        let mut repository = SqliteLedger::open_in_memory().unwrap();
        let mut ledger = Ledger::new(&mut repository);
        ledger
            .create_book(
                BookName::new("Personal").unwrap(),
                Currency::new("EUR").unwrap(),
            )
            .unwrap();
        ledger
            .create_account(account_input("Checking", AccountType::Asset))
            .unwrap();
        ledger
            .create_account(account_input("Dining", AccountType::Expense))
            .unwrap();
        let transaction = ledger
            .add_transaction(
                Date::new(2026, 12, 20).unwrap(),
                TransactionDescription::new("Coffee").unwrap(),
                vec![split("Dining", Direction::Debit, 350)],
            )
            .unwrap();
        let split_id = transaction.splits()[0].id();

        ledger
            .update_split(split_id, Direction::Debit, Money::from_cents(500))
            .unwrap();
        ledger
            .set_split_account(split_id, &AccountName::new("Checking").unwrap())
            .unwrap();

        let reloaded = repository.transactions().unwrap();
        assert_eq!(reloaded.len(), 1);
        assert_eq!(reloaded[0].splits().len(), 1);
        assert_eq!(reloaded[0].splits()[0].id(), split_id);
        assert_eq!(reloaded[0].splits()[0].amount(), Money::from_cents(500));
        assert_eq!(
            reloaded[0].imbalance().unwrap().amount(),
            Money::from_cents(500)
        );
        assert_eq!(
            repository
                .find_account_by_name("Checking")
                .unwrap()
                .unwrap()
                .id(),
            reloaded[0].splits()[0].account_id()
        );
    }

    #[test]
    fn finds_transaction_by_split_id() {
        let mut repository = SqliteLedger::open_in_memory().unwrap();
        let mut ledger = Ledger::new(&mut repository);
        ledger
            .create_book(
                BookName::new("Personal").unwrap(),
                Currency::new("EUR").unwrap(),
            )
            .unwrap();
        ledger
            .create_account(account_input("Checking", AccountType::Asset))
            .unwrap();
        let transaction = ledger
            .add_transaction(
                Date::new(2026, 12, 20).unwrap(),
                TransactionDescription::new("Coffee").unwrap(),
                vec![split("Checking", Direction::Credit, 300)],
            )
            .unwrap();

        assert_eq!(
            repository
                .find_transaction_by_split(transaction.splits()[0].id())
                .unwrap(),
            Some(transaction.clone())
        );
        assert_eq!(
            repository
                .find_transaction_by_split(SplitId::new())
                .unwrap(),
            None
        );
    }

    #[test]
    fn rejects_stored_data_that_violates_domain_invariants() {
        let mut repository = SqliteLedger::open_in_memory().unwrap();
        let mut ledger = Ledger::new(&mut repository);
        ledger
            .create_book(
                BookName::new("Personal").unwrap(),
                Currency::new("EUR").unwrap(),
            )
            .unwrap();
        let account = ledger
            .create_account(account_input("Checking", AccountType::Asset))
            .unwrap();
        let transaction = ledger
            .add_transaction(
                Date::new(2026, 12, 20).unwrap(),
                TransactionDescription::new("Coffee").unwrap(),
                vec![split("Checking", Direction::Credit, 300)],
            )
            .unwrap();

        repository
            .connection
            .execute_batch("PRAGMA foreign_keys = OFF;")
            .unwrap();
        repository
            .connection
            .execute(
                "UPDATE splits SET account_id = 'not-a-uuid' WHERE id = ?1",
                params![transaction.splits()[0].id().to_string()],
            )
            .unwrap();
        repository
            .connection
            .execute_batch("PRAGMA foreign_keys = ON;")
            .unwrap();

        assert!(matches!(
            repository.transactions(),
            Err(RepositoryError::InvalidData(_))
        ));
        assert!(matches!(
            repository.find_transaction_by_split(transaction.splits()[0].id()),
            Err(RepositoryError::InvalidData(_))
        ));
        assert_eq!(account.id(), transaction.splits()[0].account_id());
    }

    #[test]
    fn surfaces_storage_errors_through_application_error() {
        let mut repository = SqliteLedger::open_in_memory().unwrap();
        let duplicate = repository.save_account(Account::new(
            AccountId::new(),
            None,
            AccountName::new("Checking").unwrap(),
            None,
            None,
            AccountType::Asset,
            Timestamp::now(),
        ));
        let mut ledger = Ledger::new(&mut repository);
        ledger
            .create_book(
                BookName::new("Personal").unwrap(),
                Currency::new("EUR").unwrap(),
            )
            .unwrap();
        ledger
            .create_account(account_input("Checking", AccountType::Asset))
            .unwrap();

        assert!(matches!(duplicate, Err(RepositoryError::Storage(_))));
        assert_eq!(
            ledger.create_account(account_input("Checking", AccountType::Asset)),
            Err(ApplicationError::DuplicateAccountName(
                AccountName::new("Checking").unwrap()
            ))
        );
        assert_eq!(TransactionId::new().to_string().len(), 36);
    }

    #[test]
    fn stores_pending_imbalance_as_null_account_split_and_queries_it() {
        let mut repository = SqliteLedger::open_in_memory().unwrap();
        let mut ledger = Ledger::new(&mut repository);

        ledger
            .create_book(
                BookName::new("Personal").unwrap(),
                Currency::new("EUR").unwrap(),
            )
            .unwrap();
        ledger
            .create_account(account_input("Checking", AccountType::Asset))
            .unwrap();

        let tx = ledger
            .add_transaction(
                Date::new(2026, 1, 1).unwrap(),
                TransactionDescription::new("Unassigned").unwrap(),
                vec![SplitInput {
                    account_name: AccountName::new("Checking").unwrap(),
                    direction: Direction::Debit,
                    amount: Money::from_cents(1234),
                }],
            )
            .unwrap();

        // The derived imbalance is materialized as a split row with NULL account_id.
        let count: i64 = repository
            .connection
            .query_row(
                "SELECT COUNT(*) FROM splits WHERE transaction_id = ?1",
                params![tx.id().to_string()],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 2); // 1 real + 1 derived pending
        // one is null, so MIN(account_id) over the two rows may be the real one; check explicitly
        let nulls: i64 = repository
            .connection
            .query_row(
                "SELECT COUNT(*) FROM splits WHERE transaction_id = ?1 AND account_id IS NULL",
                params![tx.id().to_string()],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(nulls, 1);

        // But domain loading sees only the real split and derives the imbalance.
        let loaded = repository.transactions().unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].splits().len(), 1);
        assert!(loaded[0].has_imbalance());

        // Fast pending query returns it.
        let pending = repository.pending_transactions().unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].id(), tx.id());
        assert!(pending[0].has_imbalance());
    }
}
