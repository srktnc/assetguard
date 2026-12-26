# Contributing to AssetGuard

Include a small reproducer and the expected result with each bug report. Replace private assets with synthetic examples. Keep public API changes documented and add a regression test.

Run from the repository root with Rust installed.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
```

Pull requests run the same checks on Linux, macOS and Windows.
