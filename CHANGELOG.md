# Changelog

All notable changes to this project will be documented in this file.

## Unreleased

## [0.2.0](https://github.com/salasebas/scimera/compare/v0.1.0...v0.2.0) - 2026-07-16

### Added

- *(http)* add RFC 9967 async metadata helpers
- *(events)* add RFC 9967 decoded event DTOs
- *(schema)* add RFC 9967 security events capability
- *(api)* prepare 0.2 SCIM model ergonomics
- *(search)* add RFC 9865 cursor pagination DTOs
- *(patch)* add validated applier entry points
- *(schema)* design json-schema export
- *(http)* add neutral SCIM request helpers
- *(validation)* add operation-aware resource checks
- *(compat)* add vendor compatibility fixtures

### Fixed

- *(validation)* enforce ResourceType extension allow-lists
- *(schema)* preserve discovery metadata
- *(search)* normalize RFC 7644 index pagination
- *(error)* accept standard SCIM error shapes
- *(patch)* harden path grammar and schema validation
- *(filter)* enforce RFC 7644 grammar
- *(search)* bound projection query parsing
- *(projection)* reject inactive extension data
- *(patch)* validate low-level JSON results
- *(patch)* normalize schema-qualified core paths
- *(bulk)* reject non-resource operation paths
- *(etag)* enforce version semantics at protocol boundaries
- *(etag)* reject invalid opaque tag values
- *(user)* omit write-only password serialization
- validate ETag opaque values
- canonicalize core schema-qualified paths
- enforce descendant patch mutability
- *(patch)* enforce schema-aware default applier
- *(search)* bound pagination count
- restrict bulk operation path validation
- *(projection)* enforce returned metadata for typed resources
- enforce strong etag comparison for if-match
- *(bulk)* validate response statuses before failOnErrors
- *(projection)* add strict attributes exclusivity validation

### Other

- *(standards)* add RFC traceability framework
- *(docs)* generate public API reference by domain
- reorganize architecture and usage guides
- *(errors)* publish typed error API reference
- *(errors)* [**breaking**] adopt typed semantic error model
- *(api)* enforce public API regression gates
- *(api)* document public surface by domain
- *(api)* [**breaking**] standardize public protocol surface
- execute improvement plans 001-007
- *(conformance)* add standards parser corpus gates
- *(patch)* cover pathless nested mutability
- *(patch)* split JSON applier helpers and tests
- refresh SCIM engine status
- *(schema)* split standard registry builders
- *(conformance)* add SCIM corpus runner
- *(features)* align feature flags with public API
- *(schema)* add SCIM metadata parity coverage
- changes

### Added

- Prepared the next public API shape: resource and external identifiers use the
  wire-compatible `ScimId` and `ExternalId` newtypes; `User` stores the
  standard Enterprise User extension once through its singular typed surface;
  model JSON boundaries use explicit `from_json_*` and `to_json_*` helpers.
  Compatibility aliases remain limited to builder ergonomics that preserve the
  JSON wire shape; callers should migrate direct field access to the typed API.

## [0.1.0] - 2026-06-29

### Added

- SCIM 2.0 models for User, Group, EnterpriseUser, Schema, ResourceType,
  ServiceProviderConfig, ListResponse, SearchRequest, ErrorResponse, Bulk, and
  PATCH messages.
- Schema registry and validation helpers, including metadata parity coverage,
  custom extensions, ResourceType-required extension validation, operation-aware
  request/response checks, and sensitive write-only/returned-never response
  validation.
- Filter lexer, parser, evaluator, tolerant invalid-filter ingestion, neutral
  query compiler, and mapped single-field pushdown helpers.
- PATCH path parsing and JSON/typed PATCH application with mutability checks,
  primary normalization, schema-aware paths, noTarget/invalidPath errors, and
  rollback on failed multi-operation requests.
- Projection, sorting, list/query/search helpers, strict projection request
  validation, and registry-aware returned/caseExact behavior.
- Bulk request planning, dependency ordering, payload/operation limits,
  failOnErrors response limiting, and fail-closed malformed status handling.
- Meta, ETag, conditional request, HTTP-neutral request/response, and
  content-negotiation helpers behind the `http` feature.
- Vendor compatibility profiles and fixtures for Microsoft Entra, Okta,
  OneLogin, GoogleWorkspace no-op behavior, and custom null-array normalization.
- Conformance corpus runner and feature-gated `testkit` case metadata.
- Dependency-free JSON Schema Draft 2020-12 export behind the `json-schema`
  feature.
