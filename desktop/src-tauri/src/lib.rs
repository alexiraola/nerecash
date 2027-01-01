mod dto;

use std::str::FromStr;
use std::sync::Mutex;

use nerecash::application::ledger::{Ledger, NewAccount};
use nerecash::domain::account::account_code::AccountCode;
use nerecash::domain::account::account_description::AccountDescription;
use nerecash::domain::account::account_id::AccountId;
use nerecash::domain::account::account_name::AccountName;
use nerecash::domain::account::account_type::AccountType;
use nerecash::infrastructure::sqlite::SqliteLedger;
use tauri::State;

struct AppState {
    repo: Mutex<SqliteLedger>,
}

#[tauri::command]
fn list_accounts(state: State<'_, AppState>) -> Result<dto::AccountsView, dto::ApiError> {
    let mut repo = state
        .repo
        .lock()
        .map_err(|_| dto::ApiError::internal("repository lock poisoned"))?;
    let ledger = Ledger::new(&mut *repo);
    let book = ledger
        .book()
        .map_err(dto::ApiError::from_repository)?
        .ok_or_else(|| dto::ApiError::new("no_book", "No book has been created"))?;
    let balances = ledger
        .account_balances()
        .map_err(dto::ApiError::from_application)?;
    Ok(dto::AccountsView::from(
        book.base_currency().code(),
        balances,
    ))
}

#[tauri::command]
fn create_account(
    state: State<'_, AppState>,
    input: dto::CreateAccountInput,
) -> Result<dto::AccountRow, dto::ApiError> {
    let name = AccountName::new(input.name)
        .map_err(|e| dto::ApiError::new("invalid_account_name", e.to_string()))?;
    let code = match input.code.filter(|v| !v.trim().is_empty()) {
        Some(value) => Some(
            AccountCode::new(value)
                .map_err(|e| dto::ApiError::new("invalid_account_code", e.to_string()))?,
        ),
        None => None,
    };
    let description = match input.description.filter(|v| !v.trim().is_empty()) {
        Some(value) => Some(
            AccountDescription::new(value)
                .map_err(|e| dto::ApiError::new("invalid_account_description", e.to_string()))?,
        ),
        None => None,
    };
    let parent = match input.parent_id.filter(|v| !v.trim().is_empty()) {
        Some(value) => Some(
            AccountId::from_str(&value)
                .map_err(|e| dto::ApiError::new("invalid_account_id", e.to_string()))?,
        ),
        None => None,
    };
    let account_type = AccountType::from_str(&input.account_type)
        .map_err(|e| dto::ApiError::new("invalid_account_type", e.to_string()))?;

    let mut repo = state
        .repo
        .lock()
        .map_err(|_| dto::ApiError::internal("repository lock poisoned"))?;
    let mut ledger = Ledger::new(&mut *repo);
    let account = ledger
        .create_account(NewAccount {
            code,
            name,
            description,
            parent,
            account_type,
        })
        .map_err(dto::ApiError::from_application)?;

    Ok(dto::AccountRow {
        id: account.id().to_string(),
        name: account.name().value().to_string(),
        parent_id: account.parent().map(|id| id.to_string()),
        account_type: dto::account_type_name(account.account_type()).to_string(),
        normal_balance: dto::normal_balance_name(account.account_type()).to_string(),
        balance_cents: 0,
    })
}

#[tauri::command]
fn list_account_statement(
    state: State<'_, AppState>,
    account_name: String,
) -> Result<dto::AccountStatementView, dto::ApiError> {
    let name = AccountName::new(account_name)
        .map_err(|e| dto::ApiError::new("invalid_account_name", e.to_string()))?;
    let mut repo = state
        .repo
        .lock()
        .map_err(|_| dto::ApiError::internal("repository lock poisoned"))?;
    let ledger = Ledger::new(&mut *repo);
    let statement = ledger
        .account_statement(&name)
        .map_err(dto::ApiError::from_application)?;
    Ok(dto::AccountStatementView::from_statement(statement))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let db_path = std::env::var("NERECASH_DB").unwrap_or_else(|_| "nerecash.sqlite".to_string());
    let mut repository = SqliteLedger::open(&db_path).expect("failed to open database");
    {
        let mut ledger = Ledger::new(&mut repository);
        nerecash::infrastructure::seed::seed(&mut ledger).expect("failed to seed database");
    }

    tauri::Builder::default()
        .manage(AppState {
            repo: Mutex::new(repository),
        })
        .invoke_handler(tauri::generate_handler![
            list_accounts,
            create_account,
            list_account_statement
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
