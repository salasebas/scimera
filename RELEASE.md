# Release

Releases are intended to be managed by `release-plz` after the crate is
published and the GitHub release environment is configured.

Local preflight:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-targets --all-features
cargo publish --dry-run
```
