# scimera Agent Guide

This is a Rust workspace for SCIM 2.0 types and helpers. Keep this file short
and operational: it should tell agents how to work in the repo, not restate the
README.

## Repo Shape

- `src/` contains the current implementation crate, published as `scimera`.
- `crates/` contains the publishable compatibility facade, which reexports the
  root implementation and forwards its features.
- `tests/` contains integration tests for public API behavior.
- The workspace contains these two packages; full gates must cover both.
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

Run focused checks while iterating, then use the workspace gate before handing
off changes:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo check --workspace --no-default-features
cargo check --workspace --all-features
cargo nextest run --workspace --all-features
cargo test --workspace --doc --all-features
cargo test -p scimera --examples --all-features
cargo doc --workspace --all-features --no-deps
```

For standards, parser, or protocol plans, run the full workspace gate above
because feature-gated conformance cases should not be skipped locally. Also
run:

```bash
python3 -m unittest discover -s scripts/tests -p 'test_*.py'
python3 scripts/check_rfc_traceability.py
```

If `cargo-nextest` is not installed, install it with
`cargo install --locked cargo-nextest`, or use
`cargo test --workspace --all-features` as a fallback and say so in the final
note.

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

## Agent skills

### Issue tracker

Issues and PRDs are tracked in GitHub Issues. See
`docs/agents/issue-tracker.md`.

### Triage labels

Triage uses the five default workflow labels. See
`docs/agents/triage-labels.md`.

### Domain docs

Domain documentation uses a single-context layout. See
`docs/agents/domain.md`.
