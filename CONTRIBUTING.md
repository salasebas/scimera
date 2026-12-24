# Contributing to Scimera

## Checks

Use stable Rust with Clippy and rustfmt, Python 3.11 or newer, and nightly
Rust for the public API reference. From the repository root, run the checks
for the code you changed, then run the full workspace checks.

```sh
rustup toolchain install nightly-2026-12-24 --profile minimal
cargo install --locked cargo-nextest
scripts/check quick
scripts/check
```

The quick check runs rustfmt, Clippy, and offline RFC checks. The full check
also builds both packages with and without optional features, shows the feature
tree, runs tests and examples, builds docs, and checks the generated reference.
If nextest is unavailable, the script falls back to Cargo's test runner.
Report the fallback in the PR.

Optionally install [Lefthook](https://lefthook.dev/) and run `lefthook install`.
When you commit Rust code, the commit hook checks its formatting. It does not
fix it, so run `cargo fmt --all`. When you commit library code, the hook also
regenerates the public API reference and adds it to the commit. The push hook
runs the quick checks.

## Public API and documentation

Follow the [API design rules](docs/contributing/public-api-design.md).
Keep both packages in sync. Test public behavior through integration tests.
Use `Result` and `?` for fallible test setup. Document new traits, error cases,
and any migration. Put usage instructions in the [guides](docs/guides/README.md).

Without the commit hook, run `python3 scripts/generate_public_api_reference.py`
after you change public items or move source lines. CI fails when the reference
is stale. Review the generated diff. The generator accepts
`--input PATH` for existing rustdoc JSON and `--output PATH` for a separate
output directory.

## Standards support

Before editing a SCIM path, follow the [standards policy](docs/standards-conformance.md).
Check every applicable RFC, including updates to the base protocol. Cite the
section in the PR and prove the behavior with a test.

When a caller-visible capability or a known gap changes, update the page of that
RFC in [RFC support](docs/support-matrix.md):

- Use one row per feature and one of the
  [four statuses](docs/support-matrix.md#status). Split a row when two calls
  behave differently.
- Start from the features in the RFC, so a missing one still has a row.
- Say what the caller sees in one or two short sentences. Put longer
  explanations in a guide.
- Describe what the code does today. Do not link issues or PRs, or write down
  pending work, in docs or comments. Put that in the issue tracker, and update
  the page when a change closes a gap.
- For a new RFC, copy the layout of the [RFC 9865 page](docs/support/rfc9865.md).

## Dependencies and releases

Propose dependencies before adding them. Keep core defaults empty. Gate
optional integrations behind documented features. Keep framework, storage,
runtime, and authentication choices with the application. Reuse structured
parsers and schema-aware helpers for untrusted input. Run `cargo deny check`
for dependency changes. Keep [benchmarks](benchmarks/README.md) isolated
from the release workspace.

Use Conventional Commits for PR titles. Flag breaking changes with `!`.
See [Release](RELEASE.md) for package checks and [Security](SECURITY.md)
for private reports.
