use std::env;
use std::error::Error;
use std::io;

use nerecash::application::ledger::Ledger;
use nerecash::infrastructure::cli;
use nerecash::infrastructure::seed::seed;
use nerecash::infrastructure::sqlite::SqliteLedger;

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| "nerecash.sqlite".to_string());
    let mut repository = SqliteLedger::open(&path)?;
    let mut ledger = Ledger::new(&mut repository);
    seed(&mut ledger)?;

    cli::run(io::stdin().lock(), io::stdout(), &mut ledger)?;
    Ok(())
}
