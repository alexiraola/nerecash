use nerecash::application::ledger::Ledger;
use nerecash::infrastructure::cli;
use nerecash::infrastructure::in_memory::InMemoryLedger;
use nerecash::infrastructure::seed::seed;

fn run_with<S: FnOnce(&mut Ledger<'_, InMemoryLedger>)>(setup: S, script: &str) -> String {
    let mut repository = InMemoryLedger::default();
    let mut ledger = Ledger::new(&mut repository);
    seed(&mut ledger).unwrap();
    setup(&mut ledger);

    let mut output = Vec::new();
    cli::run(script.as_bytes(), &mut output, &mut ledger).unwrap();
    String::from_utf8(output).unwrap()
}

fn run_script(script: &str) -> String {
    run_with(|_| {}, script)
}

fn lines_starting_with<'a>(output: &'a str, prefix: &str) -> Vec<&'a str> {
    output
        .lines()
        .filter(|line| line.starts_with(prefix))
        .collect()
}

/// Returns the rows of one date inside the `occurrence`-th (0-based) section
/// headed by `header`.
fn rows_in_section<'a>(
    output: &'a str,
    header: &str,
    occurrence: usize,
    date: &str,
) -> Vec<&'a str> {
    let rest = output.split(header).nth(occurrence + 1).unwrap_or("");
    let end = [rest.find("\nAccount:"), rest.find("\nTransaction:")]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(rest.len());
    lines_starting_with(&rest[..end], &format!("│ {date}"))
}

fn tx_id_from(row: &str) -> &str {
    row.rsplit('│').nth(1).unwrap().trim()
}

#[test]
fn seed_shows_one_account_ledger_as_a_bordered_table() {
    let output = run_script("list account Checking\nlist account Dining\nquit\n");

    assert!(output.contains("Book: Personal (EUR)"));
    assert!(output.contains("Account: Checking (asset) [EUR]"));
    assert!(output.contains("│ DATE"));
    assert!(output.contains("│ DESCRIPTION"));
    assert!(output.contains("│ DESTINATION"));
    assert!(output.contains("│ DEBIT"));
    assert!(output.contains("│ CREDIT"));
    assert!(output.contains("│ BALANCE"));
    assert!(output.contains("│ TX ID"));
    assert!(output.contains("┌────────────┬"));

    let salary = rows_in_section(&output, "Account: Checking (asset) [EUR]", 0, "2026-12-01");
    assert_eq!(salary.len(), 1);
    assert!(salary[0].contains("│ Salary           │ Salary      │ 2500.00 │        │ 2500.00 │"));
    assert_eq!(tx_id_from(salary[0]).len(), 36);

    let groceries = rows_in_section(&output, "Account: Checking (asset) [EUR]", 0, "2026-12-05");
    assert_eq!(groceries.len(), 1);
    assert!(
        groceries[0].contains("│ Weekly groceries │ Groceries   │         │  48.30 │ 2451.70 │")
    );

    let dining = rows_in_section(&output, "Account: Dining (expense) [EUR]", 0, "2026-12-10");
    assert_eq!(dining.len(), 1);
    assert!(dining[0].contains("│ Coffee (pending) │ Pending     │  3.50 │"));
    assert!(!output.contains("Salary     income"));

    let checking_section = output
        .split("Account: Checking (asset) [EUR]")
        .nth(1)
        .unwrap()
        .split("Account: Dining (expense) [EUR]")
        .next()
        .unwrap();
    assert!(checking_section.lines().last().unwrap().starts_with("└───"));
}

#[test]
fn imbalances_only_appear_in_the_virtual_pending_account() {
    let output = run_script("list accounts\nlist account Dining\nlist account Pending\nquit\n");

    assert!(
        !output
            .lines()
            .any(|line| line.contains("│ Pending ") && line.contains("virtual"))
    );
    assert!(output.contains("Account: Pending (virtual) [EUR]"));

    let dining = rows_in_section(&output, "Account: Dining (expense) [EUR]", 0, "2026-12-10");
    assert_eq!(dining.len(), 1);
    let pending = rows_in_section(&output, "Account: Pending (virtual) [EUR]", 0, "2026-12-10");
    assert_eq!(pending.len(), 1);
    assert!(pending[0].contains("Coffee (pending)"));
    assert!(pending[0].contains("│       │   3.50 │   -3.50 │"));
    assert_eq!(tx_id_from(dining[0]), tx_id_from(pending[0]));
}

#[test]
fn list_accounts_shows_net_balances_in_the_books_base_currency() {
    let output = run_script("list accounts\nquit\n");

    assert!(output.contains("│ ACCOUNT   │ TYPE    │ BALANCE │"));
    assert!(output.contains("│ Checking  │ asset   │ 2451.70 │"));
    assert!(output.contains("│ Groceries │ expense │   48.30 │"));
    assert!(output.contains("│ Salary    │ income  │ 2500.00 │"));
    assert!(output.contains("│ Dining    │ expense │    3.50 │"));
}

#[test]
fn presents_liability_and_income_balances_as_positive() {
    let output = run_script(
        "add account CreditCard liability\n\
         add transaction 2026-12-20 \"Card purchase\" Groceries debit 20.00 CreditCard credit 20.00\n\
         list accounts\n\
         list account CreditCard\n\
         list account Salary\n\
         quit\n",
    );

    assert!(output.lines().any(|line| {
        line.starts_with("│ CreditCard")
            && line.contains("liability")
            && line.contains("20.00")
            && !line.contains('-')
    }));
    let card = rows_in_section(
        &output,
        "Account: CreditCard (liability) [EUR]",
        0,
        "2026-12-20",
    );
    assert_eq!(card.len(), 1);
    assert!(card[0].contains("│   20.00 │"));
    let salary = rows_in_section(&output, "Account: Salary (income) [EUR]", 0, "2026-12-01");
    assert_eq!(salary.len(), 1);
    assert!(salary[0].contains("│ 2500.00 │"));
}

#[test]
fn only_rows_of_the_selected_account_are_shown() {
    let output = run_script("list account Salary\nquit\n");

    assert!(output.contains("│ 2026-12-01 │ Salary"));
    assert!(!output.contains("2026-12-05"));
    assert!(!output.contains("2026-12-10"));
}

#[test]
fn adds_accounts_and_transactions_through_the_repl() {
    let output = run_script(
        "add account Transport asset\n\
         add transaction 2026-12-20 \"Taxi ride\" Transport debit 12.50 Checking credit 12.50\n\
         add transaction 2026-12-21 Lunch Dining debit 9.00\n\
         list accounts\n\
         list account Transport\n\
         list account Dining\n\
         quit\n",
    );

    assert!(output.contains("added account Transport (asset)"));
    assert!(output.contains("added transaction 2026-12-20 Taxi ride"));
    assert!(output.contains("added transaction 2026-12-21 Lunch [pending credit 9.00]"));
    assert!(output.lines().any(|line| {
        line.starts_with("│ Transport") && line.contains("asset") && line.contains("12.50")
    }));
    let taxi = rows_in_section(&output, "Account: Transport (asset) [EUR]", 0, "2026-12-20");
    assert_eq!(taxi.len(), 1);
    assert!(taxi[0].contains("│ Taxi ride"));
    assert!(taxi[0].contains("12.50"));
    let lunch = rows_in_section(&output, "Account: Dining (expense) [EUR]", 0, "2026-12-21");
    assert_eq!(lunch.len(), 1);
    assert!(lunch[0].contains("│ Lunch"));
    assert!(lunch[0].contains("│ Pending"));
    assert!(!output.contains("error:"));
}

#[test]
fn edits_split_amount_and_account_without_showing_imbalance_in_real_accounts() {
    let mut repository = InMemoryLedger::default();
    let mut ledger = Ledger::new(&mut repository);
    seed(&mut ledger).unwrap();
    let split_id = ledger.transactions().unwrap()[2].splits()[0].id();

    let mut output = Vec::new();
    let script = format!(
        "edit split {split_id} debit 5.00\n\
         list account Dining\n\
         edit split {split_id} account Checking\n\
         list account Dining\n\
         list account Checking\n\
         list account Pending\n\
         quit\n"
    );
    cli::run(script.as_bytes(), &mut output, &mut ledger).unwrap();
    let output = String::from_utf8(output).unwrap();

    assert!(output.contains(&format!(
        "updated split {split_id} (2026-12-10 Coffee (pending)) [pending credit 5.00]"
    )));

    let first_dining = rows_in_section(&output, "Account: Dining (expense) [EUR]", 0, "2026-12-10");
    assert_eq!(first_dining.len(), 1);
    assert!(first_dining[0].contains("│ Pending"));
    assert!(first_dining[0].contains("5.00"));
    assert!(!first_dining[0].contains(&split_id.to_string()));

    let second_dining =
        rows_in_section(&output, "Account: Dining (expense) [EUR]", 1, "2026-12-10");
    assert!(second_dining.is_empty());

    let checking = rows_in_section(&output, "Account: Checking (asset) [EUR]", 0, "2026-12-10");
    assert_eq!(checking.len(), 1);
    assert!(checking[0].contains("2456.70"));

    let pending = rows_in_section(&output, "Account: Pending (virtual) [EUR]", 0, "2026-12-10");
    assert_eq!(pending.len(), 1);
    assert!(pending[0].contains("│       │   5.00 │   -5.00 │"));
}

#[test]
fn shows_one_row_per_transaction_destination_indicator_and_split_details() {
    let mut repository = InMemoryLedger::default();
    let mut ledger = Ledger::new(&mut repository);
    seed(&mut ledger).unwrap();

    let mut output = Vec::new();
    let script = "add transaction 2026-12-20 \"Taxi ride\" Dining debit 12.50 Checking credit 12.50\n\
                  add transaction 2026-12-21 \"Shared dinner\" Checking debit 10.00 Groceries debit 6.00 Dining debit 4.00 Salary credit 20.00\n\
                  list account Checking\n\
                  quit\n";
    cli::run(script.as_bytes(), &mut output, &mut ledger).unwrap();
    let output = String::from_utf8(output).unwrap();

    let taxi = rows_in_section(&output, "Account: Checking (asset) [EUR]", 0, "2026-12-20");
    assert_eq!(taxi.len(), 1);
    assert!(taxi[0].contains("│ Taxi ride"));
    assert!(taxi[0].contains("│ Dining"));

    let shared = rows_in_section(&output, "Account: Checking (asset) [EUR]", 0, "2026-12-21");
    assert_eq!(shared.len(), 1);
    assert!(shared[0].contains("│ Shared dinner"));
    assert!(shared[0].contains("│ *"));
    let tx_id = tx_id_from(shared[0]);
    assert_eq!(tx_id.len(), 36);

    let mut detail_output = Vec::new();
    let detail_script = format!("list transaction {tx_id}\nquit\n");
    cli::run(detail_script.as_bytes(), &mut detail_output, &mut ledger).unwrap();
    let detail = String::from_utf8(detail_output).unwrap();
    assert!(detail.contains("Transaction: 2026-12-21 Shared dinner [EUR]"));
    assert!(detail.contains("│ ACCOUNT"));
    assert!(detail.contains("│ SPLIT ID"));
    assert!(
        detail
            .lines()
            .any(|line| line.starts_with("│ Checking") && line.contains("10.00"))
    );
    assert!(
        detail
            .lines()
            .any(|line| line.starts_with("│ Groceries") && line.contains("6.00"))
    );
    assert!(
        detail
            .lines()
            .any(|line| line.starts_with("│ Dining") && line.contains("4.00"))
    );
    assert!(!detail.contains("│ Pending"));
}

#[test]
fn shows_all_splits_including_the_derived_pending_imbalance() {
    let mut repository = InMemoryLedger::default();
    let mut ledger = Ledger::new(&mut repository);
    seed(&mut ledger).unwrap();
    let tx_id = ledger.transactions().unwrap()[2].id();
    let split_id = ledger.transactions().unwrap()[2].splits()[0].id();

    let mut output = Vec::new();
    let script = format!("list transaction {tx_id}\nquit\n");
    cli::run(script.as_bytes(), &mut output, &mut ledger).unwrap();
    let output = String::from_utf8(output).unwrap();

    assert!(output.contains("Transaction: 2026-12-10 Coffee (pending) [EUR]"));
    assert!(output.lines().any(|line| {
        line.starts_with("│ Dining")
            && line.contains(&split_id.to_string())
            && line.contains("3.50")
    }));
    assert!(output.lines().any(|line| {
        line.starts_with("│ Pending") && line.contains("pending") && line.contains("3.50")
    }));
}

#[test]
fn rejects_reserved_pending_account_and_unknown_transactions() {
    let output = run_script(
        "add account Pending asset\n\
         list transaction not-a-uuid\n\
         list transaction 00000000-0000-4000-8000-000000000000\n\
         quit\n",
    );

    assert!(output.contains("error: account name is reserved: Pending"));
    assert!(output.contains("error: invalid transaction id:"));
    assert!(output.contains("error: no transaction has the given id"));
}

#[test]
fn reports_invalid_commands_without_stopping_the_repl() {
    let output = run_script(
        "unknown\n\
         add account Checking asset\n\
         add transaction 2026-12-20 Coffee Missing debit 3.50\n\
         add transaction not-a-date Coffee Dining debit 3.50\n\
         add transaction 2026-12-20 Coffee Dining debit 0.00\n\
         list account Unknown\n\
         edit split not-a-uuid debit 1.00\n\
         list accounts\n\
         quit\n",
    );

    assert!(output.contains("error: unknown command: unknown"));
    assert!(output.contains("error: account already exists: Checking"));
    assert!(output.contains("error: unknown account: Missing"));
    assert!(output.contains("error: invalid date format"));
    assert!(output.contains(
        "error: invalid transaction: invalid split: split amount must be greater than zero"
    ));
    assert!(output.contains("error: unknown account: Unknown"));
    assert!(output.contains("error: invalid split id:"));
    assert!(output.contains("│ ACCOUNT"));
    assert!(output.contains("│ TYPE"));
    assert!(output.contains("BALANCE"));
}
