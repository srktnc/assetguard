# AssetGuard

Check tracked asset paths and Unity metadata before a cross-platform build.

[Source](https://github.com/srktnc/assetguard) · [Releases](https://github.com/srktnc/assetguard/releases) · [Examples](https://github.com/srktnc/assetguard/tree/main/examples)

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


## Verification

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
```
