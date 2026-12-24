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

Use the [method](rfcs/README.md) and [template](rfcs/TEMPLATE.md) to connect
each rule to a public call, enforcement point, test, and fixture or explicit
reason. Start with the [support matrix](support-matrix.md) for operation-level
questions. Check [source freshness](rfcs/coverage.md#source-freshness) before
relying on a recorded erratum.
