# SCIM RFC Coverage

This is the cross-RFC audit dashboard. It summarizes the canonical records in
this directory; the public capability summary remains the
[support matrix](../support-matrix.md).

| RFC | Role | Current implementation view | Normative inventory | Errata review | Independent review | Requirements | Percentage |
|---|---|---|---|---|---|---|---|
| [RFC 7642](rfc7642.md) | Informational concepts and requirements | `partial` | `complete` | `complete` | `complete` | unavailable | unavailable |
| [RFC 7643](rfc7643.md) | Core schema | `partial` | `candidate` | `in-progress` | `not-started` | unavailable | unavailable |
| [RFC 7644](rfc7644.md) | Protocol | `partial` | `not-assessed` | `not-started` | `not-started` | unavailable | unavailable |
| [RFC 9865](rfc9865.md) | Cursor pagination extension | `partial` | `not-assessed` | `not-started` | `not-started` | unavailable | unavailable |
| [RFC 9944](rfc9944.md) | Device schema extensions | `missing` | `candidate` | `in-progress` | `not-started` | unavailable | unavailable |
| [RFC 9967](rfc9967.md) | Security Event Token profile | `partial` | `not-assessed` | `not-started` | `not-started` | unavailable | unavailable |

## What this dashboard means

`Current implementation view` is a conservative result of repository
reconnaissance, not a count of RFC obligations. It answers whether there is
useful implementation evidence today. It does not answer "what percentage of
the RFC is complete?"

RFC 7642 publishes the audit cardinalities established by its complete Gate A
inventory: 130 total cards and a 46-card obligation denominator. Those
cardinalities are distinct from the formal metadata/dashboard `Requirement
count` and the implementation-coverage numerator and percentage, which remain
`unavailable` while its implementation audit is `initial`. Gate B requires a
plan 024 evidence snapshot after plans 005 and 006 before those formal metrics
are published. RFC 7643 has candidate S00 cards and an omission-sensitive
expected catalog, but neither is an independently reviewed semantic
denominator. RFC 9944 has candidate cards and an in-progress errata review; the
other records remain `not-assessed`. Establishing each remaining denominator
requires a literal, section-by-section audit, including BCP 14 statements,
unkeyed normative prose, definitions, ABNF, schema tables, security prose,
normative references, and errata. See [the method](README.md) and the
[requirement-card template](TEMPLATE.md).

## Completion gates

| Gate | Automated? | Required evidence |
|---|---|---|
| Six published SCIM RFC records exist and use the standard metadata | Yes | `scripts/check_rfc_traceability.py` |
| Local documentation and evidence links resolve | Yes | Structural checker |
| Every normative statement has a stable card or reviewed exclusion | No | Completed per-RFC inventory |
| Errata have been reviewed and dispositioned | No | Per-RFC metadata and notes |
| Implemented claims link API, code, tests, and applicable fixtures | Partly | Checker plus human review |
| Adapter/deployment obligations are explicit | Partly | Requirement ownership and boundary review |
| A second reviewer compares the inventory with the source | No | `Independent review: complete` |
| Relevant Rust conformance and all-feature checks pass | Yes | CI and contributor checks |

The structural checker prevents drift. It cannot understand RFC semantics or
certify interoperability.
