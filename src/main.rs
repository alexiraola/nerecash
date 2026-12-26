use std::env;
use std::error::Error;
use std::fs;
use std::io;
use std::path::PathBuf;

use nerecash::application::ledger::Ledger;
use nerecash::infrastructure::cli;
use nerecash::infrastructure::gnucash;
use nerecash::infrastructure::seed::seed;
use nerecash::infrastructure::sqlite::SqliteLedger;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    match args.get(1).map(String::as_str) {
        Some("sync") => {
            let source = args
                .get(2)
                .ok_or("usage: nerecash sync <gnucash-file> [sqlite-path]")?;
            let db_path = args
                .get(3)
                .cloned()
                .unwrap_or_else(|| "nerecash.sqlite".to_string());
            sync_gnucash(source, &db_path)
        }
        _ => {
            let path = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| "nerecash.sqlite".to_string());
            run_cli(&path)
        }
    }
}

fn sync_gnucash(source: &str, db_path: &str) -> Result<(), Box<dyn Error>> {
    let db = PathBuf::from(db_path);
    for suffix in ["", "-wal", "-shm"] {
        let mut name = db.as_os_str().to_os_string();
        name.push(suffix);
        let path = PathBuf::from(name);
        if path.exists() {
            fs::remove_file(path)?;
        }
    }

    let mut repository = SqliteLedger::open(&db)?;
    let report = gnucash::import_gnucash(source, &mut repository)?;

    println!("Imported GnuCash book into {}", db.display());
    println!("Book: {} ({})", report.book_name, report.base_currency);
    println!("Accounts: {}", report.accounts_imported);
    println!("Transactions: {}", report.transactions_imported);
    println!("Skipped accounts: {}", report.skipped_accounts);
    println!(
        "Skipped transactions: {}",
        report.skipped_transactions.len()
    );
    Ok(())
}

fn run_cli(path: &str) -> Result<(), Box<dyn Error>> {
    let mut repository = SqliteLedger::open(path)?;
    let mut ledger = Ledger::new(&mut repository);
    seed(&mut ledger)?;

    cli::run(io::stdin().lock(), io::stdout(), &mut ledger)?;
    Ok(())
}
