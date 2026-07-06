# Contributing

`scim-rs` is an experimental Rust SCIM 2.0 crate.

## Setup

```bash
cargo install --locked cargo-nextest
lefthook install
```

`lefthook` is optional but recommended for local formatting before commits.

## Checks

Run the focused checks for the area you changed, then the workspace gate before
opening a pull request:

```bash
cargo fmt --all --check
cargo clippy -p scim-rs --all-targets --all-features -- -D warnings
cargo nextest run -p scim-rs
cargo test -p scim-rs --doc --all-features
cargo check -p scim-rs --no-default-features
cargo check -p scim-rs --all-features
cargo tree -e features -p scim-rs --all-features
cargo test --all-features
cargo test --examples --all-features
cargo doc --all-features --no-deps
```

If `cargo-deny` is installed locally, also run `cargo deny check` for
dependency-sensitive changes. CI runs cargo-deny separately.

`unwrap_used`, `expect_used`, and `panic` are workspace `warn` lints, so under
`-D warnings` they fail the build, including tests.

## Pull Requests

Use conventional commit-style PR titles where possible.
