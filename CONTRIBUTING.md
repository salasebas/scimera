# Contributing

`scimera` is an experimental Rust SCIM 2.0 crate.

The workspace contains the canonical root implementation and a publishable
compatibility facade under `crates/`; complete gates cover both packages.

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
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo check --workspace --no-default-features
cargo check --workspace --all-features
cargo tree -e features -p scimera --all-features
cargo nextest run --workspace --all-features
cargo test --workspace --doc --all-features
cargo test -p scimera --examples --all-features
cargo doc --workspace --all-features --no-deps
```

If `cargo-deny` is installed locally, also run `cargo deny check` for
dependency-sensitive changes. CI runs cargo-deny separately.

`unwrap_used`, `expect_used`, and `panic` are workspace `warn` lints, so under
`-D warnings` they fail the build, including tests.

## Public API and documentation

Follow the normative [public API design rules](docs/contributing/public-api-design.md)
when adding or changing exported types, methods, parsers, builders, or facade
re-exports. User workflows belong in [the guide layer](docs/guides/README.md).

Generate and check the all-features public API reference with:

```bash
python3 -m unittest discover -s scripts/tests -p 'test_*.py'
python3 scripts/generate_public_api_reference.py
python3 scripts/generate_public_api_reference.py --check
```

The generator invokes nightly rustdoc JSON by default. Use `--input PATH` to
reuse an existing `scimera.json`, and `--output PATH` to select a generated
reference directory.

## Standards traceability

Every change that adds, removes, or alters SCIM behavior must update the
canonical [per-RFC record](docs/rfcs/README.md). Trace each affected normative
statement to its requirement level and applicability, owner, enforcement
point, public API, implementation, tests, and fixture. When a fixture does not
apply, record an explicit reason. Do not use a section summary as a substitute
for individual requirement cards.

`SHOULD`/`RECOMMENDED` is an expected default with justified deviations; it is
not automatically a feature flag. `MAY`/`OPTIONAL` describes optional behavior.
`MUST NOT`/`SHALL NOT` needs a named enforcement point, such as parsing,
validation, serialization, operation logic, or an adapter contract.

Run the structural documentation gate together with the relevant all-feature
tests:

```bash
python3 -m unittest discover -s scripts/tests -p 'test_*.py'
python3 scripts/check_rfc_traceability.py
cargo test --workspace --all-features
cargo test -p scimera --examples --all-features
cargo doc --workspace --all-features --no-deps
```

The checker verifies record shape and local links. It does not prove semantic
conformance. An RFC may be called complete only after its literal normative
inventory, errata review, evidence, and independent review satisfy the gates in
the traceability method. Until then, do not publish a coverage percentage.

## Dependency Policy

Keep runtime dependencies small and protocol-focused. The default feature set
must remain empty, and compatibility profiles remain part of the core API:

```toml
default = []
```

Optional integrations must have explicit feature flags and documented API and
dependency boundaries. The current flags are `http` for framework-neutral HTTP
types, `testkit` for conformance metadata, and `json-schema` for
dependency-free JSON Schema export. Do not add inert placeholder features.

Propose and obtain approval before adding or upgrading runtime dependencies
that introduce web frameworks, async runtimes, storage/database/cache/queue
clients, JWT/SET/token/auth libraries, tenancy or directory integrations,
parser generators, large parsing frameworks, or broad utility crates that
duplicate the standard library or existing local code. Dev-dependencies also
need justification when they materially increase build time, supply-chain
surface, or maintenance burden.

SCIM schema, filter, path, PATCH, and resource parsing must remain structured
and fail closed. Prefer the existing parsers and schema-aware helpers over ad
hoc string parsing. Property tests and fuzzing may use scoped dev-only tooling;
parser generators and runtime parser dependencies still require approval.

For a dependency or feature change, review all of the following:

- `default = []` remains unchanged.
- New integrations are optional and feature-gated.
- The core crate remains free of framework, runtime, storage, queue, auth, and
  parser-generator dependencies unless specifically approved.
- Feature names and documentation agree with `Cargo.toml` and the
  [feature guide](docs/guides/features.md).
- No-default and all-features checks, the feature tree, and `cargo deny check`
  (when available) cover the change.

## Pull Requests

Use conventional commit-style PR titles where possible.
