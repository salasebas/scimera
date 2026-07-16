# Release

Releases are intended to be managed by `release-plz` after the packages are
published and the GitHub release environment is configured.

The workspace release covers the canonical root implementation and the
publishable compatibility facade under `crates/`.

Local preflight:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo +1.88.0 check --workspace --no-default-features
cargo +1.88.0 check --workspace --all-features
cargo check --workspace --no-default-features
cargo check --workspace --all-features
cargo tree -e features -p scimera --all-features
cargo nextest run --workspace --all-features
cargo test --workspace --doc --all-features
cargo test -p scimera --examples --all-features
cargo doc --workspace --all-features --no-deps
cargo publish --dry-run
```

The declared MSRV is Rust 1.88. Keep this aligned with `Cargo.toml` and the
resolved dependency graph before publishing.

If `cargo-deny` is installed locally, also run `cargo deny check`; the security
audit workflow runs cargo-deny in CI.
