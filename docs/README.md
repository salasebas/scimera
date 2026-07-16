# Documentation

The documentation has four complementary layers:

| Layer | Use it for |
|---|---|
| [Rustdoc](https://docs.rs/scim-rs) | Canonical rich item documentation, trait implementations, and tested API examples |
| [Generated public API reference](reference/public-api/README.md) | Searchable domain inventories of public paths, fields, variants, signatures, constructors, and methods |
| [User guides](guides/README.md) | End-to-end workflows, validation rules, limits, and adapter ownership |
| [Contributor and architecture records](contributing/public-api-design.md) | Normative API rules, crate boundaries, error architecture, and future ADRs |

Capability summaries remain in the [support matrix](support-matrix.md), while
RFC evidence lives in [standards traceability](standards-traceability.md).

Generated reference files are checked in for searchability and release-package
use, but they do not replace rustdoc.
