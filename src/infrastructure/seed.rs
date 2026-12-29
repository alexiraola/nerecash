use std::error::Error;
use std::str::FromStr;

use crate::application::ledger::{Ledger, NewAccount, SplitInput};
use crate::application::ports::LedgerRepository;
use crate::domain::account::account_name::AccountName;
use crate::domain::account::account_type::AccountType;
use crate::domain::book::book_name::BookName;
use crate::domain::currency::Currency;
use crate::domain::date::Date;
use crate::domain::money::Money;
use crate::domain::transaction::direction::Direction;
use crate::domain::transaction::transaction_description::TransactionDescription;

/// Loads a small demo book in EUR, including one transaction with a pending
/// split so the derived imbalance is visible from the start.
///
/// Does nothing when the ledger already has a book.
pub fn seed<R: LedgerRepository>(ledger: &mut Ledger<'_, R>) -> Result<(), Box<dyn Error>> {
    if ledger.book()?.is_some() {
        return Ok(());
    }

    ledger.create_book(BookName::new("Personal")?, Currency::new("EUR")?)?;

    seed_account(ledger, "Checking", "asset")?;
    seed_account(ledger, "Groceries", "expense")?;
    seed_account(ledger, "Salary", "income")?;
    seed_account(ledger, "Dining", "expense")?;

    ledger.add_transaction(
        Date::new(2026, 12, 1)?,
        TransactionDescription::new("Salary")?,
        vec![
            seed_split("Checking", "debit", 250_000)?,
            seed_split("Salary", "credit", 250_000)?,
        ],
    )?;

    ledger.add_transaction(
        Date::new(2026, 12, 5)?,
        TransactionDescription::new("Weekly groceries")?,
        vec![
            seed_split("Groceries", "debit", 4_830)?,
            seed_split("Checking", "credit", 4_830)?,
        ],
    )?;

    ledger.add_transaction(
        Date::new(2026, 12, 10)?,
        TransactionDescription::new("Coffee (pending)")?,
        vec![seed_split("Dining", "debit", 350)?],
    )?;

    Ok(())
}

fn seed_account<R: LedgerRepository>(
    ledger: &mut Ledger<'_, R>,
    name: &str,
    account_type: &str,
) -> Result<(), Box<dyn Error>> {
    ledger.create_account(NewAccount {
        code: None,
        name: AccountName::new(name)?,
        description: None,
        parent: None,
        account_type: AccountType::from_str(account_type)?,
    })?;
    Ok(())
}

fn seed_split(name: &str, direction: &str, cents: i64) -> Result<SplitInput, Box<dyn Error>> {
    Ok(SplitInput {
        account_name: AccountName::new(name)?,
        direction: Direction::from_str(direction)?,
        amount: Money::from_cents(cents),
    })
}
