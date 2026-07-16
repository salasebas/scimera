# RFC Traceability

This directory is the canonical, requirement-oriented record of how
`scim-rs` relates to the published SCIM specifications. It records both crate
behavior and behavior deliberately left to an adapter or deployment. It is not
a claim that the crate is a complete SCIM server.

The public [support matrix](../support-matrix.md) remains the concise answer to
"what can I use today?" [Standards traceability](../standards-traceability.md)
is a stable index into these records. Detailed evidence belongs here so those
two documents do not drift into competing sources of truth.

## Authoritative sources

- [BCP 14: requirement-keyword interpretation](https://www.rfc-editor.org/info/bcp14)
- [RFC 7642: Definitions, Overview, Concepts, and Requirements](https://www.rfc-editor.org/info/rfc7642)
- [RFC 7643: Core Schema](https://www.rfc-editor.org/info/rfc7643)
- [RFC 7644: Protocol](https://www.rfc-editor.org/info/rfc7644)
- [RFC 9865: Cursor-Based Pagination](https://www.rfc-editor.org/info/rfc9865)
- [RFC 9944: Device Schema Extensions](https://www.rfc-editor.org/info/rfc9944)
- [RFC 9967: Security Event Token Profile](https://www.rfc-editor.org/info/rfc9967)

Each RFC record links its official HTML text and errata page. A review must
use the RFC text and accepted errata, not a blog post, generated summary, or a
keyword search alone.

## BCP 14 levels

BCP 14 defines equivalent spellings; this project stores the original spelling
and one canonical level so no meaning is lost.

| Original keyword | Canonical level | Meaning for this project |
|---|---|---|
| `MUST`, `REQUIRED`, `SHALL` | `must` | Required whenever its applicability condition holds |
| `MUST NOT`, `SHALL NOT` | `must-not` | Prohibited whenever its applicability condition holds |
| `SHOULD`, `RECOMMENDED` | `should` | Expected default; deviation requires a documented, understood reason |
| `SHOULD NOT`, `NOT RECOMMENDED` | `should-not` | Expected prohibition; deviation requires a documented, understood reason |
| `MAY`, `OPTIONAL` | `may` | Optional capability or behavior |
| No BCP 14 keyword | `unkeyed-normative` | An enforceable rule found in prose, ABNF, a schema table, or an invariant |
| No BCP 14 keyword | `definition` | Terminology or context tracked for interpretation, not automatically an implementation obligation |

Only uppercase keywords have the special BCP 14 meaning when the RFC invokes
BCP 14. `SHOULD` does **not** mean "put this behind a feature flag". A feature
flag may be a suitable API design for a genuinely optional capability, but the
requirement level and the activation mechanism are separate decisions.

A `MUST NOT` may be implemented by rejecting input, making an invalid state
unrepresentable, omitting prohibited output, or requiring an adapter control.
The requirement card must name the actual enforcement point; "validated" by
itself is not evidence.

Definitions are kept distinct from unkeyed normative rules. A definition card
may explain how the API models a term, but it is excluded from obligation
coverage unless a separate normative rule requires behavior based on it.

## Ownership and enforcement

Every requirement is assigned an owner:

- `crate`: fully enforceable in protocol types or helpers.
- `adapter`: requires routing, storage, authorization, execution, or another
  application boundary outside this crate.
- `deployment`: requires operational policy such as TLS, key management, rate
  limits, or audit controls.
- `shared`: the crate can enforce part, while an adapter or deployment must
  finish the behavior.
- `informational`: contextual material with no implementation obligation.

The enforcement field uses one or more of `compile-time`, `parse`,
`validation`, `operation`, `serialization`, `adapter-contract`, and
`documentation`.

## Coverage states

- `complete`: all behavior in the individual requirement card is implemented
  at its assigned boundary and has the required evidence.
- `partial`: some behavior or evidence exists, but a named part is missing.
- `missing`: the applicable behavior is not implemented.
- `not-applicable`: the requirement does not apply to this library boundary;
  the card must explain why and usually identify the real owner.

These states describe individual requirements. An RFC cannot be declared
complete merely because its section-level overview looks strong.

## Record shape

The per-RFC files currently contain an initial section-level evidence map and
an explicitly incomplete normative inventory. During the literal audit, each
normative statement becomes a stable card copied from [the template](TEMPLATE.md):

```text
RFC text -> requirement ID -> owner/enforcement -> public API -> code
         -> tests -> fixture or explicit reason that no fixture applies
```

Requirement IDs use `rfcNNNN-SECTION-NNN`, for example
`rfc7644-3.4.2.2-001`. A statement with several independently testable duties
is split into several cards. A conditional statement records its `Applies
when` condition rather than pretending it is universal.

Fixtures are required when a wire representation or RFC example materially
helps prove behavior. Otherwise the card records `none — <reason>`. Fixtures
are evidence, not certification by themselves.

## Audit workflow

1. Read every section, appendix, normative reference incorporated by the RFC,
   and the RFC Editor errata record.
2. Inventory uppercase BCP 14 statements and then manually inspect definitions,
   ABNF, tables, schema metadata, security requirements, and normative prose
   without a keyword.
3. Create or update requirement cards. Preserve the RFC's original keyword,
   applicability condition, and a concise paraphrase; link to the exact source
   section instead of copying long RFC passages.
4. Assign ownership and enforcement before judging implementation coverage.
5. Link the public API, implementation, tests, and fixtures. Record gaps
   explicitly, including gaps in adapter contracts and documentation.
6. Run `python3 scripts/check_rfc_traceability.py` and the tests required by
   [CONTRIBUTING.md](../../CONTRIBUTING.md).
7. Have a reviewer independently compare the inventory with the RFC and
   errata. Record that review in the RFC metadata.

Keyword extraction may generate audit candidates, but it cannot prove the
inventory complete: requirements also live in tables, ABNF, definitions,
examples with normative surrounding text, and unkeyed security prose.

## When an RFC is complete

An RFC may be marked complete only when all of these gates are satisfied:

- `Normative inventory` is `complete` after a section-by-section audit.
- `Errata review` is `complete` and accepted errata are reflected or explained.
- Every applicable requirement has an owner, enforcement point, and coverage.
- Every `complete` requirement links implementation plus test evidence; wire
  behavior also links a fixture or explains why one is inapplicable.
- Every `partial`, `missing`, and `not-applicable` card explains the gap or
  boundary without hiding it from the public support matrix.
- `Independent review` is `complete`.
- The structural checker and all relevant all-feature Rust tests pass.

Until the normative inventory is complete, no percentage is published. A
percentage over an unknown denominator would look precise while being
misleading. Once the inventory is audited, percentages may be computed from
individual cards. The checker calculates the complete requirement percentage
as `complete / (complete + partial + missing)`; `not-applicable` and
`definition` cards are excluded from that denominator. Percentages may also be
broken down by owner for analysis, but they still do not amount to
interoperability certification.

Numeric percentages are published only in a per-RFC `Coverage percentage`
field and its checker-synchronized dashboard row. The README, support matrix,
and standards index link to that dashboard instead of carrying free-form
percentage claims.

## Automation boundary

`scripts/check_rfc_traceability.py` validates the shape of this documentation:
the six RFC records, official URLs, audit metadata, allowed values, unique
requirement IDs, required evidence fields, and local links. It deliberately
does not declare semantic RFC conformance. That conclusion requires the human
audit and independent review described above.
