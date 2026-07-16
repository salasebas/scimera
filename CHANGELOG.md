# Changelog

All notable changes to this project will be documented in this file.

## Unreleased

### Added

- Established `scimera` as the canonical package and import, with a publishable
  compatibility facade that reexports the same API and forwards every feature.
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
