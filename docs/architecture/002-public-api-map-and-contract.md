# Public API Map and Contract

## Scope

`scim-rs` is a SCIM 2.0 protocol engine. Its v2 public API provides resource
models, protocol message models, validation, parsing, projection, sorting,
bulk planning, error shapes, and optional HTTP-neutral helpers. It does not
mount routes, authenticate callers, authorize resource access, persist data,
or execute backend queries.

The [generated exact reference](public-api/README.md) answers what is public
today. This document records how the surface is organized and what callers can
rely on semantically.

## Canonical map

- Resource primitives, `User`, `Group`, and `EnterpriseUser`: resource DTOs,
  builders, JSON boundaries, and extension containers.
- Schema and extensions: standard metadata, `SchemaRegistry`, `Validator`,
  `ExtensionRegistry`, and `ServiceProviderConfig` capability descriptions.
- Request-shaping domains: filters, patch, projection, list/search, sorting,
  pagination, and bulk request/response planning.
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

The facade and intentional domain modules are the supported starting points.
An API named `*_raw` or an explicitly tolerant helper exposes a lower-level
boundary on purpose; normal paths should use the validating or strict entry
point named by its domain document.

## Compatibility decisions

Migration overrides are symbol-level records rather than separate architecture
proposals. The generator merges current rows from
`public-api-migration-overrides.csv` into the appropriate reference file. This
keeps exact changes, rename notes, compatibility aliases, and historical
decisions reviewable beside their symbols.

## Related docs

- [001 Naming, conventions, and facade](001-naming-conventions-and-facade.md)
- [004 Schema, validation, extensions, and service provider config](004-schema-validation-extensions-and-service-provider-config.md)
- [014 Feature-gated APIs](014-feature-gated-apis.md)
- [Generated facade](public-api/facade.md)
