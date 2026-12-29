use std::collections::HashSet;
use std::io::{self, BufRead, Write};
use std::str::FromStr;

use crate::application::ledger::{
    AccountBalance, AccountStatement, Ledger, NewAccount, PENDING_ACCOUNT_NAME, PendingStatement,
    SplitAccount, SplitInput, TransactionDestination, TransactionStatement,
    is_pending_account_name,
};
use crate::application::ports::LedgerRepository;
use crate::domain::account::account_id::AccountId;
use crate::domain::account::account_name::AccountName;
use crate::domain::account::account_type::{AccountType, NormalBalance};
use crate::domain::date::Date;
use crate::domain::money::Money;
use crate::domain::transaction::direction::Direction;
use crate::domain::transaction::split_id::SplitId;
use crate::domain::transaction::transaction::Transaction;
use crate::domain::transaction::transaction_description::TransactionDescription;
use crate::domain::transaction::transaction_id::TransactionId;

const HELP: &str = "\
Commands:
  list accounts
  list account <name>
  list account Pending
  list transaction <transaction-id>
  add account <name> <asset|liability|equity|income|expense>
  add transaction <YYYY-MM-DD> <description> <account> <debit|credit> <amount> [...]
  edit split <split-id> <debit|credit> <amount>
  edit split <split-id> account <name>
  help
  quit";

const ADD_ACCOUNT_USAGE: &str = "usage: add account <name> <asset|liability|equity|income|expense>";

const ADD_TRANSACTION_USAGE: &str = "usage: add transaction <YYYY-MM-DD> <description> \
    <account> <debit|credit> <amount> [<account> <debit|credit> <amount> ...]";

const EDIT_SPLIT_USAGE: &str =
    "usage: edit split <split-id> <debit|credit> <amount> | edit split <split-id> account <name>";

/// Runs a simple line-oriented REPL over any input and output.
pub fn run<R: BufRead, W: Write, S: LedgerRepository>(
    input: R,
    mut output: W,
    ledger: &mut Ledger<'_, S>,
) -> io::Result<()> {
    if let Some(book) = ledger.book().map_err(io::Error::other)? {
        writeln!(output, "Book: {} ({})", book.name(), book.base_currency())?;
    }
    writeln!(output, "Type 'help' for commands, 'quit' to exit.")?;

    for line in input.lines() {
        let line = line?;
        match execute(ledger, &line) {
            Ok(Some(message)) => {
                if !message.is_empty() {
                    writeln!(output, "{message}")?;
                }
            }
            Ok(None) => break,
            Err(err) => writeln!(output, "error: {err}")?,
        }
    }

    Ok(())
}

/// Executes one command, returning `None` when the REPL should exit.
fn execute<S: LedgerRepository>(
    ledger: &mut Ledger<'_, S>,
    line: &str,
) -> Result<Option<String>, String> {
    let tokens = tokenize(line)?;
    match tokens.first().map(String::as_str) {
        None => Ok(Some(String::new())),
        Some("help") => Ok(Some(HELP.to_string())),
        Some("quit") | Some("exit") => Ok(None),
        Some("list") => list(ledger, &tokens),
        Some("add") => add(ledger, &tokens),
        Some("edit") => edit(ledger, &tokens),
        Some(other) => Err(format!("unknown command: {other} (type 'help')")),
    }
}

fn list<S: LedgerRepository>(
    ledger: &mut Ledger<'_, S>,
    tokens: &[String],
) -> Result<Option<String>, String> {
    match tokens.get(1).map(String::as_str) {
        Some("accounts") if tokens.len() == 2 => Ok(Some(
            format_accounts(ledger).map_err(|err| err.to_string())?,
        )),
        Some("account") if tokens.len() == 3 => {
            if is_pending_account_name(&tokens[2]) {
                let statement = ledger.pending_statement().map_err(|err| err.to_string())?;
                return Ok(Some(format_pending_statement(&statement)));
            }
            let name = AccountName::new(&tokens[2]).map_err(|err| err.to_string())?;
            let statement = ledger
                .account_statement(&name)
                .map_err(|err| err.to_string())?;
            Ok(Some(format_account_statement(&statement)))
        }
        Some("transaction") if tokens.len() == 3 => {
            let id = TransactionId::from_str(&tokens[2])
                .map_err(|err| format!("invalid transaction id: {err}"))?;
            let statement = ledger
                .transaction_statement(id)
                .map_err(|err| err.to_string())?;
            Ok(Some(format_transaction_statement(&statement)))
        }
        _ => Err(
            "usage: list accounts | list account <name> | list transaction <transaction-id>"
                .to_string(),
        ),
    }
}

fn add<S: LedgerRepository>(
    ledger: &mut Ledger<'_, S>,
    tokens: &[String],
) -> Result<Option<String>, String> {
    match tokens.get(1).map(String::as_str) {
        Some("account") => add_account(ledger, tokens),
        Some("transaction") => add_transaction(ledger, tokens),
        _ => Err(format!("{ADD_ACCOUNT_USAGE} | {ADD_TRANSACTION_USAGE}")),
    }
}

fn add_account<S: LedgerRepository>(
    ledger: &mut Ledger<'_, S>,
    tokens: &[String],
) -> Result<Option<String>, String> {
    if tokens.len() != 4 {
        return Err(ADD_ACCOUNT_USAGE.to_string());
    }

    let name = AccountName::new(&tokens[2]).map_err(|err| err.to_string())?;
    let account_type = AccountType::from_str(&tokens[3]).map_err(|err| err.to_string())?;
    let account = ledger
        .create_account(NewAccount {
            code: None,
            name,
            description: None,
            parent: None,
            account_type,
        })
        .map_err(|err| err.to_string())?;

    Ok(Some(format!(
        "added account {} ({})",
        account.name(),
        account.account_type()
    )))
}

fn add_transaction<S: LedgerRepository>(
    ledger: &mut Ledger<'_, S>,
    tokens: &[String],
) -> Result<Option<String>, String> {
    let rest = &tokens[2..];
    if rest.len() < 5 || !(rest.len() - 2).is_multiple_of(3) {
        return Err(ADD_TRANSACTION_USAGE.to_string());
    }

    let date = Date::from_str(&rest[0]).map_err(|err| err.to_string())?;
    let description = TransactionDescription::new(&rest[1]).map_err(|err| err.to_string())?;
    let mut splits = Vec::with_capacity((rest.len() - 2) / 3);
    for chunk in rest[2..].chunks_exact(3) {
        splits.push(SplitInput {
            account_name: AccountName::new(&chunk[0]).map_err(|err| err.to_string())?,
            direction: Direction::from_str(&chunk[1]).map_err(|err| err.to_string())?,
            amount: Money::from_str(&chunk[2]).map_err(|err| err.to_string())?,
        });
    }

    let transaction = ledger
        .add_transaction(date, description, splits)
        .map_err(|err| err.to_string())?;

    let subject = format!("{} {}", transaction.date(), transaction.description());
    Ok(Some(describe_change(
        "added transaction",
        &subject,
        &transaction,
    )))
}

fn edit<S: LedgerRepository>(
    ledger: &mut Ledger<'_, S>,
    tokens: &[String],
) -> Result<Option<String>, String> {
    match tokens.get(1).map(String::as_str) {
        Some("split") => edit_split(ledger, tokens),
        _ => Err(EDIT_SPLIT_USAGE.to_string()),
    }
}

fn edit_split<S: LedgerRepository>(
    ledger: &mut Ledger<'_, S>,
    tokens: &[String],
) -> Result<Option<String>, String> {
    if tokens.len() != 5 {
        return Err(EDIT_SPLIT_USAGE.to_string());
    }

    let split_id =
        SplitId::from_str(&tokens[2]).map_err(|err| format!("invalid split id: {err}"))?;
    let transaction = if tokens[3] == "account" {
        let name = AccountName::new(&tokens[4]).map_err(|err| err.to_string())?;
        ledger
            .set_split_account(split_id, &name)
            .map_err(|err| err.to_string())?
    } else {
        let direction = Direction::from_str(&tokens[3]).map_err(|err| err.to_string())?;
        let amount = Money::from_str(&tokens[4]).map_err(|err| err.to_string())?;
        ledger
            .update_split(split_id, direction, amount)
            .map_err(|err| err.to_string())?
    };

    let subject = format!(
        "{split_id} ({} {})",
        transaction.date(),
        transaction.description()
    );
    Ok(Some(describe_change(
        "updated split",
        &subject,
        &transaction,
    )))
}

fn describe_change(action: &str, subject: &str, transaction: &Transaction) -> String {
    let mut message = format!("{action} {subject}");
    if let Some(imbalance) = transaction.imbalance() {
        message.push_str(&format!(
            " [pending {} {}]",
            imbalance.direction(),
            imbalance.amount()
        ));
    }
    message
}

fn format_accounts<S: LedgerRepository>(ledger: &Ledger<'_, S>) -> Result<String, String> {
    let balances = ledger.account_balances().map_err(|err| err.to_string())?;
    let headers = [
        ("ACCOUNT", Align::Left),
        ("TYPE", Align::Left),
        ("BALANCE", Align::Right),
    ];
    let rows = account_tree_rows(&balances);
    Ok(render_table(&headers, &rows))
}

fn account_tree_rows(balances: &[AccountBalance]) -> Vec<Vec<String>> {
    fn children_of(parent: AccountId, balances: &[AccountBalance]) -> Vec<&AccountBalance> {
        balances
            .iter()
            .filter(|balance| balance.account.parent() == Some(parent))
            .collect()
    }

    fn walk(
        item: &AccountBalance,
        balances: &[AccountBalance],
        depth: usize,
        visited: &mut HashSet<AccountId>,
        rows: &mut Vec<Vec<String>>,
    ) {
        let id = item.account.id();
        if !visited.insert(id) {
            return;
        }
        let indent = "  ".repeat(depth);
        rows.push(vec![
            format!("{indent}{}", item.account.name().value()),
            item.account.account_type().to_string(),
            display_balance(item.balance, item.account.account_type()).to_string(),
        ]);
        for child in children_of(id, balances) {
            walk(child, balances, depth + 1, visited, rows);
        }
    }

    let mut rows = Vec::with_capacity(balances.len());
    let mut visited = HashSet::new();
    let ids: HashSet<AccountId> = balances
        .iter()
        .map(|balance| balance.account.id())
        .collect();

    for item in balances {
        let is_root = match item.account.parent() {
            None => true,
            Some(parent) => !ids.contains(&parent),
        };
        if is_root {
            walk(item, balances, 0, &mut visited, &mut rows);
        }
    }

    for item in balances {
        if !visited.contains(&item.account.id()) {
            walk(item, balances, 0, &mut visited, &mut rows);
        }
    }

    rows
}

fn format_account_statement(statement: &AccountStatement) -> String {
    let headers = [
        ("DATE", Align::Left),
        ("DESCRIPTION", Align::Left),
        ("DESTINATION", Align::Left),
        ("DEBIT", Align::Right),
        ("CREDIT", Align::Right),
        ("BALANCE", Align::Right),
        ("TX ID", Align::Left),
    ];
    let rows = statement
        .entries
        .iter()
        .map(|entry| {
            vec![
                entry.date.to_string(),
                entry.description.to_string(),
                destination_label(&entry.destination),
                movement_cell(entry.direction, Direction::Debit, entry.amount),
                movement_cell(entry.direction, Direction::Credit, entry.amount),
                display_balance(entry.balance, statement.account_type).to_string(),
                entry.transaction_id.to_string(),
            ]
        })
        .collect::<Vec<_>>();

    format!(
        "Account: {} ({}) [{}]\n{}",
        statement.account_name,
        statement.account_type,
        statement.base_currency,
        render_table(&headers, &rows)
    )
}

fn format_pending_statement(statement: &PendingStatement) -> String {
    let headers = [
        ("DATE", Align::Left),
        ("DESCRIPTION", Align::Left),
        ("DEBIT", Align::Right),
        ("CREDIT", Align::Right),
        ("BALANCE", Align::Right),
        ("TX ID", Align::Left),
    ];
    let rows = statement
        .entries
        .iter()
        .map(|entry| {
            vec![
                entry.date.to_string(),
                entry.description.to_string(),
                movement_cell(entry.direction, Direction::Debit, entry.amount),
                movement_cell(entry.direction, Direction::Credit, entry.amount),
                entry.balance.to_string(),
                entry.transaction_id.to_string(),
            ]
        })
        .collect::<Vec<_>>();

    format!(
        "Account: {PENDING_ACCOUNT_NAME} (virtual) [{}]\n{}",
        statement.base_currency,
        render_table(&headers, &rows)
    )
}

fn format_transaction_statement(statement: &TransactionStatement) -> String {
    let headers = [
        ("ACCOUNT", Align::Left),
        ("SPLIT ID", Align::Left),
        ("DEBIT", Align::Right),
        ("CREDIT", Align::Right),
    ];
    let rows = statement
        .splits
        .iter()
        .map(|split| {
            vec![
                match &split.account {
                    SplitAccount::Account(name) => name.value().to_string(),
                    SplitAccount::Pending => PENDING_ACCOUNT_NAME.to_string(),
                },
                split
                    .split_id
                    .map(|id| id.to_string())
                    .unwrap_or_else(|| "pending".to_string()),
                movement_cell(split.direction, Direction::Debit, split.amount),
                movement_cell(split.direction, Direction::Credit, split.amount),
            ]
        })
        .collect::<Vec<_>>();

    format!(
        "Transaction: {} {} [{}]\n{}",
        statement.date,
        statement.description,
        statement.base_currency,
        render_table(&headers, &rows)
    )
}

fn destination_label(destination: &TransactionDestination) -> String {
    match destination {
        TransactionDestination::Account(name) => name.value().to_string(),
        TransactionDestination::Multiple => "*".to_string(),
        TransactionDestination::Pending => PENDING_ACCOUNT_NAME.to_string(),
    }
}

/// Presents a debit-minus-credit balance with the sign of the account's normal
/// side, so a normal balance is positive for every account type.
fn display_balance(balance: Money, account_type: AccountType) -> Money {
    match account_type.normal_balance() {
        NormalBalance::Debit => balance,
        NormalBalance::Credit => -balance,
    }
}

fn movement_cell(direction: Direction, column: Direction, amount: Money) -> String {
    if direction == column {
        amount.to_string()
    } else {
        String::new()
    }
}

#[derive(Clone, Copy)]
enum Align {
    Left,
    Right,
}

fn render_table(headers: &[(&str, Align)], rows: &[Vec<String>]) -> String {
    let mut widths: Vec<usize> = headers.iter().map(|(title, _)| title.len()).collect();
    for row in rows {
        for (index, cell) in row.iter().enumerate() {
            widths[index] = widths[index].max(cell.len());
        }
    }

    let titles: Vec<&str> = headers.iter().map(|(title, _)| *title).collect();
    let alignments: Vec<Align> = headers.iter().map(|(_, align)| *align).collect();
    let mut out = format_border(&widths, ('┌', '┬', '┐'));
    out.push('\n');
    out.push_str(&format_row(&titles, &alignments, &widths));
    out.push('\n');
    out.push_str(&format_border(&widths, ('├', '┼', '┤')));
    for row in rows {
        out.push('\n');
        out.push_str(&format_row(row, &alignments, &widths));
    }
    out.push('\n');
    out.push_str(&format_border(&widths, ('└', '┴', '┘')));
    out
}

fn format_border(widths: &[usize], corners: (char, char, char)) -> String {
    let (left, middle, right) = corners;
    let cells = widths
        .iter()
        .map(|width| "─".repeat(width + 2))
        .collect::<Vec<_>>();
    format!("{left}{}{right}", cells.join(&middle.to_string()))
}

fn format_row(cells: &[impl AsRef<str>], alignments: &[Align], widths: &[usize]) -> String {
    let cells = cells
        .iter()
        .zip(alignments.iter().zip(widths.iter()))
        .map(|(cell, (align, width))| match align {
            Align::Left => format!("{:<width$}", cell.as_ref(), width = width),
            Align::Right => format!("{:>width$}", cell.as_ref(), width = width),
        })
        .collect::<Vec<_>>();
    format!("│ {} │", cells.join(" │ "))
}

/// Splits a command line on whitespace, allowing double-quoted arguments.
fn tokenize(line: &str) -> Result<Vec<String>, String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut started = false;

    for ch in line.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                started = true;
            }
            c if c.is_whitespace() && !in_quotes => {
                if started {
                    tokens.push(std::mem::take(&mut current));
                    started = false;
                }
            }
            c => {
                current.push(c);
                started = true;
            }
        }
    }

    if in_quotes {
        return Err("unterminated quote".to_string());
    }
    if started {
        tokens.push(current);
    }
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_accounts_as_tree_with_balances() {
        use crate::domain::account::account::Account;
        use crate::domain::timestamp::Timestamp;

        let root_id = AccountId::new();
        let root = Account::new(
            root_id,
            None,
            AccountName::new("Assets").unwrap(),
            None,
            None,
            AccountType::Asset,
            Timestamp::from_unix_seconds(0),
        );
        let child = Account::new(
            AccountId::new(),
            None,
            AccountName::new("Checking").unwrap(),
            None,
            Some(root_id),
            AccountType::Asset,
            Timestamp::from_unix_seconds(0),
        );
        let other = Account::new(
            AccountId::new(),
            None,
            AccountName::new("Groceries").unwrap(),
            None,
            None,
            AccountType::Expense,
            Timestamp::from_unix_seconds(0),
        );
        let income = Account::new(
            AccountId::new(),
            None,
            AccountName::new("Salary").unwrap(),
            None,
            None,
            AccountType::Income,
            Timestamp::from_unix_seconds(0),
        );

        let rows = account_tree_rows(&[
            AccountBalance {
                account: root,
                balance: Money::from_cents(1000),
            },
            AccountBalance {
                account: child,
                balance: Money::from_cents(1000),
            },
            AccountBalance {
                account: other,
                balance: Money::from_cents(-500),
            },
            AccountBalance {
                account: income,
                balance: Money::from_cents(-250_000),
            },
        ]);

        assert_eq!(
            rows,
            vec![
                vec![
                    "Assets".to_string(),
                    "asset".to_string(),
                    "10.00".to_string()
                ],
                vec![
                    "  Checking".to_string(),
                    "asset".to_string(),
                    "10.00".to_string()
                ],
                vec![
                    "Groceries".to_string(),
                    "expense".to_string(),
                    "-5.00".to_string()
                ],
                vec![
                    "Salary".to_string(),
                    "income".to_string(),
                    "2500.00".to_string()
                ],
            ]
        );
    }

    #[test]
    fn presents_credit_normal_balances_as_positive() {
        let balance = Money::from_cents(-250_000);
        assert_eq!(
            display_balance(balance, AccountType::Asset),
            Money::from_cents(-250_000)
        );
        assert_eq!(
            display_balance(balance, AccountType::Expense),
            Money::from_cents(-250_000)
        );
        for account_type in [
            AccountType::Liability,
            AccountType::Equity,
            AccountType::Income,
        ] {
            assert_eq!(
                display_balance(balance, account_type),
                Money::from_cents(250_000)
            );
        }
    }

    #[test]
    fn tokenizes_quoted_descriptions() {
        assert_eq!(
            tokenize("add transaction 2026-12-20 \"Coffee and cake\" Dining debit 4.20").unwrap(),
            vec![
                "add",
                "transaction",
                "2026-12-20",
                "Coffee and cake",
                "Dining",
                "debit",
                "4.20",
            ]
        );
    }

    #[test]
    fn rejects_unterminated_quotes() {
        assert_eq!(
            tokenize("add transaction \"oops").unwrap_err(),
            "unterminated quote"
        );
    }
}
