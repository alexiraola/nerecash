use serde::{Deserialize, Serialize};

use nerecash::application::RepositoryError;
use nerecash::application::ledger::{
    AccountBalance, AccountStatement, ApplicationError, TransactionDestination,
};
use nerecash::domain::account::account_type::AccountType;

#[derive(Debug, Clone, Serialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

impl ApiError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new("internal", message)
    }

    pub fn from_repository(err: RepositoryError) -> Self {
        match &err {
            RepositoryError::Storage(_) => Self::new("storage", err.to_string()),
            RepositoryError::InvalidData(_) => Self::new("invalid_data", err.to_string()),
        }
    }

    pub fn from_application(err: ApplicationError) -> Self {
        let code = match &err {
            ApplicationError::NoBook => "no_book",
            ApplicationError::BookAlreadyExists => "book_already_exists",
            ApplicationError::DuplicateAccountName(_) => "duplicate_account_name",
            ApplicationError::ReservedAccountName(_) => "reserved_account_name",
            ApplicationError::UnknownAccount(_) => "unknown_account",
            ApplicationError::AccountNotFound => "account_not_found",
            ApplicationError::TransactionNotFound => "transaction_not_found",
            ApplicationError::SplitNotFound => "split_not_found",
            ApplicationError::BalanceOverflow => "balance_overflow",
            ApplicationError::Transaction(_) => "invalid_transaction",
            ApplicationError::Repository(repo) => match repo {
                RepositoryError::Storage(_) => "storage",
                RepositoryError::InvalidData(_) => "invalid_data",
            },
        };
        Self::new(code, err.to_string())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AccountsView {
    pub base_currency: String,
    pub accounts: Vec<AccountRow>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AccountRow {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub account_type: String,
    pub normal_balance: String,
    pub balance_cents: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateAccountInput {
    pub name: String,
    pub code: Option<String>,
    pub description: Option<String>,
    pub parent_id: Option<String>,
    pub account_type: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AccountStatementView {
    pub account_name: String,
    pub base_currency: String,
    pub entries: Vec<AccountStatementEntryRow>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AccountStatementEntryRow {
    pub transaction_id: String,
    pub date: String,
    pub description: String,
    pub destination: String,
    pub direction: String,
    pub amount_cents: i64,
    pub balance_cents: i64,
}

impl AccountsView {
    pub fn from(base_currency: &str, balances: Vec<AccountBalance>) -> Self {
        let accounts = balances
            .into_iter()
            .map(|entry| AccountRow {
                id: entry.account.id().to_string(),
                name: entry.account.name().value().to_string(),
                parent_id: entry.account.parent().map(|id| id.to_string()),
                account_type: account_type_name(entry.account.account_type()).to_string(),
                normal_balance: normal_balance_name(entry.account.account_type()).to_string(),
                balance_cents: entry.balance.cents(),
            })
            .collect();

        Self {
            base_currency: base_currency.to_string(),
            accounts,
        }
    }
}

impl AccountStatementView {
    pub fn from_statement(statement: AccountStatement) -> Self {
        let entries = statement
            .entries
            .into_iter()
            .map(|entry| AccountStatementEntryRow {
                transaction_id: entry.transaction_id.to_string(),
                date: entry.date.to_string(),
                description: entry.description.value().to_string(),
                destination: match entry.destination {
                    TransactionDestination::Account(name) => name.value().to_string(),
                    TransactionDestination::Multiple => "[Split]".to_string(),
                    TransactionDestination::Pending => "Pending".to_string(),
                },
                direction: match entry.direction {
                    nerecash::domain::transaction::direction::Direction::Debit => {
                        "debit".to_string()
                    }
                    nerecash::domain::transaction::direction::Direction::Credit => {
                        "credit".to_string()
                    }
                },
                amount_cents: entry.amount.cents(),
                balance_cents: entry.balance.cents(),
            })
            .collect();

        Self {
            account_name: statement.account_name.value().to_string(),
            base_currency: statement.base_currency.code().to_string(),
            entries,
        }
    }
}

pub(crate) fn account_type_name(account_type: AccountType) -> &'static str {
    match account_type {
        AccountType::Asset => "asset",
        AccountType::Liability => "liability",
        AccountType::Equity => "equity",
        AccountType::Income => "income",
        AccountType::Expense => "expense",
    }
}

pub(crate) fn normal_balance_name(account_type: AccountType) -> &'static str {
    match account_type.normal_balance() {
        nerecash::domain::account::account_type::NormalBalance::Debit => "debit",
        nerecash::domain::account::account_type::NormalBalance::Credit => "credit",
    }
}
