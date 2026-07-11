# Documentation Guide

This directory contains protocol reference material, support-boundary notes,
historical analysis, and architecture documentation. The numbered documents in
[architecture/](architecture/README.md) describe the current public API;
`architecture/public-api/` is generated exact symbol reference material.

This catalog is an audit and recommendation, not a deletion plan. Existing
external documents remain in place because the requested work is to classify
them first, several have inbound cross-links, and some retain unique evidence.

## Active reference

- [Bulk semantics](bulk-semantics.md) documents request validation,
  dependency planning, limits, and adapter-owned Bulk execution.
- [Compatibility semantics](compatibility-semantics.md) records the opt-in
  normalization rules and strict-boundary behavior for compatibility profiles.
- [Dependency policy](dependency-policy.md) states dependency selection and
  review expectations for the crate.
- [Filter semantics](filter-semantics.md) explains filter parsing, evaluation,
  neutral compilation, and backend responsibility.
- [Patch semantics](patch-semantics.md) defines PATCH validation, application,
  schema-aware behavior, and adapter transaction boundaries.
- [Projection semantics](projection-semantics.md) explains attribute selection,
  strict conflicts, and response-safety boundaries.
- [Search semantics](search-semantics.md) covers list/search DTOs, pagination,
  cursors, sorting, and backend-owned execution.
- [Standards traceability](standards-traceability.md) maps implemented behavior
  and boundaries to SCIM and related standards.
- [Support matrix](support-matrix.md) is the public capability and
  adapter-responsibility summary.
- [Validation semantics](validation-semantics.md) specifies registry-driven,
  structural, and operation-aware validation behavior.
- [Vendor flow validation](vendor-flow-validation.md) sets the evidence bar and
  sanitization rules for provider-shaped compatibility fixtures.

## Merge candidates

- [Comparison](comparison.md) compares the crate with adjacent SCIM options;
  it could become a maintained section of the support or project overview.
- [Design](design.md) records broad crate architecture and could merge into the
  public API architecture index and support-boundary material after a content
  pass.
- [SCIM v2 scope](scim-v2-scope.md) describes protocol scope and exclusions;
  it overlaps the support matrix and standards traceability and could merge
  into those references.

## Historical or archive candidates

- [Feature matrix](feature-matrix.md) is an older capability matrix. Preserve
  its unique JSON Schema notes and linked evidence before consolidation.
- [Fuzzing roadmap](fuzzing-roadmap.md) is historical testing-planning context
  that should move to an archive or issue-tracking history after review.
- [Release readiness](release-readiness.md) is a point-in-time release gate
  record rather than durable user documentation.
- [RustAuth SCIM extraction](rustauth-scim-extraction.md) preserves project
  provenance and extraction analysis.
- [SCIM server protocol audit](scim-server-protocol-audit.md) is a historical
  audit of server responsibilities and findings.
- [SCIM v2 parity](scim-v2-parity.md) is historical parity tracking whose
  remaining useful evidence should be incorporated into traceability docs.

## Delete candidate

- [License notes](license-notes.md) is superseded by `LICENSE` and
  `THIRD_PARTY_NOTICES.md`. It should be deleted only after a separate review
  confirms no unique package or attribution requirement remains.

No external documentation is deleted by this task. Before archival, preserve
unique material and redirect inbound links. Because `docs/**` is shipped in the
crate package today, archived material should ultimately move outside `docs/`
or the Cargo include list should be narrowed deliberately.
