# nerecash

Minimalistic GNUCash clone: a double-entry accounting engine in Rust for basic
personal accounting, with books, accounts and transactions with splits. It uses
a hexagonal architecture so the same engine can be driven by a CLI app today and
by a Tauri app later.

EUR is the normal working currency, but `Currency` is kept as a value object so
the engine can support other currencies in the future.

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
- `src/application/`: application/use-case services orchestrating the domain.
- `src/ports/`: traits that define the boundaries of the application.
- `src/adapters/`: implementations of ports, such as persistence, CLI, Tauri
  commands, etc.

Expected module paths when those layers are introduced:

```text
src/domain/
src/application/
src/ports/
src/adapters/
```

Add `mod` declarations in `src/lib.rs` as new modules are created.

## Current state

Implemented:

- `Book` aggregate with id, name, base currency and creation timestamp.
- Value objects: `BookId`, `BookName`, `Currency`, `Date`, `Timestamp`.
- Initial `Account` struct skeleton in `src/domain/account/account.rs`.

Not implemented yet:

- `AccountId`, `AccountCode`, `AccountName`, `AccountDescription`,
  `AccountType`, and `Account` behavior.
- `Money`/`Amount`, `Transaction`, `TransactionId`, `Split`, etc.
- Double-entry validation rules.
- The system imbalance account and automatic balancing of unbalanced transactions.
- Use cases, ports and adapters.
- Functional CLI or Tauri interface.

## Development priority

Work in this order unless the user asks otherwise:

1. Complete the domain model:
   - Finish `Account` and its value objects.
   - Add `Money`/`Amount` with explicit currency handling.
   - Add `Transaction` and `Split`.
   - Enforce double-entry invariants, especially that every transaction has at
     least two splits and that debits equal credits.
   - Add the system imbalance account so transactions with unknown destination
     accounts can still be recorded without failing.
2. Add application use cases for creating books, accounts and transactions.
3. Define ports for persistence and any other required external boundaries.
4. Implement adapters: in-memory first, then persistent storage.
5. Wire a minimal CLI on top of the use cases.
6. Keep the engine driver-agnostic so a Tauri adapter can be added later.

## Architecture rules

- `domain` must not depend on application, ports, adapters, CLI, Tauri, IO,
  databases, serialization frameworks or web frameworks.
- Domain types should enforce their own invariants at construction time.
  Invalid values should be rejected with explicit, typed errors.
- Value objects should be small, immutable and comparable. Prefer `Copy` for
  value objects when appropriate, as with `BookId`, `Date` and `Timestamp`.
- Aggregates such as `Book`, `Account` and `Transaction` should expose
  read-only accessors and change state only through meaningful methods.
- `application` may depend on `domain` and `ports`, but not on concrete
  adapters.
- `ports` should contain traits only, expressed in terms of domain types.
- `adapters` may depend on `application`, `ports` and `domain`.
- `main.rs` should not contain business rules. It should only configure and
  run adapters.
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
- Automatic balancing through the system imbalance account, including cases
  where the user has not yet defined the destination account.
- Boundary conditions such as empty values, maximum lengths and leap days.

## Accounting terminology

Use standard double-entry accounting language:

- A `Book` owns accounts and transactions. Its currency defines the book's
  default currency.
- An `Account` has an id, code, name, optional parent, type and currency. Its
  currency may override the book's default currency.
- A `Transaction` has a date and description, but no currency of its own.
- A `Split` records one debit or credit movement against one account and one
  amount. It inherits its currency from the account it references.
- Debits and credits must balance for every transaction.
- When a transaction is imported or created without all destination accounts
  defined, do not reject it. Follow GNUCash's behavior: assign the unbalanced
  remainder to a system-created imbalance account. This account is not created
  or managed manually by the user; it is created by the engine and used to find
  pending/unbalanced postings.

When domain details are ambiguous, especially money precision, currency
conversion, account types, allowed split structures or the exact semantics of
the imbalance account, ask the user instead of inventing rules.

## Working style

- Make the smallest change that satisfies the request and keeps the
  architecture clean.
- Preserve existing public APIs unless the user asks for a breaking change.
- Update tests with behavior changes.
- Do not add dependencies without a clear need and user approval.
- When a feature would cross layers, state the intended layer boundaries before
  implementing.
- Prefer questions over assumptions for product or accounting semantics.
