# Scimera agent guide

Scimera is a Rust SCIM 2.0 protocol engine. The root package implements the
API. `crates/scim-rs` reexports it and forwards features. Check both packages.

## Before editing

- Read nearby code and tests. Preserve local work, defaults, and public
  behavior outside the task. Propose new dependencies first.
- For public API changes, follow the [design rules](docs/contributing/public-api-design.md).
  Use [integration tests](tests) for public behavior. Test private logic
  in its module when the public API cannot expose the edge case clearly.
- Before changing or reviewing SCIM behavior, read the
  [standards policy](docs/standards-conformance.md). Check the exact text,
  errata, updates, incorporated references, and affected sections of the
  [RFC records](docs/standards-traceability.md). Identify the actor, direction,
  condition, required outcome, owner, and enforcement point before coding.
  A producer rule alone cannot justify rejecting input.
  For ambiguous rules or interoperability decisions, follow the
  [implementation comparison policy](docs/standards-conformance.md#implementation-comparisons).
- For security-sensitive paths, read [Security](SECURITY.md#scope).
  Keep validation fail-closed and add regression tests for security fixes.

## Before handoff

- For SCIM changes, update every affected record in the same PR using the
  [method](docs/rfcs/README.md) and [template](docs/rfcs/TEMPLATE.md).
  A human reviews the affected RFC set. Keep unaudited percentages unpublished.
- When a public claim changes, check the [support matrix](docs/support-matrix.md),
  README, guides, examples, generated reference, and security policy.
  Leave future version numbers to release-plz.
- Run focused tests, then `scripts/check`. See [Contributing](CONTRIBUTING.md)
  for prerequisites, optional checks, and the nextest fallback. Report gaps.

## Agent skills

### Issue tracker

Use [GitHub Issues](docs/agents/issue-tracker.md) for tickets and specs.

### Triage labels

Use the [five default states](docs/agents/triage-labels.md) for triage.

### Domain docs

Scimera has [one domain context](docs/agents/domain.md).
