# Changelog

All notable changes to this project will be documented in this file.

## Unreleased
## [0.1.0](https://github.com/salasebas/scimera/compare/v0.0.1...v0.1.0) - 2026-07-17 (`scimera`)


### Added

- *(traceability)* freeze RFC 7643 source inventory ([#23](https://github.com/salasebas/scimera/pull/23))
- [**breaking**] rename primary crate to scimera

### Other

- define SCIM adapter and deployment contract ([#30](https://github.com/salasebas/scimera/pull/30))
- *(rfc7642)* assign security and cross-RFC ownership ([#28](https://github.com/salasebas/scimera/pull/28))
- *(rfc7642)* inventory section 3 use-case requirements ([#27](https://github.com/salasebas/scimera/pull/27))
- *(rfc7642)* inventory concepts and scenario flows ([#26](https://github.com/salasebas/scimera/pull/26))
- *(rfc9944)* establish phase 0 baseline ([#24](https://github.com/salasebas/scimera/pull/24))
- *(deps)* bump the cargo-dependencies group across 1 directory with 2 updates ([#18](https://github.com/salasebas/scimera/pull/18))
- *(rfc7642)* record source manifest and errata ([#22](https://github.com/salasebas/scimera/pull/22))
- *(rfc7642-001)* harden traceability schema and checker ([#21](https://github.com/salasebas/scimera/pull/21))
- *(standards)* add RFC traceability framework
- *(docs)* generate public API reference by domain
- reorganize architecture and usage guides

## [0.1.0](https://github.com/salasebas/scimera/compare/b5b1fa0e09017bbf080d513a505d9eb2d54eca64...v0.1.0) - 2026-07-17 (`scimera`)

### Added

- *(traceability)* freeze RFC 7643 source inventory ([#23](https://github.com/salasebas/scimera/pull/23))
- [**breaking**] `scimera` 0.1.0 replaces the 0.0.1 re-export facade over
  `scim-rs` 0.1.0 with the canonical protocol engine. Upgrading includes the
  typed semantic error model and standardized public protocol surface documented
  in the `scim-rs` 0.2.0 section below; `scim-rs` 0.2.0 is now the compatibility
  facade.

### Other

- define SCIM adapter and deployment contract ([#30](https://github.com/salasebas/scimera/pull/30))
- *(rfc7642)* assign security and cross-RFC ownership ([#28](https://github.com/salasebas/scimera/pull/28))
- *(rfc7642)* inventory section 3 use-case requirements ([#27](https://github.com/salasebas/scimera/pull/27))
- *(rfc7642)* inventory concepts and scenario flows ([#26](https://github.com/salasebas/scimera/pull/26))
- *(rfc9944)* establish phase 0 baseline ([#24](https://github.com/salasebas/scimera/pull/24))
- *(deps)* bump the cargo-dependencies group across 1 directory with 2 updates ([#18](https://github.com/salasebas/scimera/pull/18))
- *(rfc7642)* record source manifest and errata ([#22](https://github.com/salasebas/scimera/pull/22))
- *(rfc7642-001)* harden traceability schema and checker ([#21](https://github.com/salasebas/scimera/pull/21))
- *(standards)* add RFC traceability framework
- *(docs)* generate public API reference by domain
- reorganize architecture and usage guides

## [0.2.0](https://github.com/salasebas/scimera/compare/11325da8f399fc90a320c39797048da93a511a99...v0.2.0) - 2026-07-17 (`scim-rs`)

### Added

- Established `scimera` 0.1.0 as the canonical package and import, and
  published `scim-rs` 0.2.0 as a compatibility facade that reexports the same
  API and forwards every feature.
- Prepared the next public API shape: resource and external identifiers use the
  wire-compatible `ScimId` and `ExternalId` newtypes; `User` stores the
  standard Enterprise User extension once through its singular typed surface;
  model JSON boundaries use explicit `from_json_*` and `to_json_*` helpers.
  Compatibility aliases remain limited to builder ergonomics that preserve the
  JSON wire shape; callers should migrate direct field access to the typed API.
- *(http)* add RFC 9967 async metadata helpers
- *(events)* add RFC 9967 decoded event DTOs
- *(schema)* add RFC 9967 security events capability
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
- *(standards)* harden RFC 7642 traceability schema and checker
- *(rfc7642)* record source manifest and errata
- *(deps)* bump the cargo-dependencies group across 1 directory with 2 updates

## [0.1.0] - 2026-06-29 (`scim-rs`)

### Added

- Initial `scim-rs` crate structure.
- SCIM core schema URN constants.
- `ResourceKind` helpers for core schema URNs and collection endpoints.
