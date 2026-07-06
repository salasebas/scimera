# scim_v2 0.4.0 Parity Audit

## Source Version

Audit run: 2026-07-06.

| Field | Value |
|---|---|
| Crate | `scim_v2` |
| Audited version | `0.4.0` |
| crates.io `max_version` / `newest_version` | `0.4.0` / `0.4.0` |
| Published | 2026-04-26T07:22:34.535604Z |
| Repository | `https://github.com/ShiftControl-io/scim-v2-rust` |
| License | MIT |
| Edition | 2024 |
| Rust version | 1.85 |
| Archive inspected | `/tmp/scim_v2-0.4.0.crate`, unpacked at `/tmp/scim_v2-0.4.0` |

No newer `scim_v2` version was reported by crates.io during this audit.

## Summary

`scim-rs` should not claim exact API parity with `scim_v2`. The useful
protocol deltas from `scim_v2` 0.4.0 are either covered, covered differently
through stricter protocol surfaces, or intentionally out of scope for this
crate.

| Area | Classification | Result |
|---|---|---|
| JSON `test_data` fixtures | Covered | All ten PATCH operation fixtures and the JumpCloud/Entra vendor fixtures are already present. PATCH fixtures are canonical-JSON equivalent; several local files are only reformatted. |
| Public model wire shapes | Covered differently | Core User, Group, EnterpriseUser, discovery, search, list, PATCH, and error message shapes exist with native `scim-rs` builders, typed identifiers, validation, and extension handling. |
| Serde casing and SCIM field names | Covered | SCIM camelCase, `$ref`, uppercase `Resources`, `Operations`, and extension URN object fields are covered by public serde tests. |
| PATCH parsing and application | Stricter in scim-rs | `scim_v2` parses `PatchOp`; `scim-rs` parses the same fixtures and applies them to JSON plus typed User/Group resources, with optional message validation and rollback. |
| Schema metadata and discovery | Covered differently | `scim-rs` keeps a native schema registry instead of copying `scim_v2` schema JSON wholesale. The registry covers the reference attribute sets and additional RFC/common metadata. |
| Server, storage, routing, auth, async runtime, provider behavior | Intentionally out of scope | These belong above a protocol crate boundary. |
| Additional implementation source or dependencies | Rejected - not worth copying | No `scim_v2` implementation source, generated LALRPOP parser, or parser dependencies are needed. |
| Follow-up parity gaps | Gap - plan needed | None identified for `scim_v2` 0.4.0 in this docs audit. |

## Public Model Coverage

| `scim_v2` 0.4.0 surface | `scim-rs` surface | Classification | Notes |
|---|---|---|---|
| `User<T>` | `User` | Covered differently | `scim_v2` makes IDs generic and `user_name` a `String`. `scim-rs` uses `ScimId`/`ExternalId`, optional wire fields, builders, dynamic extensions, and explicit strict validation for required attributes. |
| User complex attributes | `user::*` complex attributes | Covered | Name, emails, addresses, phone numbers, IMS, photos, groups, entitlements, roles, and X.509 certificates are represented with SCIM casing and `$ref` where applicable. |
| `Group<T>` and `Member<T>` | `Group` and `group::Member` | Covered differently | Generic member IDs are not copied. `scim-rs` uses `ScimId`, vector defaults, builders, and schema-aware validation. |
| `EnterpriseUser` and `Manager` | `EnterpriseUser` and manager fields | Covered differently | `scim-rs` stores the standard EnterpriseUser extension as a typed field and removes duplicate shadow storage from custom extensions. |
| `Meta` | `Meta` | Covered | Common metadata fields round-trip and are registered as read-only schema metadata. |
| `Schema`, `Attributes`, `SubAttributes` | `Schema`, `SchemaAttribute` | Covered differently | `scim-rs` uses typed enums for attribute type, mutability, returned, and uniqueness instead of raw strings. |
| `ResourceType` and `SchemaExtension` | `ResourceType`, `ResourceTypeExtension` | Covered differently | The default User ResourceType keeps EnterpriseUser optional; a separate helper exposes a required EnterpriseUser extension shape. |
| `ServiceProviderConfig` | `ServiceProviderConfig` | Covered differently | The common capability shape is covered. `scim-rs` also has builder support for pagination and RFC 9967 security events metadata. |
| `SearchRequest<F>` and `ListQuery<F>` | `SearchRequest`, `ListQuery`, tolerant variants | Covered differently | `scim-rs` includes projection parsing, sorting, cursor/index pagination validation, and tolerant invalid-filter ingestion. |
| `ListResponse<T>` | `ListResponse<T>` | Covered differently | `scim-rs` preserves uppercase `Resources` and validates page shape. Heterogeneous dispatch is handled by `AnyResource`. |
| `Resource<T>` | `AnyResource` | Stricter in scim-rs | `scim-rs` rejects ambiguous, unknown, missing, and extension-only discriminators, and also supports ServiceProviderConfig discovery dispatch. |
| `PatchOp`, `PatchOperation`, `OperationTarget` | `PatchRequest`, `PatchOperation`, `PatchOp` | Covered differently | Same message and operation concepts, but `scim-rs` separates parsing, validation, and application. |
| `ScimHttpError` and `SCIMError` | `ErrorResponse`, `ScimError`, `ScimType`, `ScimStatus` | Stricter in scim-rs | `scim-rs` validates exact error schemas, status strings, and SCIM error keywords. |
| `Filter`, `MaybeFilter`, `PatchPath` | `Filter`, `MaybeFilter`, `PatchPath`, `QueryExpr` | Covered differently | Both parse SCIM filter/path syntax and support tolerant invalid-filter capture. `scim-rs` adds evaluation and query compilation. |

## Serde Wire Shapes

| Wire shape | Classification | Notes |
|---|---|---|
| SCIM camelCase fields such as `userName`, `displayName`, `externalId`, `startIndex`, `itemsPerPage` | Covered | Public serde tests round-trip User, Group, ListResponse, SearchRequest, PatchRequest, and ErrorResponse shapes. |
| Relationship `$ref` fields | Covered | User group references, Group members, and Enterprise User manager references use `$ref` on the wire. |
| EnterpriseUser extension object keyed by `urn:ietf:params:scim:schemas:extension:enterprise:2.0:User` | Covered differently | `scim-rs` exposes typed EnterpriseUser access and keeps the serialized extension object singular. |
| PATCH `Operations` and case-insensitive `op` values | Covered | Copied fixtures cover lowercase operations; parser tests cover message validation and operation shape. |
| `ListResponse.Resources` uppercase member | Covered | `scim-rs` preserves the SCIM uppercase field. |
| `Role.primary` string boolean compatibility from `scim_v2` | Covered differently | `scim-rs` keeps core serde strict and applies string-primary coercion through the Microsoft Entra compatibility profile only. |
| User `password` | Stricter in scim-rs | `scim-rs` accepts password on input but omits it from serialized responses because the schema marks it write-only/returned never. |
| Empty multi-valued attributes | Covered differently | `scim_v2` uses `Option<Vec<_>>`; `scim-rs` defaults repeated attributes to empty vectors and omits empty vectors when serializing. |

## PATCH Examples and Semantics

The `scim_v2` 0.4.0 archive contains ten `src/test_data/operations_*.json`
PATCH examples. All ten are present under
`fixtures/reference/scim_v2/patch_operations/`.

| Fixture group | Classification | Notes |
|---|---|---|
| `operations_01.json` through `operations_10.json` | Covered | Canonical JSON comparison matches the reference archive. Files 05-09 are locally reformatted only. |
| JSON resource application | Stricter in scim-rs | Tests apply all ten fixtures to JSON resources. |
| Typed User/Group application | Stricter in scim-rs | Tests apply the relevant fixtures through typed `User` and `Group` paths. |
| PATCH request validation | Stricter in scim-rs | Validated entry points reject wrong message schemas, extra schemas, invalid pathless values, missing paths, empty operations, and operation-limit overflow before mutating targets. |

No additional PATCH fixture from `scim_v2` 0.4.0 is missing.

## Schema Metadata and Discovery

The reference archive includes these schema JSON documents:

| Reference JSON | Reference id | Attributes | Classification |
|---|---:|---:|---|
| `enterprise_user.json` | `urn:ietf:params:scim:schemas:extension:enterprise:2.0:User` | 6 | Covered |
| `group.json` | `urn:ietf:params:scim:schemas:core:2.0:Group` | 2 | Covered |
| `resource_type.json` | `urn:ietf:params:scim:schemas:core:2.0:ResourceType` | 6 | Covered differently |
| `scim_schema.json` | `urn:ietf:params:scim:schemas:core:2.0:Schema` | 4 | Covered differently |
| `service_provider_config.json` | `urn:ietf:params:scim:schemas:core:2.0:ServiceProviderConfig` | 7 | Covered differently |
| `user.json` | `urn:ietf:params:scim:schemas:core:2.0:User` | 21 | Covered |

`scim-rs` does not copy those JSON files into the registry. Instead,
`SchemaRegistry::scim_v2()` registers native `Schema` values and ResourceType
metadata. Existing tests cover the `scim_v2` reference attribute names,
canonical values, reference types, mutability, returned behavior, binary
metadata, discovery common `meta` attributes, and serialized discovery
resources.

The reference crate's Rust model and embedded schema JSON are not identical in
all details. For example, the `ServiceProviderConfig` Rust model has `etag`,
while the embedded schema JSON lists only seven capability/authentication
attributes. `scim-rs` follows its native registry and standards tests rather
than copying those inconsistencies.

## Fixture Coverage

| Reference data | Local coverage | Classification | Decision |
|---|---|---|---|
| `src/test_data/operations_01.json` through `operations_10.json` | `fixtures/reference/scim_v2/patch_operations/` plus `tests/scim_v2_patch_fixtures.rs` | Covered | Keep. |
| `jumpcloud_create_user.json`, `jumpcloud_put_user_full.json`, `jumpcloud_put_user_minimal.json` | `fixtures/vendors/` plus `tests/vendor_fixtures.rs` | Covered | Keep. |
| `entra_user_creation_test.json` | `fixtures/vendors/` plus Microsoft Entra compatibility tests | Covered differently | Keep, but compatibility normalization remains explicit. |
| `src/schemas/*.json` | Native registry and RFC metadata fixtures | Rejected - not worth copying | Copying them would duplicate implementation data and obscure the registry as source of truth. |
| `docs/rfcs/*.txt` | Existing RFC-derived fixtures and standards traceability docs | Rejected - not worth copying | Full RFC text is not a focused fixture. |

No new fixture was copied in this audit.

## Stricter scim-rs Behavior

| Behavior | Classification | Notes |
|---|---|---|
| Schema-aware validation | Stricter in scim-rs | Rejects wrong attribute types, non-canonical values, invalid binary values, duplicate schema URNs, unknown strict attributes, and unregistered or missing extension objects. |
| Write-only and returned metadata | Stricter in scim-rs | Passwords are omitted from serialized User responses; projection and operation-aware validation enforce `returned` and mutability metadata. |
| Heterogeneous dispatch | Stricter in scim-rs | Ambiguous User/Group schema sets and extension-only User classification are rejected instead of guessed. |
| Filter handling | Stricter in scim-rs | Parser limits are configurable, invalid filter details are mapped to SCIM error types, and schema-aware evaluation rejects unknown paths and type-incompatible operators. |
| PATCH application | Stricter in scim-rs | Schema-aware appliers reject read-only and immutable paths, normalize primary flags, and roll back failed multi-operation updates. |
| Error responses | Stricter in scim-rs | SCIM error status and `scimType` values are typed and validated. |

## Intentionally Not Copied

| Delta | Classification | Reason |
|---|---|---|
| `scim_v2` as a dependency | Intentionally out of scope | This crate keeps a native implementation and avoids coupling public behavior to another crate. |
| Generated LALRPOP parser and `lalrpop-util` / `fluent-uri` dependencies | Rejected - not worth copying | `scim-rs` already has a native parser/evaluator/compiler and should not add parser dependencies for parity alone. |
| Generic resource ID type parameters | Rejected - not worth copying | `scim-rs` intentionally uses SCIM wire-shaped newtypes and explicit boundary conversion. |
| Exact `serialize` / `deserialize` method names | Covered differently | `scim-rs` uses explicit `from_json_*` and `to_json_*` helper names. |
| Exact default `get_resource_types` behavior | Covered differently | `scim-rs` keeps EnterpriseUser optional by default and exposes a separate required-extension helper. |
| Server, route, storage, tenancy, auth, JWT, queue, database, and async runtime behavior | Intentionally out of scope | These are adapter/server responsibilities, not protocol-engine responsibilities. |

## Gaps Worth Implementing

Gap - plan needed: none identified for `scim_v2` 0.4.0 during this audit.

If future docs claim exact API parity rather than scoped reference coverage,
that claim should get a separate plan because exact parity would require public
API changes rather than documentation.

## Documented Rejections

| Rejection | Classification | Documentation result |
|---|---|---|
| Copying `src/schemas/*.json` into `fixtures/reference/scim_v2/` | Rejected - not worth copying | Native registry tests are the coverage source; wholesale JSON copies would add churn without improving behavior coverage. |
| Copying `docs/rfcs/*.txt` | Rejected - not worth copying | Existing RFC fixtures and standards traceability docs are more focused. |
| Adding `scim_v2`, LALRPOP, or parser dependencies | Rejected - not worth copying | No uncovered useful delta requires them. |
| Mirroring lenient `Role.primary` serde globally | Rejected - not worth copying | Compatibility coercion stays vendor-scoped through Microsoft Entra normalization. |
| Mirroring generic ID parameters | Rejected - not worth copying | Typed SCIM identifiers are the documented `scim-rs` API direction. |
