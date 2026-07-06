# Release Readiness

Date: 2026-07-06

Commit: `d5a597544a5a335e1dcadeae186e11402347152c`

## MSRV

Declared MSRV: Rust 1.88.

Reason: `cargo +1.81.0 check -p scim-rs --no-default-features` failed before
crate compilation because `time-core v0.1.9` requires Cargo support for the
2024 edition and declares `rust-version = "1.88.0"`.

Verification:

- `cargo +1.88.0 check -p scim-rs --no-default-features`: passed.
- `cargo +1.88.0 check -p scim-rs --all-features`: passed.

## Commands Run

- `cargo fmt --all --check`: passed.
- `cargo clippy -p scim-rs --all-targets --all-features -- -D warnings`:
  passed.
- `cargo check -p scim-rs --no-default-features`: passed.
- `cargo test --all-features`: passed.
- `cargo test --examples --all-features`: passed.
- `cargo test -p scim-rs --doc --all-features`: passed.
- `cargo doc --all-features --no-deps`: passed.
- `cargo nextest run -p scim-rs --all-features`: passed.

No nextest fallback was used.

## Packaging

The exact `cargo package --list` command failed because this release gate was
run on top of uncommitted prerequisite-plan changes and committing was
explicitly out of scope. Packaging checks were rerun with Cargo's
`--allow-dirty` mode so the uncommitted release candidate contents could be
inspected without committing unrelated work.

- `cargo package --list --allow-dirty`: passed and included expected Cargo
  metadata plus `LICENSE`, `README.md`, `THIRD_PARTY_NOTICES.md`, `docs/**`,
  `examples/**`, `fixtures/**`, `src/**`, and `tests/**`.
- `cargo package --allow-dirty`: passed.
- `cargo publish --dry-run --allow-dirty`: passed without publishing.

`cargo publish --dry-run --allow-dirty` warned that `scim-rs@0.1.0` already
exists on crates.io, then aborted upload because of dry run. A real release
must use the version selected by release-plz.

## Release Blockers

No release blockers were found by the verified gate suite and dry-run checks.
Actual publishing was not attempted.

## Notes

Clippy MSRV configuration is aligned with the declared Rust 1.88 MSRV. The
source lints exposed by that alignment were resolved with mechanical
Rust 1.88-compatible simplifications.
