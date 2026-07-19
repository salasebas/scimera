# Documentation

The documentation has five complementary layers:

| Layer | Use it for |
|---|---|
| [Rustdoc](https://docs.rs/scimera) | Canonical rich item documentation, trait implementations, and tested API examples |
| [Generated public API reference](reference/public-api/README.md) | Searchable domain inventories of public paths, fields, variants, signatures, constructors, and methods |
| [User guides](guides/README.md) | End-to-end workflows, validation rules, limits, and adapter ownership |
| [Contributor and architecture records](contributing/public-api-design.md) | Normative API rules, crate boundaries, error architecture, and future ADRs |
| [RFC traceability](rfcs/README.md) | Requirement ownership, implementation/test/fixture evidence, gaps, errata review, and audit state |

Capability summaries remain in the [support matrix](support-matrix.md), while
the stable [standards traceability index](standards-traceability.md) points to
the canonical [per-RFC records](rfcs/README.md).

All new and changed SCIM behavior follows the
[standards conformance policy](standards-conformance.md). That policy defines
how maintainers interpret requirement levels and scope; the per-RFC records
remain the canonical requirement and evidence store.

Generated reference files are checked in for searchability and release-package
use, but they do not replace rustdoc.
