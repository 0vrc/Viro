# Contributing to VIRO

## Before you open a pull request

Run the same checks as CI:

```
npm run lint
npm test
npm run build
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Run the Rust tests from a normal terminal and from an administrator terminal.
The pipe tests check different things in each.

`cargo test` also writes `src/lib/generated` and `docs/tweaks.md`. Commit any
change it makes. [Development](docs/development.md) explains the dry run and how
to add a tweak.

## Rules

- **Never test machine-level changes on a PC you rely on.** Use a virtual
  machine. `tests/installer.ps1` refuses to run elsewhere without a switch.
- Windows calls belong in `viro-windows`. Other crates forbid `unsafe`, except
  the thin entry point in `src-tauri/src/main.rs`.
- Every `unsafe` block states why it is sound. Clippy enforces this.
- The interface never sends a registry path, a command or a raw value to Rust.
- Do not show invented data. A value that cannot be read says so.
- Colours, sizes and motion come from the tokens in `src/styles/tokens.css`. A test
  checks the contrast of every pair, so do not write a colour in a component.

## License

Contributions are accepted under GPL-3.0-or-later.
