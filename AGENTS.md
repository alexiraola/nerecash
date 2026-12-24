# nerecash

Minimalistic GNUCash clone: a double-entry accounting engine in Rust for basic
personal accounting, with books, accounts and transactions with splits. It uses
a hexagonal architecture so the same engine can be driven by a CLI app today and
by a Tauri app later.

EUR is the normal working currency. `Currency` is a value object owned solely
by `Book`: all amounts in a book are expressed in its base currency, and any
conversion from an external ledger happens in the import/seed code in
`infrastructure`.

## Goal

Build a small, reliable double-entry accounting engine that can be reused by
multiple drivers, currently a CLI app and, later, a Tauri app. Prefer a correct
and explicit domain model over convenience or framework coupling.

## Repository layout

This is a single Cargo package with both a library and a binary:

- `src/lib.rs`: public library entry point. The reusable engine lives here.
- `src/main.rs`: binary entry point. Keep it thin; it should only wire drivers
  to the library.
- `src/domain/`: pure domain model, value objects and business rules.
- `src/application/`: use cases grouped by context, plus the ports (traits)
  owned by the application:
  - `src/application/ports.rs`: traits defining external boundaries, expressed
    only in domain types (e.g. `LedgerRepository`).
  - `src/application/ledger/`: `commands.rs` (writes), `statements.rs` (reads
    and derived views) and `mod.rs` (`Ledger` facade, shared errors and input
    types). `use_cases.rs` re-exports the context for compatibility.
- `src/infrastructure/`: implementations of application ports and drivers, such
  as in-memory/persistent storage, CLI, seed and, later, Tauri commands.

Expected module paths:

```text
src/domain/
src/application/
src/application/ports.rs
src/application/ledger/
src/infrastructure/
```

Add `mod` declarations in `src/lib.rs` as new modules are created.

## Current state

Implemented:

- `Book` aggregate with id, name, base currency and creation timestamp. It is
  the only aggregate with a currency.
- `Account` aggregate with id, code, name, optional parent, type and creation
  timestamp.
- `Transaction` aggregate with `Split`s, double-entry validation and automatic
  balancing through a derived `Imbalance`.
- Value objects: `BookId`, `BookName`, `Currency`, `Date`, `Timestamp`, `Money`,
  `AccountId`, `AccountCode`, `AccountName`, `AccountDescription`, `AccountType`,
  `TransactionId`, `TransactionDescription`, `SplitId`, `Direction`.

Also implemented:

- Application `Ledger` use cases (`commands` and `statements`), `LedgerRepository`
  port and in-memory implementation, seeded demo book and REPL CLI.
- Account statements (one row per transaction with destination), the derived
  virtual `Pending` account for imbalances, and per-transaction split details.

Not implemented yet:

- `Book` ownership of accounts and transactions as aggregates, and persistent
  storage (beyond in-memory).
- GnuCash import and Tauri interface.

## Development priority

Work in this order unless the user asks otherwise:

1. Complete the domain model:
   - Finish `Account` and its value objects.
   - Keep `Money` as currency-less minor units interpreted in the book's base
     currency.
   - Add `Transaction` and `Split`.
   - Enforce double-entry invariants, especially that every transaction has at
     least two splits and that debits equal credits.
   - Balance transactions automatically through a single split without an
     assigned account, so transactions with unknown destination accounts can
     still be recorded without failing.
2. Add application use cases for creating books, accounts and transactions.
3. Define ports for persistence and any other required external boundaries.
4. Implement infrastructure: in-memory first, then persistent storage.
5. Wire a minimal CLI on top of the use cases.
6. Keep the engine driver-agnostic so a Tauri driver can be added later.

## Architecture rules

- `domain` must not depend on application, infrastructure, CLI, Tauri, IO,
  databases, serialization frameworks or web frameworks.
- Domain types should enforce their own invariants at construction time.
  Invalid values should be rejected with explicit, typed errors.
- Value objects should be small, immutable and comparable. Prefer `Copy` for
  value objects when appropriate, as with `BookId`, `Date` and `Timestamp`.
- Aggregates such as `Book`, `Account` and `Transaction` should expose
  read-only accessors and change state only through meaningful methods.
- `application` may depend on `domain` and its own `ports`, but not on
  concrete `infrastructure`.
- `application/ports.rs` should contain traits only, expressed in terms of
  domain types.
- `infrastructure` may depend on `application` and `domain`.
- Group new use cases by context under `src/application/<context>/`, separating
  `commands.rs` (writes) from `statements.rs` (reads).
- `main.rs` should not contain business rules. It should only configure and
  run infrastructure drivers.
- Do not put accounting rules in CLI commands, Tauri commands or storage code.

## Rust conventions

- Use the 2024 edition already configured in `Cargo.toml`.
- Keep value objects in their own modules when they have their own invariants
  or error types, following the `book_id.rs` / `book_name.rs` pattern.
- Use `new(...) -> Result<Self, ...Error>` for validated constructors.
- Implement `Display` and `FromStr` for domain values with textual
  representations.
- Implement `TryFrom<&str>` and `TryFrom<String>` when conversion from text is
  useful and may fail.
- Implement `From` for lossless, infallible conversions.
- Define typed error enums with `thiserror`-style manual implementations as seen
  in the existing code; do not add error-handling crates without asking.
- Add focused unit tests next to the module with `#[cfg(test)] mod tests`, as
  the existing domain files do.
- Avoid `unwrap()` outside tests.
- Prefer explicit naming from the accounting domain: `debit`, `credit`, `split`,
  `transaction`, `base_currency`.

## Testing and validation

Before declaring a task done, run all of:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

If formatting changes are needed, run `cargo fmt` first, then rerun the checks.

Tests should cover:

- Valid construction and normalization of value objects.
- Invalid inputs and the exact typed error returned.
- Display/parse round trips.
- Domain invariants, especially transaction balance rules once implemented.
- Automatic balancing through an unassigned split, including later assignment
  of a real account to that pending posting.
- Boundary conditions such as empty values, maximum lengths and leap days.

## Accounting terminology

Use standard double-entry accounting language:

- A `Book` owns accounts and transactions. Its `base_currency` defines the
  currency of every amount in the book; only `Book` has a currency.
- An `Account` has an id, code, name, optional parent and type.
- A `Transaction` has a date and description, and no currency of its own: its
  splits and imbalance are expressed in the book's base currency.
- A `Split` records one debit or credit movement against one account and one
  amount in the book's base currency.
- Debits and credits must balance for every transaction.
- When a transaction is imported or created without all destination accounts
  defined, do not reject it. The engine derives a single imbalance holding the
  remainder, shown as a pending posting until a real split is added through
  `Transaction::add_split`. No synthetic account is created or persisted.
- On import from GnuCash, the seed converts every amount to the book's base
  currency (using GnuCash's `split:value`, already valued in the transaction's
  currency) before creating domain transactions.
- The pending split is a derived balance, not a fixed posting. After any change
  to the splits (`set_account`, `add_split`, `update_split`), recompute it from
  the assigned splits. Clearing an account merges the released movement into
  an already pending split; adding or changing an assigned split adjusts the
  pending amount. Only one pending split may remain.

When domain details are ambiguous, especially money precision, currency
conversion, account types, allowed split structures or the semantics of pending
splits, ask the user instead of inventing rules.

## Working style

- Make the smallest change that satisfies the request and keeps the
  architecture clean.
- Preserve existing public APIs unless the user asks for a breaking change.
- Update tests with behavior changes.
- Do not add dependencies without a clear need and user approval.
- When a feature would cross layers, state the intended layer boundaries before
  implementing.
- Prefer questions over assumptions for product or accounting semantics.
