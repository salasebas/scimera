# Standards Traceability

Detailed SCIM evidence is maintained in the canonical
[RFC traceability directory](rfcs/README.md). This page is intentionally a
stable index for existing links; it does not duplicate requirement or
implementation evidence.

`scimera` is a protocol engine with typed resources, protocol messages,
validation and operation helpers, and optional HTTP-neutral metadata. It is not
a SCIM server, router, storage layer, authorization system, tenant model, queue,
or JWT/SET security and delivery implementation.

## Records

| Standard | Role | Canonical evidence |
|---|---|---|
| RFC 7642 | Informational definitions, scenarios, and requirements | [RFC 7642 record](rfcs/rfc7642.md) |
| RFC 7643 | Core schema | [RFC 7643 record](rfcs/rfc7643.md) |
| RFC 7644 | Protocol | [RFC 7644 record](rfcs/rfc7644.md) |
| RFC 9865 | Cursor pagination extension | [RFC 9865 record](rfcs/rfc9865.md) |
| RFC 9944 | Device schema extensions | [RFC 9944 record](rfcs/rfc9944.md) |
| RFC 9967 | Security Event Token profile | [RFC 9967 record](rfcs/rfc9967.md) |

The cross-RFC [coverage dashboard](rfcs/coverage.md) records audit state. All
normative inventories are currently incomplete, so no support percentage is
published.

## How evidence is recorded

The [traceability method](rfcs/README.md) defines BCP 14 interpretation,
requirement IDs, ownership, enforcement points, coverage states, evidence
fields, errata review, and the gates for declaring an RFC complete. The
[requirement template](rfcs/TEMPLATE.md) links each audited statement to:

```text
source -> public API -> implementation -> tests -> fixture or explicit reason
```

Section-level evidence in the current records is an initial navigation aid,
not a substitute for the literal requirement inventory.

## Document responsibilities

- [Support Matrix](support-matrix.md): concise public capability and boundary
  summary.
- [RFC coverage](rfcs/coverage.md): cross-RFC audit progress.
- Per-RFC records: canonical requirements, ownership, gaps, and evidence.
- [Architecture records](architecture/README.md): durable crate boundaries and
  invariants.
- [User guides](guides/README.md): task-oriented usage and adapter workflows.

Run `python3 scripts/check_rfc_traceability.py` after changing any RFC record.
The checker validates documentation structure and links; passing it is not a
semantic conformance or interoperability certification.
