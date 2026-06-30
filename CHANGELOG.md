# Changelog

All notable changes to this project will be documented in this file.

## [0.2.0](https://github.com/salasebas/scim-rs/compare/v0.1.0...v0.2.0) - 2026-06-30

### Added

- *(patch)* add validated applier entry points
- *(schema)* design json-schema export
- *(http)* add neutral SCIM request helpers
- *(validation)* add operation-aware resource checks
- *(compat)* add vendor compatibility fixtures

### Fixed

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

- *(patch)* cover pathless nested mutability
- *(patch)* split JSON applier helpers and tests
- refresh SCIM engine status
- *(schema)* split standard registry builders
- *(conformance)* add SCIM corpus runner
- *(features)* align feature flags with public API
- *(schema)* add SCIM metadata parity coverage
- changes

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
