![AssetGuard](docs/banner.svg)

[![CI](https://github.com/srktnc/assetguard/actions/workflows/ci.yml/badge.svg)](https://github.com/srktnc/assetguard/actions/workflows/ci.yml) · [Download v0.1.0](https://github.com/srktnc/assetguard/releases/tag/v0.1.0) · [MIT](LICENSE) · [Contributing](CONTRIBUTING.md)

# AssetGuard

Check tracked asset paths and Unity metadata before a cross-platform build.

## Package installation

Install [srktnc-assetguard](https://crates.io/crates/srktnc-assetguard) with stable Rust.

```sh
cargo install --locked srktnc-assetguard --version 0.1.0
```

With [Homebrew](https://github.com/srktnc/homebrew-packages#homebrew), review the [formula](https://github.com/srktnc/homebrew-packages/blob/main/Formula/assetguard.rb) before trusting it.

```sh
brew tap srktnc/packages
brew trust --formula srktnc/packages/assetguard
brew install srktnc/packages/assetguard
```

## Run it

Install Git and a current stable Rust toolchain. From any Git checkout, run

```sh
cargo install --git https://github.com/srktnc/assetguard --tag v0.1.0 --locked
assetguard scan .
```

For Unity projects use `assetguard scan Assets --strict` to report references to GUIDs absent from the scan. Package assets outside this directory can also appear unresolved.

## What gets checked

| Input | Finding |
| --- | --- |
| Tracked paths | Case collisions, including mismatched directory names |
| .ui, .html, .css | Missing paths or wrong case in quoted relative src and url() literals |
| .meta | Duplicate or missing top-level GUIDs |
| .unity, .prefab, .asset, .mat | Unresolved serialized GUIDs in strict mode |

For example, `ui/start.ui` referring to `../art.png` when Git tracks `Art.png` produces

```text
ui/start.ui:1: case mismatch: art.png -> Art.png
```

Use **0** for a clean run, **1** for findings and **2** for a command or input error. The tool reads working-tree contents for tracked files. Stage new files with Git before scanning. It does not edit files.

## Scope

Paths must be UTF-8. Comparison uses Unicode lowercase without normalization. Reference matching is line-based and can include comments. Use simple quoted paths with no spaces around the equals sign. URLs, absolute paths, binary assets and symlink contents are skipped. This is a preflight check for common mistakes.

To embed the path check, see `examples/check.rs`. The crate has no third-party dependencies.


## Build and test

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
```

See the [examples](examples/) and [release notes](CHANGELOG.md).
