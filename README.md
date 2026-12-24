# nerecash

Minimalistic Gnucash clone: a double-entry accounting engine in Rust.

The reusable engine lives in the `nerecash` library (`src/lib.rs`). The binary
in `src/main.rs` is a thin driver and contains no business rules.

## Development

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Architecture

- `src/domain/`: pure domain model, value objects and business rules.
- `src/application/`: use cases grouped by context (`ledger/commands.rs`,
  `ledger/statements.rs`) and boundary traits (`ports.rs`).
- `src/infrastructure/`: implementations of ports and drivers (in-memory
  storage, seed, CLI).

EUR is the normal working currency. `Currency` is a value object owned by
`Book`, so all amounts in a book are expressed in its base currency.

## License

MIT. See [LICENSE](LICENSE).
