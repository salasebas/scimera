# Scimera

The root crate implements SCIM 2.0. `crates/scim-rs` reexports it and forwards
features. Check both packages. Preserve unrelated work and behavior.

Question existing decisions against the caller's need and the applicable RFC.
Fix mistakes in scope. Make necessary changes, including breaking API changes
and dependencies, without asking first. Explain them in the PR.

- For public APIs, follow the [design rules](docs/public-api-design.md).
- Before changing or reviewing SCIM behavior, read the
  [standards policy](docs/standards-conformance.md). For ambiguous rules or
  interoperability choices, follow its [comparison policy](docs/standards-conformance.md#implementation-comparisons).
- For security-sensitive work, read [Security](SECURITY.md#scope), fail closed
  and add regression tests.
- For terminology and ownership, use the [domain context](docs/agents/domain.md).
  For issues, use the [tracker](docs/agents/issue-tracker.md) and
  [triage labels](docs/agents/triage-labels.md).

For SCIM changes, cite the RFC section in the PR and add a test. Update
[RFC support](docs/support-matrix.md) when a capability or gap changes.
Check affected public claims, examples and security guidance. Leave version
numbers to release-plz.

Run focused tests, then `scripts/check`. See [Contributing](CONTRIBUTING.md)
for setup and fallback checks. Report gaps and any questionable past decisions
with evidence and a recommendation.
