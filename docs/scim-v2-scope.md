# SCIM v2 Scope

Implemented scope includes SCIM User, Group, EnterpriseUser, Schema,
ResourceType, ServiceProviderConfig, SearchRequest, ListResponse, ErrorResponse,
PatchRequest, BulkRequest, and BulkResponse shapes. Discovery resource kinds
cover `/ServiceProviderConfig`, `/ResourceTypes`, and `/Schemas`, and
`SchemaRegistry::scim_v2()` registers the corresponding discovery schemas.
`SchemaRegistry::schemas_list_response()` and
`ResourceType::standard_list_response()` build framework-neutral discovery
payloads for `/Schemas` and `/ResourceTypes`. `Schema`, `ResourceType`, and
`ServiceProviderConfig` preserve optional `meta` objects, including caller-owned
`location` and `version` values, so discovery resources can round-trip the RFC
7643 metadata shape.
`AnyResource` provides framework-neutral heterogeneous resource dispatch for
`ListResponse<AnyResource>` and similar protocol payloads. It selects built-in
resources from recognized top-level schema URNs, rejects ambiguous User/Group
schema sets, and only uses structural fallbacks for discovery resources that
commonly omit `schemas`.

For the public support boundary across standards, optional features, adapters,
and vendor validation, see [Support Matrix](support-matrix.md) and
[Standards Traceability](standards-traceability.md).

Protocol helpers include filter parsing/evaluation/query compilation, tolerant
invalid-filter request ingestion, mapped single-field filter pushdown,
registry-aware sorting, PATCH application, projection, ETags, extension
registration, optional HTTP conditional ETag checks, optional RFC 9967 async
HTTP metadata helpers, and compatibility profile plumbing.

`SchemaRegistry` also stores ResourceType metadata for strict validation. A
registered ResourceType lists the extensions allowed for that resource and can
mark those extensions as required. Strict resource validation rejects extension
URNs in `schemas` when the extension is not listed by the matched ResourceType
or when the corresponding extension object is absent. The default User
ResourceType keeps EnterpriseUser optional;
`ResourceType::user_with_required_enterprise_extension()` exposes the standard
required-extension shape for services that need it.

`ServiceProviderConfig` includes neutral builders for capability flags, Bulk
limits, filter limits, RFC 9865 pagination advertisement, RFC 9967 security
events advertisement, metadata, documentation URI, and authentication schemes.
The RFC 9967 surface also includes decoded event claim and payload DTOs for
`sub_id`, feed events, provisioning events, and asynchronous response events.
When the `http` feature is enabled, it includes helpers for parsing
`Prefer: respond-async`, building 202 Accepted response metadata with
`Set-Txn`, `Preference-Applied`, and `Location`, and deriving async Bulk
operation transaction suffixes. Adapters still own Security Event Token
generation, JWT signing and verification, stream registration, async job
execution, polling endpoints, storage, routing, authentication, and
authorization.

## 0.2 API Migration Note

The 0.2 public API keeps SCIM identifiers as string-shaped wire values but
promotes them to SCIM newtypes instead of generic model parameters. `User`,
`Group`, and relationship members use `ScimId` for resource IDs and
`ExternalId` for `externalId`; builders continue to accept string inputs and
the JSON wire shape remains unchanged. Generic caller-owned ID parameters are
not part of this pass.

EnterpriseUser remains serialized as the standard extension object
`urn:ietf:params:scim:schemas:extension:enterprise:2.0:User`, but the User
model exposes a canonical typed EnterpriseUser surface for callers. Dynamic
custom extensions stay available for non-standard schemas, and the standard
EnterpriseUser extension should not be represented twice in serialized JSON.

Model JSON helpers use explicit names: `from_json_str`, `from_json_slice`,
`from_json_value`, `to_json_string`, and `to_json_value`. These helpers only
parse or serialize. Registry validation remains an explicit operation through
`SchemaRegistry` or boundary-specific validation helpers.

Compatibility aliases are intentionally limited to builder input ergonomics
where they preserve wire compatibility without hiding the new typed fields.
Callers should migrate direct field access to the newtypes and use
`as_str()`/`to_string()` at adapter boundaries.

Reference coverage is tracked in `docs/scim-v2-parity.md`. It includes all ten
copied `scim_v2` 0.4.0 PATCH operation fixtures against JSON resources and
typed `User`/`Group` application, RFC7643/RFC7644 resource and message fixtures,
selected JumpCloud and Microsoft Entra payloads, and semantic coverage of the
standard `scim_v2` schema attribute sets, including specialized value types and
reference metadata such as photo URLs, X.509 certificate values, and User group
references. X.509 certificate values are treated as case-exact base64/base64url
binary values during schema validation. It also covers the reusable part of
`scim_v2` heterogeneous resource dispatch while keeping non-conformant
extension-only User classification out of the default path. Non-strict
compatibility normalization is explicit and documented in
`docs/compatibility-semantics.md`.

The remaining `scim_v2` 0.4.0 model surface has been audited against the
reference source in `docs/scim-v2-parity.md`. `scim-rs` intentionally keeps its
own native schema registry rather than copying `scim_v2` schema JSON wholesale;
registry tests compare the relevant attribute names, canonical values, reference
types, mutability, returned, and binary metadata. Public serde tests cover SCIM
field casing and `$ref` fields on `User.groups`, `Group.members`, and Enterprise
User manager references.
