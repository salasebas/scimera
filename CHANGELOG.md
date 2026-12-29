# Changelog

All notable changes to this project will be documented in this file.

## Unreleased
## [0.1.0](https://github.com/salasebas/scimera/compare/v0.0.1...v0.1.0) - 2026-12-29 (`scimera`)


### Added

- [**breaking**] bind every SCIM operation to one configured Scim value ([#131](https://github.com/salasebas/scimera/pull/131))
- *(search)* [**breaking**] give GET and POST search one set of query policies ([#128](https://github.com/salasebas/scimera/pull/128))
- *(traceability)* freeze RFC 7643 source inventory ([#23](https://github.com/salasebas/scimera/pull/23))
- [**breaking**] rename primary crate to scimera

### Fixed

- *(projection)* project every valid resource and accept $ref in request paths ([#171](https://github.com/salasebas/scimera/pull/171))
- *(projection)* build and validate the exact response to each write ([#162](https://github.com/salasebas/scimera/pull/162))
- *(bulk)* [**breaking**] resolve circular references and preserve dependent writes ([#157](https://github.com/salasebas/scimera/pull/157))
- *(http)* [**breaking**] negotiate SCIM responses and check content types only for bodies ([#154](https://github.com/salasebas/scimera/pull/154))
- *(search)* accept complete lists and validate page ranges without a fixed cap ([#150](https://github.com/salasebas/scimera/pull/150))
- *(patch)* [**breaking**] protect required values and allow filtered remove retries ([#149](https://github.com/salasebas/scimera/pull/149))
- *(http)* [**breaking**] distinguish resource existence from ETag presence in conditional requests ([#151](https://github.com/salasebas/scimera/pull/151))
- *(http)* honor the first Prefer value and ignore unusable waits ([#153](https://github.com/salasebas/scimera/pull/153))
- *(patch)* [**breaking**] stop replace from deleting values the client did not send ([#141](https://github.com/salasebas/scimera/pull/141))
- *(schema)* [**breaking**] accept a stored password in PATCH results ([#139](https://github.com/salasebas/scimera/pull/139))
- *(patch)* [**breaking**] make add idempotent and keep the password ([#138](https://github.com/salasebas/scimera/pull/138))
- *(schema)* [**breaking**] follow RFC 7643 where its text and tables disagree ([#135](https://github.com/salasebas/scimera/pull/135))
- *(filter)* [**breaking**] compare the value of bare multi-valued attributes ([#129](https://github.com/salasebas/scimera/pull/129))
- *(security)* keep rejected values out of JSON error diagnostics ([#127](https://github.com/salasebas/scimera/pull/127))
- *(filter)* [**breaking**] stop counting flat and/or chains as nesting ([#124](https://github.com/salasebas/scimera/pull/124))
- *(security)* redact filter literals in Debug output ([#126](https://github.com/salasebas/scimera/pull/126))
- *(security)* redact raw extension and event values in Debug output ([#120](https://github.com/salasebas/scimera/pull/120))
- *(security)* keep password and writeOnly values out of responses ([#117](https://github.com/salasebas/scimera/pull/117))
- *(schema)* serialize the dateTime attribute type with its RFC name ([#114](https://github.com/salasebas/scimera/pull/114))
- *(bulk)* order long dependency chains without recursion ([#115](https://github.com/salasebas/scimera/pull/115))

### Other

- trim the standards policy and challenge SCIM decisions before coding ([#172](https://github.com/salasebas/scimera/pull/172))
- check Scimera over localhost with scim2-tester ([#156](https://github.com/salasebas/scimera/pull/156))
- *(patch)* guard immutable sub-attributes in pathless adds ([#148](https://github.com/salasebas/scimera/pull/148))
- stop saying the quick check covers the RFCs ([#147](https://github.com/salasebas/scimera/pull/147))
- remove duplicate tests and halve the slowest CI job ([#146](https://github.com/salasebas/scimera/pull/146))
- question past decisions and drop approval steps ([#140](https://github.com/salasebas/scimera/pull/140))
- keep issue links and pending work out of the repository ([#137](https://github.com/salasebas/scimera/pull/137))
- replace the RFC audit process with one support page per RFC ([#134](https://github.com/salasebas/scimera/pull/134))
- compare filter parsing with scim_v2 through the public APIs ([#116](https://github.com/salasebas/scimera/pull/116))
- regenerate the public API reference in the commit hook ([#132](https://github.com/salasebas/scimera/pull/132))
- pin nightly and raise the Dependabot patch cooldown ([#125](https://github.com/salasebas/scimera/pull/125))
- *(deps)* bump the cargo-dependencies group across 2 directories with 5 updates ([#84](https://github.com/salasebas/scimera/pull/84))
- drop the redundant human confirmation of the RFC set ([#119](https://github.com/salasebas/scimera/pull/119))
- *(rfc7644)* audit current behavior and correct guide claims ([#67](https://github.com/salasebas/scimera/pull/67))
- scope SCIM implementation comparisons and errata checks ([#87](https://github.com/salasebas/scimera/pull/87))
- refresh SCIM conformance, licensing and project checks ([#82](https://github.com/salasebas/scimera/pull/82))
- *(deps)* bump the cargo-dependencies group with 2 updates ([#69](https://github.com/salasebas/scimera/pull/69))
- *(deps)* bump the cargo-dependencies group with 4 updates ([#64](https://github.com/salasebas/scimera/pull/64))
- *(agents)* configure engineering skills
- *(rfcs)* record conformance audit findings ([#47](https://github.com/salasebas/scimera/pull/47))
- define RFC conformance policy ([#42](https://github.com/salasebas/scimera/pull/42))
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
