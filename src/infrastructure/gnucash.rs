use std::collections::HashMap;
use std::fmt;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use flate2::read::GzDecoder;
use roxmltree::Document;
use rusqlite::OptionalExtension;
use rusqlite::params;

use crate::application::RepositoryError;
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
use crate::domain::transaction::transaction_description::TransactionDescription;
use crate::domain::transaction::transaction_id::TransactionId;

/// Error returned when a GnuCash book cannot be imported.
#[derive(Debug)]
pub enum GnuCashImportError {
    /// The source file could not be read as a GnuCash SQLite book.
    Source(rusqlite::Error),
    /// The target ledger already has a book.
    BookAlreadyExists,
    /// The source book is missing required data.
    InvalidData(String),
    /// A GnuCash value could not be represented by the domain.
    Domain(String),
    /// The target repository could not store imported data.
    Repository(RepositoryError),
}

impl fmt::Display for GnuCashImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Source(err) => write!(f, "could not read GnuCash book: {err}"),
            Self::BookAlreadyExists => write!(f, "target ledger already has a book"),
            Self::InvalidData(message) => write!(f, "invalid GnuCash data: {message}"),
            Self::Domain(message) => write!(f, "could not import into domain: {message}"),
            Self::Repository(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for GnuCashImportError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Source(err) => Some(err),
            Self::Repository(err) => Some(err),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for GnuCashImportError {
    fn from(err: rusqlite::Error) -> Self {
        Self::Source(err)
    }
}

impl From<RepositoryError> for GnuCashImportError {
    fn from(err: RepositoryError) -> Self {
        Self::Repository(err)
    }
}

/// Summary of an imported GnuCash book.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportReport {
    pub book_name: String,
    pub base_currency: String,
    pub accounts_imported: usize,
    pub transactions_imported: usize,
    pub skipped_accounts: usize,
    /// Transactions skipped because their currency differs from the base currency.
    pub skipped_transactions: Vec<SkippedTransaction>,
}

/// Data of a transaction skipped during import, kept for analysis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedTransaction {
    pub guid: String,
    pub date: String,
    pub description: String,
    pub currency: String,
    pub price: Option<String>,
    pub splits: Vec<SkippedSplit>,
}

/// One split of a skipped transaction, with its original GnuCash values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedSplit {
    pub account_guid: String,
    pub value: String,
    pub quantity: Option<String>,
}

/// Imports a GnuCash SQLite book into an empty ledger.
///
/// The importer reads accounts, transactions and splits from a GnuCash SQLite3
/// file. Amounts are taken from each split's `value_num/value_denom` (the
/// transaction currency value) and stored in the imported book's base currency.
/// For now, transactions whose currency differs from the book base currency are
/// rejected with an explicit error.
pub fn import_sqlite<R: LedgerRepository>(
    source: impl AsRef<Path>,
    repository: &mut R,
) -> Result<ImportReport, GnuCashImportError> {
    if repository.book()?.is_some() {
        return Err(GnuCashImportError::BookAlreadyExists);
    }

    let connection =
        rusqlite::Connection::open_with_flags(source, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;

    let (book_name, base_currency) = read_book(&connection)?;
    let book = Book::new(
        BookId::new(),
        BookName::new(&book_name).map_err(domain)?,
        Currency::new(&base_currency).map_err(domain)?,
        Timestamp::now(),
    );
    repository.save_book(book.clone())?;

    let account_rows = read_accounts(&connection)?;
    let mut ids_by_guid: HashMap<String, AccountId> = HashMap::new();
    let mut skipped_accounts = 0usize;
    let mut imported_accounts: Vec<(String, AccountId)> = Vec::new();

    // First pass: create ids for importable accounts and keep GUID -> id.
    let mut pending: Vec<GnuCashAccount> = Vec::new();
    for row in account_rows {
        if should_skip_account(&row) {
            skipped_accounts += 1;
            continue;
        }
        let id = AccountId::new();
        ids_by_guid.insert(row.guid.clone(), id);
        pending.push(row);
    }

    // Second pass: persist in parent-first order.
    let mut used_names: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut remaining = pending;
    let mut accounts_imported = 0usize;
    while !remaining.is_empty() {
        let before = remaining.len();
        let mut next = Vec::new();
        for row in remaining {
            if let Some(parent_guid) = &row.parent_guid
                && ids_by_guid.contains_key(parent_guid)
                && !imported_accounts.iter().any(|(g, _)| g == parent_guid)
            {
                next.push(row);
                continue;
            }
            let id = *ids_by_guid.get(&row.guid).ok_or_else(|| {
                GnuCashImportError::InvalidData(format!("missing id for account {}", row.guid))
            })?;
            let parent = row
                .parent_guid
                .as_ref()
                .and_then(|guid| ids_by_guid.get(guid).copied())
                .filter(|pid| {
                    imported_accounts
                        .iter()
                        .any(|(_, imported)| imported == pid)
                });
            let account = build_account(&row, id, parent, &mut used_names)?;
            repository.save_account(account.clone())?;
            imported_accounts.push((row.guid.clone(), account.id()));
            accounts_imported += 1;
        }
        remaining = next;
        if remaining.len() == before {
            // Cycle or missing parent reference: import without parent.
            for row in remaining {
                let id = *ids_by_guid.get(&row.guid).ok_or_else(|| {
                    GnuCashImportError::InvalidData(format!("missing id for account {}", row.guid))
                })?;
                let account = build_account(&row, id, None, &mut used_names)?;
                repository.save_account(account.clone())?;
                imported_accounts.push((row.guid.clone(), account.id()));
                accounts_imported += 1;
            }
            break;
        }
    }

    let transactions = read_transactions(&connection)?;
    let mut transactions_imported = 0usize;
    let mut skipped_transactions = Vec::new();
    for tx in transactions {
        if tx.currency_mnemonic != base_currency {
            let skipped = SkippedTransaction {
                guid: tx.guid.clone(),
                date: tx.post_date.clone(),
                description: tx.description.clone(),
                currency: tx.currency_mnemonic.clone(),
                price: None,
                splits: read_skipped_splits(&connection, &tx.guid)?,
            };
            print_skipped(&skipped);
            skipped_transactions.push(skipped);
            continue;
        }
        let splits = read_splits(&connection, &tx.guid, &ids_by_guid)?;
        if splits.is_empty() {
            continue;
        }
        let transaction = Transaction::new(
            TransactionId::new(),
            tx.date,
            TransactionDescription::new(&tx.description).map_err(domain)?,
            splits,
        )
        .map_err(domain)?;
        repository.save_transaction(transaction)?;
        transactions_imported += 1;
    }

    Ok(ImportReport {
        book_name,
        base_currency,
        accounts_imported,
        transactions_imported,
        skipped_accounts,
        skipped_transactions,
    })
}

/// Imports a GnuCash book (XML, gzip-compressed XML, or SQLite) into an empty
/// ledger.
///
/// This is the convenient entry point for "sync": point it at the current
/// GnuCash file and a fresh target repository.
pub fn import_gnucash<R: LedgerRepository>(
    source: impl AsRef<Path>,
    repository: &mut R,
) -> Result<ImportReport, GnuCashImportError> {
    let source = source.as_ref();
    let mut file = File::open(source).map_err(|err| {
        GnuCashImportError::InvalidData(format!("could not open {}: {err}", source.display()))
    })?;
    let mut header = [0u8; 16];
    let n = file.read(&mut header).map_err(|err| {
        GnuCashImportError::InvalidData(format!("could not read {}: {err}", source.display()))
    })?;

    if n >= 2 && header[0..2] == [0x1f, 0x8b] {
        return import_gzip_xml(source, repository);
    }
    if n >= 15 && &header[..15] == b"SQLite format 3" {
        return import_sqlite(source, repository);
    }
    import_xml(source, repository)
}

/// Imports a gzip-compressed GnuCash XML book into an empty ledger.
pub fn import_gzip_xml<R: LedgerRepository>(
    source: impl AsRef<Path>,
    repository: &mut R,
) -> Result<ImportReport, GnuCashImportError> {
    let file = File::open(source.as_ref()).map_err(|err| {
        GnuCashImportError::InvalidData(format!(
            "could not open {}: {err}",
            source.as_ref().display()
        ))
    })?;
    let mut decoder = GzDecoder::new(file);
    let mut xml = String::new();
    decoder.read_to_string(&mut xml).map_err(|err| {
        GnuCashImportError::InvalidData(format!("could not decompress GnuCash XML: {err}"))
    })?;
    import_xml_str(&xml, repository)
}

/// Imports a plain GnuCash XML book into an empty ledger.
pub fn import_xml<R: LedgerRepository>(
    source: impl AsRef<Path>,
    repository: &mut R,
) -> Result<ImportReport, GnuCashImportError> {
    let xml = std::fs::read_to_string(source.as_ref()).map_err(|err| {
        GnuCashImportError::InvalidData(format!(
            "could not read {}: {err}",
            source.as_ref().display()
        ))
    })?;
    import_xml_str(&xml, repository)
}

fn import_xml_str<R: LedgerRepository>(
    xml: &str,
    repository: &mut R,
) -> Result<ImportReport, GnuCashImportError> {
    if repository.book()?.is_some() {
        return Err(GnuCashImportError::BookAlreadyExists);
    }

    let doc = Document::parse(xml)
        .map_err(|err| GnuCashImportError::InvalidData(format!("invalid GnuCash XML: {err}")))?;

    let book_node = doc
        .descendants()
        .find(|n| n.is_element() && n.tag_name().name() == "book")
        .ok_or_else(|| GnuCashImportError::InvalidData("missing book element".to_string()))?;

    // Commodities are parsed implicitly via account/transaction currency refs.

    // Accounts
    let mut account_rows: Vec<GnuCashAccount> = Vec::new();
    let mut root_currency: Option<String> = None;
    for node in book_node
        .children()
        .filter(|n| n.is_element() && n.tag_name().name() == "account")
    {
        let guid = child_text(&node, "id")
            .ok_or_else(|| GnuCashImportError::InvalidData("account missing id".to_string()))?;
        let name = child_text(&node, "name").unwrap_or_default();
        let account_type = child_text(&node, "type").unwrap_or_default();
        let parent_guid = child_text(&node, "parent");
        let code = child_text(&node, "code");
        let description = child_text(&node, "description");
        let commodity = account_commodity(&node);

        if account_type == "ROOT" {
            if let Some((space, id)) = &commodity {
                if space == "CURRENCY" {
                    root_currency = Some(id.clone());
                }
            } else if let Some(id) = child_text(&node, "commodity-id") {
                // fallback
                root_currency = Some(id);
            }
        }

        account_rows.push(GnuCashAccount {
            guid,
            name,
            account_type,
            parent_guid,
            code,
            description,
        });
    }

    let base_currency = root_currency.ok_or_else(|| {
        GnuCashImportError::InvalidData(
            "could not determine book base currency from root account".to_string(),
        )
    })?;
    let book_name = account_rows
        .iter()
        .find(|a| a.account_type == "ROOT")
        .map(|a| a.name.clone())
        .filter(|n| !n.trim().is_empty() && n != "Root Account")
        .unwrap_or_else(|| "Imported book".to_string());

    let book = Book::new(
        BookId::new(),
        BookName::new(&book_name).map_err(domain)?,
        Currency::new(&base_currency).map_err(domain)?,
        Timestamp::now(),
    );
    repository.save_book(book.clone())?;

    let mut ids_by_guid: HashMap<String, AccountId> = HashMap::new();
    let mut skipped_accounts = 0usize;
    let mut imported_accounts: Vec<(String, AccountId)> = Vec::new();
    let mut pending: Vec<GnuCashAccount> = Vec::new();
    for row in account_rows {
        if should_skip_account(&row) {
            skipped_accounts += 1;
            continue;
        }
        let id = AccountId::new();
        ids_by_guid.insert(row.guid.clone(), id);
        pending.push(row);
    }

    let mut used_names: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut remaining = pending;
    let mut accounts_imported = 0usize;
    while !remaining.is_empty() {
        let before = remaining.len();
        let mut next = Vec::new();
        for row in remaining {
            if let Some(parent_guid) = &row.parent_guid
                && ids_by_guid.contains_key(parent_guid)
                && !imported_accounts.iter().any(|(g, _)| g == parent_guid)
            {
                next.push(row);
                continue;
            }
            let id = *ids_by_guid.get(&row.guid).ok_or_else(|| {
                GnuCashImportError::InvalidData(format!("missing id for account {}", row.guid))
            })?;
            let parent = row
                .parent_guid
                .as_ref()
                .and_then(|guid| ids_by_guid.get(guid).copied())
                .filter(|pid| {
                    imported_accounts
                        .iter()
                        .any(|(_, imported)| imported == pid)
                });
            let account = build_account(&row, id, parent, &mut used_names)?;
            repository.save_account(account.clone())?;
            imported_accounts.push((row.guid.clone(), account.id()));
            accounts_imported += 1;
        }
        remaining = next;
        if remaining.len() == before {
            for row in remaining {
                let id = *ids_by_guid.get(&row.guid).ok_or_else(|| {
                    GnuCashImportError::InvalidData(format!("missing id for account {}", row.guid))
                })?;
                let account = build_account(&row, id, None, &mut used_names)?;
                repository.save_account(account.clone())?;
                imported_accounts.push((row.guid.clone(), account.id()));
                accounts_imported += 1;
            }
            break;
        }
    }

    // Transactions
    let mut transactions_imported = 0usize;
    let mut skipped_transactions = Vec::new();
    for node in book_node
        .children()
        .filter(|n| n.is_element() && n.tag_name().name() == "transaction")
    {
        let date_str = node
            .children()
            .find(|n| n.is_element() && n.tag_name().name() == "date-posted")
            .and_then(|n| child_text(&n, "date"))
            .unwrap_or_default();
        let description =
            child_text(&node, "description").unwrap_or_else(|| "(no description)".to_string());
        let splits_node = node
            .children()
            .find(|n| n.is_element() && n.tag_name().name() == "splits");
        let split_nodes: Vec<_> = splits_node
            .into_iter()
            .flat_map(|n| {
                n.children()
                    .filter(|c| c.is_element() && c.tag_name().name() == "split")
            })
            .collect();

        let tx_guid = child_text(&node, "id").unwrap_or_default();
        let currency = transaction_currency(&node).unwrap_or_else(|| base_currency.clone());
        if currency != base_currency {
            let skipped = SkippedTransaction {
                guid: tx_guid.clone(),
                date: date_str.clone(),
                description: description.clone(),
                currency: currency.clone(),
                price: child_text(&node, "price"),
                splits: split_nodes
                    .iter()
                    .map(|s| SkippedSplit {
                        account_guid: child_text(s, "account").unwrap_or_default(),
                        value: child_text(s, "value").unwrap_or_default(),
                        quantity: child_text(s, "quantity"),
                    })
                    .collect(),
            };
            print_skipped(&skipped);
            skipped_transactions.push(skipped);
            continue;
        }

        let date = parse_gnucash_date(&date_str)?;
        let mut splits: Vec<Split> = Vec::new();
        for split_node in split_nodes {
            let split_guid = child_text(&split_node, "id").unwrap_or_default();
            let account_guid = child_text(&split_node, "account").ok_or_else(|| {
                GnuCashImportError::InvalidData(format!("split {split_guid} missing account"))
            })?;
            let value = child_text(&split_node, "value").ok_or_else(|| {
                GnuCashImportError::InvalidData(format!("split {split_guid} missing value"))
            })?;
            let account_id = ids_by_guid.get(&account_guid).ok_or_else(|| {
                GnuCashImportError::InvalidData(format!(
                    "split {split_guid} references unknown account {account_guid}"
                ))
            })?;
            let amount = money_from_gnucash_value(&value)?;
            if amount.is_zero() {
                continue;
            }
            let (direction, amount) = if amount.is_positive() {
                (Direction::Debit, amount)
            } else {
                (Direction::Credit, amount.abs())
            };
            splits
                .push(Split::new(SplitId::new(), *account_id, direction, amount).map_err(domain)?);
        }
        if splits.is_empty() {
            continue;
        }
        let transaction = Transaction::new(
            TransactionId::new(),
            date,
            TransactionDescription::new(&description).map_err(domain)?,
            splits,
        )
        .map_err(domain)?;
        repository.save_transaction(transaction)?;
        transactions_imported += 1;
    }

    Ok(ImportReport {
        book_name,
        base_currency,
        accounts_imported,
        transactions_imported,
        skipped_accounts,
        skipped_transactions,
    })
}

fn child_text(node: &roxmltree::Node<'_, '_>, local_name: &str) -> Option<String> {
    node.children()
        .find(|n| n.is_element() && n.tag_name().name() == local_name)
        .and_then(|n| n.text())
        .map(|s| s.to_string())
}

fn account_commodity(node: &roxmltree::Node<'_, '_>) -> Option<(String, String)> {
    let commodity = node
        .children()
        .find(|n| n.is_element() && n.tag_name().name() == "commodity")?;
    let space = child_text(&commodity, "space")?;
    let id = child_text(&commodity, "id")?;
    Some((space, id))
}

fn transaction_currency(node: &roxmltree::Node<'_, '_>) -> Option<String> {
    let currency = node
        .children()
        .find(|n| n.is_element() && n.tag_name().name() == "currency")?;
    child_text(&currency, "id")
}

fn money_from_gnucash_value(value: &str) -> Result<Money, GnuCashImportError> {
    let value = value.trim();
    if let Some((num, denom)) = value.split_once('/') {
        let num: i64 = num.trim().parse().map_err(|_| {
            GnuCashImportError::InvalidData(format!("invalid amount numerator: {value}"))
        })?;
        let denom: i64 = denom.trim().parse().map_err(|_| {
            GnuCashImportError::InvalidData(format!("invalid amount denominator: {value}"))
        })?;
        return money_from_fraction(num, denom);
    }
    // Fallback: decimal string
    value
        .parse::<Money>()
        .map_err(|_| GnuCashImportError::InvalidData(format!("invalid amount: {value}")))
}

#[derive(Debug, Clone)]
struct GnuCashAccount {
    guid: String,
    name: String,
    account_type: String,
    parent_guid: Option<String>,
    code: Option<String>,
    description: Option<String>,
}

#[derive(Debug, Clone)]
struct GnuCashTransaction {
    guid: String,
    date: Date,
    description: String,
    currency_mnemonic: String,
    post_date: String,
}

fn read_book(connection: &rusqlite::Connection) -> Result<(String, String), GnuCashImportError> {
    let root_account_guid: String = connection
        .query_row("SELECT root_account_guid FROM books LIMIT 1", [], |row| {
            row.get(0)
        })
        .map_err(|_| GnuCashImportError::InvalidData("missing books row".to_string()))?;

    let (name, commodity_guid): (String, Option<String>) = connection
        .query_row(
            "SELECT name, commodity_guid FROM accounts WHERE guid = ?1",
            params![root_account_guid],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|_| GnuCashImportError::InvalidData("missing root account".to_string()))?;

    let currency = match commodity_guid {
        Some(guid) => commodity_mnemonic(connection, &guid)?.ok_or_else(|| {
            GnuCashImportError::InvalidData("root commodity not found".to_string())
        })?,
        None => {
            return Err(GnuCashImportError::InvalidData(
                "root account has no commodity".to_string(),
            ));
        }
    };

    let book_name = if name.trim().is_empty() || name == "Root Account" {
        "Imported book".to_string()
    } else {
        name
    };

    Ok((book_name, currency))
}

fn commodity_mnemonic(
    connection: &rusqlite::Connection,
    guid: &str,
) -> Result<Option<String>, GnuCashImportError> {
    connection
        .query_row(
            "SELECT mnemonic FROM commodities WHERE guid = ?1",
            params![guid],
            |row| row.get(0),
        )
        .optional()
        .map_err(Into::into)
}

fn read_accounts(
    connection: &rusqlite::Connection,
) -> Result<Vec<GnuCashAccount>, GnuCashImportError> {
    let mut statement = connection.prepare(
        "SELECT a.guid, a.name, a.account_type, a.parent_guid, a.code, a.description
         FROM accounts a
         ORDER BY a.name",
    )?;

    let rows = statement.query_map([], |row| {
        Ok(GnuCashAccount {
            guid: row.get(0)?,
            name: row.get(1)?,
            account_type: row.get(2)?,
            parent_guid: row.get(3)?,
            code: row.get(4)?,
            description: row.get(5)?,
        })
    })?;

    let mut accounts = Vec::new();
    for row in rows {
        accounts.push(row?);
    }
    Ok(accounts)
}

fn should_skip_account(account: &GnuCashAccount) -> bool {
    matches!(account.account_type.as_str(), "ROOT" | "TEMPLATE")
}

fn build_account(
    row: &GnuCashAccount,
    id: AccountId,
    parent: Option<AccountId>,
    used_names: &mut std::collections::HashSet<String>,
) -> Result<Account, GnuCashImportError> {
    let base = row.name.trim();
    let base = if base.is_empty() {
        "Unnamed account"
    } else {
        base
    };
    let name = unique_account_name(base, used_names)?;
    let code = match row.code.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(code) => Some(AccountCode::new(code).map_err(domain)?),
        None => None,
    };
    let description = match row
        .description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(description) => Some(AccountDescription::new(description).map_err(domain)?),
        None => None,
    };
    let account_type = map_account_type(&row.account_type)?;

    Ok(Account::new(
        id,
        code,
        name,
        description,
        parent,
        account_type,
        Timestamp::now(),
    ))
}

fn map_account_type(value: &str) -> Result<AccountType, GnuCashImportError> {
    let mapped = match value {
        "BANK" | "CASH" | "ASSET" | "STOCK" | "MUTUAL" | "CURRENCY" | "RECEIVABLE" => {
            AccountType::Asset
        }
        "CREDIT" | "LIABILITY" | "PAYABLE" => AccountType::Liability,
        "EQUITY" => AccountType::Equity,
        "INCOME" => AccountType::Income,
        "EXPENSE" => AccountType::Expense,
        "TRADING" => {
            return Err(GnuCashImportError::InvalidData(
                "TRADING accounts are not supported yet".to_string(),
            ));
        }
        other => {
            return Err(GnuCashImportError::InvalidData(format!(
                "unsupported GnuCash account type: {other}"
            )));
        }
    };
    Ok(mapped)
}

fn read_transactions(
    connection: &rusqlite::Connection,
) -> Result<Vec<GnuCashTransaction>, GnuCashImportError> {
    let mut statement = connection.prepare(
        "SELECT t.guid, t.post_date, t.description, c.mnemonic
         FROM transactions t
         JOIN commodities c ON c.guid = t.currency_guid
         ORDER BY t.post_date, t.enter_date, t.guid",
    )?;

    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<String>>(2)?,
            row.get::<_, String>(3)?,
        ))
    })?;

    let mut transactions = Vec::new();
    for row in rows {
        let (guid, post_date, description, currency_mnemonic) = row?;
        let date = parse_gnucash_date(&post_date)?;
        let description = description.unwrap_or_else(|| "(no description)".to_string());
        transactions.push(GnuCashTransaction {
            guid,
            date,
            description,
            currency_mnemonic,
            post_date,
        });
    }
    Ok(transactions)
}

fn read_skipped_splits(
    connection: &rusqlite::Connection,
    tx_guid: &str,
) -> Result<Vec<SkippedSplit>, GnuCashImportError> {
    let mut statement = connection.prepare(
        "SELECT account_guid, value_num, value_denom, quantity_num, quantity_denom
         FROM splits
         WHERE tx_guid = ?1
         ORDER BY guid",
    )?;
    let rows = statement.query_map(params![tx_guid], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, i64>(2)?,
            row.get::<_, i64>(3)?,
            row.get::<_, i64>(4)?,
        ))
    })?;
    let mut splits = Vec::new();
    for row in rows {
        let (account_guid, value_num, value_denom, quantity_num, quantity_denom) = row?;
        splits.push(SkippedSplit {
            account_guid,
            value: format!("{value_num}/{value_denom}"),
            quantity: Some(format!("{quantity_num}/{quantity_denom}")),
        });
    }
    Ok(splits)
}

fn print_skipped(skipped: &SkippedTransaction) {
    eprintln!(
        "Skipping transaction {} ({}): {} {}",
        skipped.guid, skipped.currency, skipped.date, skipped.description
    );
    for split in &skipped.splits {
        eprintln!(
            "  account={} value={} quantity={}",
            split.account_guid,
            split.value,
            split.quantity.as_deref().unwrap_or("-")
        );
    }
    if let Some(price) = &skipped.price {
        eprintln!("  price={price}");
    }
}
fn parse_gnucash_date(value: &str) -> Result<Date, GnuCashImportError> {
    // GnuCash stores post_date as YYYYMMDDHHMMSS or YYYYMMDD...
    let digits: String = value.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() < 8 {
        return Err(GnuCashImportError::InvalidData(format!(
            "invalid GnuCash post_date: {value}"
        )));
    }
    let year: i32 = digits[0..4]
        .parse()
        .map_err(|_| GnuCashImportError::InvalidData(format!("invalid year in {value}")))?;
    let month: u8 = digits[4..6]
        .parse()
        .map_err(|_| GnuCashImportError::InvalidData(format!("invalid month in {value}")))?;
    let day: u8 = digits[6..8]
        .parse()
        .map_err(|_| GnuCashImportError::InvalidData(format!("invalid day in {value}")))?;
    Date::new(year, month, day).map_err(domain)
}

fn read_splits(
    connection: &rusqlite::Connection,
    tx_guid: &str,
    ids_by_guid: &HashMap<String, AccountId>,
) -> Result<Vec<Split>, GnuCashImportError> {
    let mut statement = connection.prepare(
        "SELECT guid, account_guid, value_num, value_denom
         FROM splits
         WHERE tx_guid = ?1
         ORDER BY guid",
    )?;

    let rows = statement.query_map(params![tx_guid], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, i64>(2)?,
            row.get::<_, i64>(3)?,
        ))
    })?;

    let mut splits = Vec::new();
    for row in rows {
        let (guid, account_guid, value_num, value_denom) = row?;
        let account_id = ids_by_guid.get(&account_guid).ok_or_else(|| {
            GnuCashImportError::InvalidData(format!(
                "split {guid} references unknown account {account_guid}"
            ))
        })?;
        let amount = money_from_fraction(value_num, value_denom)?;
        if amount.is_zero() {
            // GnuCash can store zero-value splits (e.g. trading splits). Skip for now?
            // Domain rejects non-positive splits. A zero split carries no movement.
            continue;
        }
        let (direction, amount) = if amount.is_positive() {
            (Direction::Debit, amount)
        } else {
            (Direction::Credit, amount.abs())
        };
        let split = Split::new(SplitId::new(), *account_id, direction, amount).map_err(domain)?;
        splits.push(split);
    }
    Ok(splits)
}

fn unique_account_name(
    base: &str,
    used: &mut std::collections::HashSet<String>,
) -> Result<AccountName, GnuCashImportError> {
    let mut candidate = base.to_string();
    if !used.insert(candidate.to_ascii_lowercase()) {
        let mut n = 2usize;
        loop {
            candidate = format!("{base} ({n})");
            if used.insert(candidate.to_ascii_lowercase()) {
                break;
            }
            n += 1;
        }
    }
    AccountName::new(&candidate).map_err(domain)
}
fn money_from_fraction(num: i64, denom: i64) -> Result<Money, GnuCashImportError> {
    if denom == 0 {
        return Err(GnuCashImportError::InvalidData(
            "split has zero denominator".to_string(),
        ));
    }
    // Convert to cents (minor units). GnuCash value is num/denom in currency units.
    // cents = round(num * 100 / denom) but we should be exact when possible.
    // Use integer arithmetic: cents = num * 100 / denom, require exactness.
    let cents_num = (num as i128)
        .checked_mul(100)
        .ok_or_else(|| GnuCashImportError::InvalidData("amount overflow".to_string()))?;
    let denom128 = denom as i128;
    if cents_num % denom128 != 0 {
        // Non-exact cent conversion (e.g. prices with high precision). Round half away from zero.
        let rounded = if (cents_num >= 0) == (denom128 >= 0) {
            (cents_num + denom128 / 2) / denom128
        } else {
            (cents_num - denom128 / 2) / denom128
        };
        let cents = i64::try_from(rounded)
            .map_err(|_| GnuCashImportError::InvalidData("amount out of range".to_string()))?;
        return Ok(Money::from_cents(cents));
    }
    let cents = cents_num / denom128;
    let cents = i64::try_from(cents)
        .map_err(|_| GnuCashImportError::InvalidData("amount out of range".to_string()))?;
    Ok(Money::from_cents(cents))
}

fn domain(err: impl fmt::Display) -> GnuCashImportError {
    GnuCashImportError::Domain(err.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::in_memory::InMemoryLedger;

    fn gnucash_db(path: &Path) {
        let db = rusqlite::Connection::open(path).unwrap();
        db.execute_batch(
            "CREATE TABLE books (guid TEXT PRIMARY KEY, root_account_guid TEXT, root_template_guid TEXT);
             CREATE TABLE commodities (guid TEXT PRIMARY KEY, namespace TEXT, mnemonic TEXT, fullname TEXT);
             CREATE TABLE accounts (
                guid TEXT PRIMARY KEY, name TEXT, account_type TEXT, commodity_guid TEXT,
                commodity_scu INTEGER, non_std_scu INTEGER, parent_guid TEXT, code TEXT,
                description TEXT, hidden INTEGER, placeholder INTEGER
             );
             CREATE TABLE transactions (
                guid TEXT PRIMARY KEY, currency_guid TEXT, num TEXT, post_date TEXT, enter_date TEXT, description TEXT
             );
             CREATE TABLE splits (
                guid TEXT PRIMARY KEY, tx_guid TEXT, account_guid TEXT, memo TEXT, action TEXT,
                reconcile_state TEXT, reconcile_date TEXT, value_num INTEGER, value_denom INTEGER,
                quantity_num INTEGER, quantity_denom INTEGER
             );
             INSERT INTO commodities VALUES ('c-eur', 'CURRENCY', 'EUR', 'Euro');
             INSERT INTO books VALUES ('b1', 'root', 'tmpl');
             INSERT INTO accounts VALUES ('root', 'Root Account', 'ROOT', 'c-eur', 100, 0, NULL, '', '', 0, 0);
             INSERT INTO accounts VALUES ('a-bank', 'Assets', 'ASSET', 'c-eur', 100, 0, 'root', '', '', 0, 0);
             INSERT INTO accounts VALUES ('a-checking', 'Checking', 'BANK', 'c-eur', 100, 0, 'a-bank', '1000', 'Main checking', 0, 0);
             INSERT INTO accounts VALUES ('a-expense', 'Expenses', 'EXPENSE', 'c-eur', 100, 0, 'root', '', '', 0, 0);
             INSERT INTO accounts VALUES ('a-food', 'Food', 'EXPENSE', 'c-eur', 100, 0, 'a-expense', '', '', 0, 0);
             INSERT INTO transactions VALUES ('t1', 'c-eur', '', '20260203120000', '20260203120000', 'Groceries');
             INSERT INTO splits VALUES ('s1', 't1', 'a-food', '', '', 'n', NULL, 1250, 100, 1250, 100);
             INSERT INTO splits VALUES ('s2', 't1', 'a-checking', '', '', 'n', NULL, -1250, 100, -1250, 100);",
        )
        .unwrap();
    }

    #[test]
    fn imports_a_simple_single_currency_book() {
        let dir = std::env::temp_dir().join("nerecash-gnucash-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("simple-sqlite.gnucash");
        let _ = std::fs::remove_file(&path);
        gnucash_db(&path);

        let mut repo = InMemoryLedger::default();
        let report = import_sqlite(&path, &mut repo).unwrap();

        assert_eq!(report.base_currency, "EUR");
        assert_eq!(report.accounts_imported, 4); // Assets, Checking, Expenses, Food (ROOT skipped)
        assert_eq!(report.skipped_accounts, 1);
        assert_eq!(report.transactions_imported, 1);

        let book = repo.book().unwrap().unwrap();
        assert_eq!(book.base_currency().to_string(), "EUR");

        let accounts = repo.accounts().unwrap();
        assert_eq!(accounts.len(), 4);
        let checking = accounts
            .iter()
            .find(|a| a.name().value() == "Checking")
            .unwrap();
        let assets = accounts
            .iter()
            .find(|a| a.name().value() == "Assets")
            .unwrap();
        assert_eq!(checking.account_type(), AccountType::Asset);
        assert_eq!(checking.code().unwrap().value(), "1000");
        assert_eq!(checking.description().unwrap().value(), "Main checking");
        assert_eq!(checking.parent(), Some(assets.id()));

        let transactions = repo.transactions().unwrap();
        assert_eq!(transactions.len(), 1);
        let tx = &transactions[0];
        assert_eq!(tx.description().value(), "Groceries");
        assert!(!tx.has_imbalance());
        assert_eq!(tx.splits().len(), 2);

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rejects_import_when_book_already_exists() {
        let dir = std::env::temp_dir().join("nerecash-gnucash-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("existing-sqlite.gnucash");
        let _ = std::fs::remove_file(&path);
        gnucash_db(&path);

        let mut repo = InMemoryLedger::default();
        import_sqlite(&path, &mut repo).unwrap();
        let err = import_sqlite(&path, &mut repo).unwrap_err();
        assert!(matches!(err, GnuCashImportError::BookAlreadyExists));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn converts_fractional_amounts_to_cents() {
        assert_eq!(
            money_from_fraction(1250, 100).unwrap(),
            Money::from_cents(1250)
        );
        assert_eq!(
            money_from_fraction(-1250, 100).unwrap(),
            Money::from_cents(-1250)
        );
        assert_eq!(money_from_fraction(1, 1).unwrap(), Money::from_cents(100));
        assert_eq!(money_from_fraction(0, 100).unwrap(), Money::from_cents(0));
    }

    fn gnucash_xml() -> String {
        r#"<?xml version="1.0" encoding="utf-8" ?>
<gnc-v2
     xmlns:gnc="http://www.gnucash.org/XML/gnc"
     xmlns:act="http://www.gnucash.org/XML/act"
     xmlns:book="http://www.gnucash.org/XML/book"
     xmlns:cmdty="http://www.gnucash.org/XML/cmdty"
     xmlns:split="http://www.gnucash.org/XML/split"
     xmlns:trn="http://www.gnucash.org/XML/trn"
     xmlns:ts="http://www.gnucash.org/XML/ts">
<gnc:book version="2.0.0">
  <book:id type="guid">book1</book:id>
  <gnc:commodity version="2.0.0">
    <cmdty:space>CURRENCY</cmdty:space>
    <cmdty:id>EUR</cmdty:id>
  </gnc:commodity>
  <gnc:account version="2.0.0">
    <act:name>Root Account</act:name>
    <act:id type="guid">root</act:id>
    <act:type>ROOT</act:type>
    <act:commodity>
      <cmdty:space>CURRENCY</cmdty:space>
      <cmdty:id>EUR</cmdty:id>
    </act:commodity>
  </gnc:account>
  <gnc:account version="2.0.0">
    <act:name>Assets</act:name>
    <act:id type="guid">a-assets</act:id>
    <act:type>ASSET</act:type>
    <act:commodity><cmdty:space>CURRENCY</cmdty:space><cmdty:id>EUR</cmdty:id></act:commodity>
    <act:parent type="guid">root</act:parent>
  </gnc:account>
  <gnc:account version="2.0.0">
    <act:name>Checking</act:name>
    <act:id type="guid">a-checking</act:id>
    <act:type>BANK</act:type>
    <act:commodity><cmdty:space>CURRENCY</cmdty:space><cmdty:id>EUR</cmdty:id></act:commodity>
    <act:parent type="guid">a-assets</act:parent>
    <act:code>1000</act:code>
    <act:description>Main checking</act:description>
  </gnc:account>
  <gnc:account version="2.0.0">
    <act:name>Food</act:name>
    <act:id type="guid">a-food</act:id>
    <act:type>EXPENSE</act:type>
    <act:commodity><cmdty:space>CURRENCY</cmdty:space><cmdty:id>EUR</cmdty:id></act:commodity>
    <act:parent type="guid">root</act:parent>
  </gnc:account>
  <gnc:transaction version="2.0.0">
    <trn:id type="guid">t1</trn:id>
    <trn:currency><cmdty:space>CURRENCY</cmdty:space><cmdty:id>EUR</cmdty:id></trn:currency>
    <trn:date-posted><ts:date>2026-02-03 12:00:00 +0000</ts:date></trn:date-posted>
    <trn:description>Groceries</trn:description>
    <trn:splits>
      <trn:split>
        <split:id type="guid">s1</split:id>
        <split:value>1250/100</split:value>
        <split:account type="guid">a-food</split:account>
      </trn:split>
      <trn:split>
        <split:id type="guid">s2</split:id>
        <split:value>-1250/100</split:value>
        <split:account type="guid">a-checking</split:account>
      </trn:split>
    </trn:splits>
  </gnc:transaction>
</gnc:book>
</gnc-v2>"#
            .to_string()
    }

    #[test]
    fn imports_gzip_xml_book() {
        use flate2::Compression;
        use flate2::write::GzEncoder;
        use std::io::Write;

        let dir = std::env::temp_dir().join("nerecash-gnucash-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("simple-xml.gnucash");
        let _ = std::fs::remove_file(&path);

        let xml = gnucash_xml();
        let file = File::create(&path).unwrap();
        let mut encoder = GzEncoder::new(file, Compression::default());
        encoder.write_all(xml.as_bytes()).unwrap();
        encoder.finish().unwrap();

        let mut repo = InMemoryLedger::default();
        let report = import_gnucash(&path, &mut repo).unwrap();

        assert_eq!(report.base_currency, "EUR");
        assert_eq!(report.accounts_imported, 3); // Assets, Checking, Food
        assert_eq!(report.skipped_accounts, 1); // ROOT
        assert_eq!(report.transactions_imported, 1);

        let checking = repo
            .accounts()
            .unwrap()
            .into_iter()
            .find(|a| a.name().value() == "Checking")
            .unwrap();
        let assets = repo
            .accounts()
            .unwrap()
            .into_iter()
            .find(|a| a.name().value() == "Assets")
            .unwrap();
        assert_eq!(checking.parent(), Some(assets.id()));
        assert_eq!(checking.code().unwrap().value(), "1000");

        let tx = &repo.transactions().unwrap()[0];
        assert_eq!(tx.description().value(), "Groceries");
        assert!(!tx.has_imbalance());

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn disambiguates_duplicate_account_names() {
        use flate2::Compression;
        use flate2::write::GzEncoder;
        use std::io::Write;

        let xml = r#"<?xml version="1.0" encoding="utf-8" ?>
<gnc-v2 xmlns:gnc="http://www.gnucash.org/XML/gnc"
     xmlns:act="http://www.gnucash.org/XML/act"
     xmlns:book="http://www.gnucash.org/XML/book"
     xmlns:cmdty="http://www.gnucash.org/XML/cmdty"
     xmlns:split="http://www.gnucash.org/XML/split"
     xmlns:trn="http://www.gnucash.org/XML/trn"
     xmlns:ts="http://www.gnucash.org/XML/ts">
<gnc:book version="2.0.0">
  <book:id type="guid">book1</book:id>
  <gnc:account version="2.0.0">
    <act:name>Root Account</act:name><act:id type="guid">root</act:id><act:type>ROOT</act:type>
    <act:commodity><cmdty:space>CURRENCY</cmdty:space><cmdty:id>EUR</cmdty:id></act:commodity>
  </gnc:account>
  <gnc:account version="2.0.0">
    <act:name>Expenses</act:name><act:id type="guid">a-exp</act:id><act:type>EXPENSE</act:type>
    <act:commodity><cmdty:space>CURRENCY</cmdty:space><cmdty:id>EUR</cmdty:id></act:commodity>
    <act:parent type="guid">root</act:parent>
  </gnc:account>
  <gnc:account version="2.0.0">
    <act:name>Business</act:name><act:id type="guid">a-biz</act:id><act:type>EXPENSE</act:type>
    <act:commodity><cmdty:space>CURRENCY</cmdty:space><cmdty:id>EUR</cmdty:id></act:commodity>
    <act:parent type="guid">root</act:parent>
  </gnc:account>
  <gnc:account version="2.0.0">
    <act:name>Food</act:name><act:id type="guid">a-food1</act:id><act:type>EXPENSE</act:type>
    <act:commodity><cmdty:space>CURRENCY</cmdty:space><cmdty:id>EUR</cmdty:id></act:commodity>
    <act:parent type="guid">a-exp</act:parent>
  </gnc:account>
  <gnc:account version="2.0.0">
    <act:name>Food</act:name><act:id type="guid">a-food2</act:id><act:type>EXPENSE</act:type>
    <act:commodity><cmdty:space>CURRENCY</cmdty:space><cmdty:id>EUR</cmdty:id></act:commodity>
    <act:parent type="guid">a-biz</act:parent>
  </gnc:account>
</gnc:book>
</gnc-v2>"#;

        let dir = std::env::temp_dir().join("nerecash-gnucash-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("dupes.gnucash");
        let _ = std::fs::remove_file(&path);
        let file = File::create(&path).unwrap();
        let mut encoder = GzEncoder::new(file, Compression::default());
        encoder.write_all(xml.as_bytes()).unwrap();
        encoder.finish().unwrap();

        let mut repo = InMemoryLedger::default();
        let report = import_gnucash(&path, &mut repo).unwrap();
        assert_eq!(report.accounts_imported, 4);

        let mut names: Vec<String> = repo
            .accounts()
            .unwrap()
            .into_iter()
            .map(|a| a.name().value().to_string())
            .collect();
        names.sort();
        assert!(names.contains(&"Food".to_string()));
        assert!(names.contains(&"Food (2)".to_string()));

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn skips_and_reports_foreign_currency_transactions() {
        use flate2::Compression;
        use flate2::write::GzEncoder;
        use std::io::Write;

        let mut xml = gnucash_xml();
        let usd_tx = r#"  <gnc:transaction version="2.0.0">
    <trn:id type="guid">t-usd</trn:id>
    <trn:currency><cmdty:space>CURRENCY</cmdty:space><cmdty:id>USD</cmdty:id></trn:currency>
    <trn:date-posted><ts:date>2026-02-04 12:00:00 +0000</ts:date></trn:date-posted>
    <trn:description>Hotel in New York</trn:description>
    <trn:price>1/1</trn:price>
    <trn:splits>
      <trn:split>
        <split:id type="guid">s3</split:id>
        <split:value>10000/100</split:value>
        <split:quantity>8500/100</split:quantity>
        <split:account type="guid">a-food</split:account>
      </trn:split>
      <trn:split>
        <split:id type="guid">s4</split:id>
        <split:value>-10000/100</split:value>
        <split:quantity>-8500/100</split:quantity>
        <split:account type="guid">a-checking</split:account>
      </trn:split>
    </trn:splits>
  </gnc:transaction>
</gnc:book>
</gnc-v2>"#;
        let pos = xml.find("</gnc:book>").unwrap();
        xml.truncate(pos);
        xml.push_str(usd_tx);

        let dir = std::env::temp_dir().join("nerecash-gnucash-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("usd.gnucash");
        let _ = std::fs::remove_file(&path);
        let file = File::create(&path).unwrap();
        let mut encoder = GzEncoder::new(file, Compression::default());
        encoder.write_all(xml.as_bytes()).unwrap();
        encoder.finish().unwrap();

        let mut repo = InMemoryLedger::default();
        let report = import_gnucash(&path, &mut repo).unwrap();
        assert_eq!(report.transactions_imported, 1);
        assert_eq!(report.skipped_transactions.len(), 1);
        let skipped = &report.skipped_transactions[0];
        assert_eq!(skipped.guid, "t-usd");
        assert_eq!(skipped.currency, "USD");
        assert_eq!(skipped.description, "Hotel in New York");
        assert_eq!(skipped.price.as_deref(), Some("1/1"));
        assert_eq!(skipped.splits.len(), 2);
        assert_eq!(skipped.splits[0].quantity.as_deref(), Some("8500/100"));
        assert_eq!(repo.transactions().unwrap().len(), 1);

        let _ = std::fs::remove_file(&path);
    }
}
