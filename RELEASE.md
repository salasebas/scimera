# Release

Releases are intended to be managed by `release-plz` after the crate is
published and the GitHub release environment is configured.

Local preflight:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo +1.88.0 check -p scim-rs --no-default-features
cargo +1.88.0 check -p scim-rs --all-features
cargo check -p scim-rs --no-default-features
cargo check -p scim-rs --all-features
cargo tree -e features -p scim-rs --all-features
cargo test --workspace --all-targets --all-features
cargo publish --dry-run
```

The declared MSRV is Rust 1.88. Keep this aligned with `Cargo.toml` and the
resolved dependency graph before publishing.

If `cargo-deny` is installed locally, also run `cargo deny check`; the security
audit workflow runs cargo-deny in CI.
