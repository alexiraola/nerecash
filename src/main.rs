use std::error::Error;
use std::io;

use nerecash::application::ledger::Ledger;
use nerecash::infrastructure::cli;
use nerecash::infrastructure::in_memory::InMemoryLedger;
use nerecash::infrastructure::seed::seed;

fn main() -> Result<(), Box<dyn Error>> {
    let mut repository = InMemoryLedger::default();
    let mut ledger = Ledger::new(&mut repository);
    seed(&mut ledger)?;

    cli::run(io::stdin().lock(), io::stdout(), &mut ledger)?;
    Ok(())
}
