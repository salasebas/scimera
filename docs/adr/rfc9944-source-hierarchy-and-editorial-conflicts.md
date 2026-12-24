# RFC 9944 source hierarchy and editorial conflicts

## Status

Proposed

## Context

RFC 9944 says that its appendix JSON Schema and OpenAPI representations are
non-normative, but also calls the representations normative and contains
conflicts between the narrative, tables, examples, appendices, IANA registry,
and incorporated RFCs. Implementing one representation without an explicit
hierarchy would silently turn an editorial conflict into wire behavior.

This record covers A-01, A-02, A-03, A-04, A-16, A-23, A-35, and A-36.

## Options

1. Treat the appendices as generated truth. This is convenient, but contradicts
   Section 1.3 and imports known type, mutability, uniqueness, and naming errors.
2. Prefer the body narrative and attribute tables, using examples and
   appendices only as non-normative corroboration. Record contradictions as
   local proposals and block behavior where the body itself remains ambiguous.
3. Select whichever representation is easiest for each attribute. This would
   be unpredictable and impossible to audit.

## Decision

Use option 2, subject to human Gate A approval.

- A-01: body narrative and tables outrank appendices; appendices remain
  examples and cannot independently establish metadata.
- A-02: propose `subjectName.caseExact=false` from the specific prose, while
  preserving the original certificate name for X.509 matching. This remains
  blocked pending human review because Table 2 and Appendix A say `true`.
- A-03: propose singular `certificateInfo`; the word “multivalued” in Section
  6.3.1 is treated as an editorial defect, not a shape change.
- A-04: propose the X.509 Subject locator as RFC 5280 Section 4.1.2.6, not the
  cited Issuer section 4.1.2.4. SubjectAltName remains Section 4.2.1.6.
- A-16: propose treating `fdoVoucher` as opaque, case-preserving secret data
  governed by body Table 6 (`writeOnly`, `never`, uniqueness `None`). Appendix
  A.7 conflicts only on uniqueness (`Manufacturer`); Appendix B.6 separately
  conflicts by setting `writeOnly:false`. Neither appendix authorizes
  case-folding, response exposure, or manufacturer uniqueness.
- A-23: use the body token `EndpointApp` and `$ref`. Correct Appendix A.9's
  scalar `referenceTypes: "EndpointApps"` to the RFC 7643 Section 7 array form
  `referenceTypes: ["EndpointApp"]`; independently correct Appendix B.8 `ref`
  to `$ref`.
- A-35: do not resolve the `subjectName` requiredness conflict. The table says
  required while prose says not required; operation/authentication contexts
  require Gate A disposition before an API or validator is implemented.
- A-36: propose SCIM String plus a URL constraint for `mudUrl`, preserving the
  body wire type rather than importing Appendix A's SCIM `reference` type.

The corresponding local errata candidates are recorded in
[`rfc9944-errata-proposals.md`](https://github.com/salasebas/scimera/blob/69d09e5/docs/rfcs/rfc9944-errata-proposals.md).
No proposal in this ADR is an accepted wire or API decision.

## Consequences

Production RFC 9944 behavior remains blocked until Gate A. Schema builders must
not be generated from the appendices. Tests added during Phase 0 can identify
future behavior, but remain pending and are not conformance evidence.
