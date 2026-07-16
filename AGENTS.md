# scim-rs Agent Guide

This is a Rust workspace for SCIM 2.0 types and helpers. Keep this file short
and operational: it should tell agents how to work in the repo, not restate the
README.

## Repo Shape

- `src/` contains the current implementation crate, published as `scim-rs`.
- `tests/` contains integration tests for public API behavior.
- The workspace currently has one package, but keep commands workspace-aware so
  future crates can be added without changing the workflow.
- The workspace forbids unsafe code.

## Working Rules

- Read the nearby code and tests before changing behavior. Prefer existing
  module boundaries and error styles.
- Keep diffs focused. Do not mix documentation cleanup, behavior changes, and
  dependency upgrades unless the task asks for it.
- Use `rg` / `rg --files` for searches.
- Do not commit generated/vendor trees or local scratch files.
- Do not add dependencies without proposing them first. Keep optional
  integrations behind feature flags.
- If a user has local changes, preserve them and work around them.
- Keep non-mechanical diffs reviewable. If a change grows large, split it into
  the smallest coherent stages.
- For any SCIM behavior change, update all affected records under `docs/rfcs/`
  using `docs/rfcs/README.md` and `docs/rfcs/TEMPLATE.md`. Trace requirement
  level, owner, enforcement, public API, implementation, tests, and fixture (or
  an explicit reason that no fixture applies). Identifying every affected RFC
  remains a required human review step.

## Checks

Run the narrowest checks that cover the touched code plus plausible side
effects:

```bash
cargo fmt --all --check
cargo clippy -p scim-rs --all-targets --all-features -- -D warnings
cargo nextest run -p scim-rs
cargo test -p scim-rs --doc
```

Use workspace-wide checks when touching shared configuration, workspace
features, release metadata, or multiple crates:

```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo nextest run --workspace
```

For feature boundaries, also check:

```bash
cargo check -p scim-rs --no-default-features
```

For PR/release gates that should match CI optional-feature coverage, also run:

```bash
cargo test --all-features
cargo test --examples --all-features
cargo doc --all-features --no-deps
```

For standards, parser, or protocol plans, run the all-features tests even when
the narrow package checks pass, because feature-gated conformance cases should
not be skipped locally. Also run:

```bash
python3 -m unittest discover -s scripts/tests -p 'test_*.py'
python3 scripts/check_rfc_traceability.py
```

If `cargo-nextest` is not installed, install it with
`cargo install --locked cargo-nextest`, or use `cargo test` as a fallback and
say so in the final note.

## Rust Style

- Prefer private modules and explicitly exported public crate API.
- Prefer explicit `Result` errors over panics.
- `unwrap_used`, `expect_used`, and `panic` are workspace `warn` lints; under
  `-D warnings` they fail builds, including tests.
- Avoid boolean or ambiguous `Option` parameters in public SCIM APIs. Prefer
  enums, named builders, or typed options when they make call sites
  self-documenting.
- When possible, make `match` statements exhaustive and avoid wildcard arms.
- New traits should include doc comments explaining their role and how
  implementations are expected to use them.
- Use inline format arguments, collapse nested `if` statements when clear, and
  prefer method references over redundant closures.
- In tests, return `Result<(), Box<dyn std::error::Error>>` and use `?` instead
  of `.unwrap()` / `.expect()` when fallible setup is needed.
- Prefer focused integration tests for public API behavior. Compare whole
  objects when practical, and avoid test-only helpers in implementation
  modules.
- Add unit tests inside `src/` only when they make private logic materially
  clearer to verify, such as lexer/parser edge cases, normalization helpers, or
  fail-closed validation branches that are awkward to reach through the public
  API. Keep those tests close to the module and avoid duplicating integration
  coverage.
- Keep SCIM parsing structured. Avoid ad hoc string parsing when a schema,
  filter, path, patch, or resource helper can express the behavior.
- Keep security-sensitive validation fail-closed. Missing, malformed, unknown,
  or unauthorized inputs should produce explicit crate errors once error types
  exist.
- Avoid growing large modules. Prefer new focused modules over extending files
  that have become hard to scan.

## Security-Sensitive Areas

Be especially conservative when changing:

- schema URNs, extension handling, and required attribute validation
- mutability, returned, uniqueness, readOnly, and writeOnly attribute behavior
- PATCH operation parsing, path resolution, and multi-valued attribute updates
- filter parsing and evaluation
- resource identifiers, external IDs, tenancy boundaries, and authorization
- password, token, secret, and sensitive attribute handling
- pagination, sorting, and bulk operation limits
- HTTP boundary helpers, storage integrations, or directory integrations

Add regression tests for security fixes.

## Docs And Releases

- Keep README claims aligned with `CHANGELOG.md` and implemented behavior.
- Keep `docs/support-matrix.md` concise; canonical requirement evidence belongs
  in `docs/rfcs/`. Do not publish RFC completion percentages while the
  normative inventory is incomplete.
- Do not hardcode future release versions in docs. This workspace uses
  release-plz and Conventional Commits to decide the next version.
- Keep `SECURITY.md` updated when adding security-sensitive behavior.
