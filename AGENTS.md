# Scimera agent guide

Scimera is a Rust SCIM 2.0 protocol engine. The root package implements the
API. `crates/scim-rs` reexports it and forwards features. Check both packages.

## Before editing

- Read nearby code and tests. Preserve local work, defaults, and public
  behavior outside the task.
- Make the changes the task needs without asking for approval, including
  breaking API changes and new dependencies. Explain them in the PR.
- Treat existing code, tests, docs, and ADRs as past decisions to question.
  Check each one your task relies on against the RFC and the caller's need.
  Fix a wrong one when the task covers it.
- Fix or file a bug in the library's behavior only when normal use reaches it:
  a message that a real client or service provider sends, or an adapter that
  uses an API for its documented purpose. Reproduce it through the public API
  and find exactly what triggers it. Check whether a guide, an example, or a
  real product produces that input, even when the RFC forbids it.
  - When only contrived input reaches it, leave the code and the tracker alone.
    Tell the user what triggers it and why normal use does not.
  - When you cannot tell, tell the user what evidence is missing.
  - Data loss, security flaws, and accepting input that a mandatory rule tells
    the crate to reject always count. Report security flaws
    [privately](SECURITY.md#reporting-a-vulnerability).
- For public API changes, follow the [design rules](docs/contributing/public-api-design.md).
  Use [integration tests](tests) for public behavior. Test private logic
  in its module when the public API cannot expose the edge case clearly.
- Before changing or reviewing SCIM behavior, read the
  [standards policy](docs/standards-conformance.md). Check the exact text,
  errata, updates, and incorporated references. Identify the actor, direction,
  condition, required outcome, owner, and enforcement point before coding.
  A producer rule alone cannot justify rejecting input.
  For ambiguous rules or interoperability decisions, follow the
  [implementation comparison policy](docs/standards-conformance.md#implementation-comparisons).
- For security-sensitive paths, read [Security](SECURITY.md#scope).
  Keep validation fail-closed and add regression tests for security fixes.

## Before handoff

- For SCIM changes, cite the RFC section in the PR and add a test. If a
  capability or gap changes, update its page in
  [RFC support](docs/support-matrix.md) in the same PR.
- When a public claim changes, check the README, guides, examples, generated
  reference, and security policy.
  Leave future version numbers to release-plz.
- Run focused tests, then `scripts/check`. See [Contributing](CONTRIBUTING.md)
  for prerequisites, optional checks, and the nextest fallback. Report gaps.
- In your final message, list each past decision that looks wrong or has no
  stated reason, with the evidence and your recommendation.

## Agent skills

### Issue tracker

Use [GitHub Issues](docs/agents/issue-tracker.md) for tickets and specs.

### Triage labels

Use the [five default states](docs/agents/triage-labels.md) for triage.

### Domain docs

Scimera has [one domain context](docs/agents/domain.md).
