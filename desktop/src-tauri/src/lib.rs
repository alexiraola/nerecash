mod dto;

use std::sync::Mutex;

use nerecash::application::ledger::Ledger;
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
        .invoke_handler(tauri::generate_handler![list_accounts])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
