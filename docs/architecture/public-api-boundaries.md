# Public API boundaries

## Scope

`scimera` is a SCIM 2.0 protocol engine. Its v2 public API provides resource
models, protocol message models, validation, parsing, projection, sorting,
Bulk ordering, error shapes, and optional HTTP-neutral helpers. It does not
mount routes, authenticate callers, authorize resource access, persist data,
or execute backend queries.

Rustdoc on [docs.rs](https://docs.rs/scimera) is the canonical rich item
documentation. The checked-in [generated reference](../reference/public-api/README.md)
provides a searchable, all-features inventory. This document records how the
surface is organized and what callers can rely on semantically.

## Canonical map

- `Scim`: the schema registry and limits, with one method for each request.
- Resource primitives, `User`, `Group`, and `EnterpriseUser`: resource DTOs,
  builders, JSON boundaries, and extension containers.
- Schema and extensions: standard metadata, `SchemaRegistry`, and
  `ServiceProviderConfig` capability descriptions.
- Request-shaping domains: filters, patch, projection, list/search, sorting,
  pagination, and Bulk execution order.
- Protocol boundaries: `ScimError`, `ErrorResponse`, `ScimStatus`, ETags,
  security-event claims, and `http` feature helpers.
- Compatibility and optional integrations: profiles, limits, test corpus
  metadata, and JSON Schema export.

## Contract boundaries

Public DTO fields intentionally support serde and SCIM document construction.
They are not a substitute for validation. Callers validate untrusted requests,
validate operation-specific output before returning it, and supply adapter
policy for authentication, authorization, tenancy, storage uniqueness,
pagination cursors, and transport responses.

Core behavior is synchronous and storage-agnostic. APIs represent protocol
intent and validated transformations; operations that require uniqueness
checks, persistence, asynchronous execution, or other service policy stay with
callers and adapters.

Each public item has one path. Most live in `scimera::v2`; `error`, `http`,
`security_event`, `schema_free`, and `testkit` are the only public modules. A
name with `unvalidated`, `tolerant`, or `schema_free` skips a check on purpose.
Any other method on `Scim` returns a checked value.

## Maintained public contract

Public API changes are documented in rustdoc and user-facing migration notes.
`tests/public_api.rs` asserts the intended facade and constructibility
contract, while `cargo-semver-checks` guards released compatibility in CI.
Together with domain tests and the generated-reference freshness check, these
are the maintained public contract. The generated inventory describes the
current surface; it does not replace rustdoc or encode migration decisions.

The intended migration direction is typed, explicit boundaries: SCIM
identifiers use `ScimId` and `ExternalId`, the standard Enterprise User
extension has singular typed storage on `User`, and request bodies become typed
values through `Scim`. `decode_unvalidated` covers documents from a peer. Compatibility aliases are
limited to cases that preserve wire behavior without obscuring the typed API.

## Related docs

- [001 Naming, conventions, and facade](../contributing/public-api-design.md)
- [004 Schema, validation, extensions, and service provider config](../guides/schema-validation-and-extensions.md)
- [Adapter and deployment contract](../guides/adapter-and-deployment-contract.md)
- [014 Feature-gated APIs](../guides/features.md)
