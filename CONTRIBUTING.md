# Contributing to Scimera

## Checks

Use stable Rust with Clippy and rustfmt, and Python 3.11 or newer. Run focused
tests first. `scripts/check quick` runs formatting and Clippy. Run
`scripts/check` before handoff. It uses `cargo test` if nextest is missing.
Report that fallback in the PR. Optional Git hooks use `lefthook install`.

## Public API

Follow the [design rules](docs/public-api-design.md). Test both crates through
their public interfaces. Use `Result` and `?` for fallible test setup.
Keep signatures and failure modes in rustdoc, and workflows in compiled
[examples](examples/README.md). Add a guide only when a caller needs more
than an example to connect several operations.

To inspect every public signature together, generate a local Markdown inventory
from all-features rustdoc JSON. Only this command needs nightly.

```sh
rustup toolchain install nightly-2026-12-24 --profile minimal
python3 scripts/generate_public_api_reference.py
```

Open `target/public-api/overview.md`. For detailed local docs, run
`cargo doc -p scimera --all-features --no-deps --open`.

## SCIM changes

Follow the [standards policy](docs/standards-conformance.md). Cite the RFC
section in the PR and prove the behavior with a test. When support changes,
update the [RFC page](docs/support-matrix.md) in the same PR. Include missing
features. Split rows when calls differ. Give each a status, the relevant
section and a short note about what the caller sees. Link the tests.

Describe current behavior in docs. Keep proposals, pending work and issue
links in the tracker. Record [lasting trade-offs](docs/adr/README.md) with
the implementation. Explain breaking changes and migration in the PR.
Write a migration guide when users of a supported release need one.

## Pull requests

Use Conventional Commits and flag breaking changes with `!`. Explain new
dependencies and run `cargo deny check` when they change. Keep core defaults
empty and [benchmarks](benchmarks/README.md) outside the release workspace.
See [Release](RELEASE.md) for package checks and [Security](SECURITY.md)
for private reports.
