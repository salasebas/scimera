# Validation Semantics

Validation is registry-driven. `ValidationMode::Strict` enforces required core
attributes currently modeled by the registry. Lax mode accepts common partial
payloads while still rejecting structurally unsafe data, such as unknown
registered extension URNs during resource validation.

For the public support boundary and adapter-owned security behavior, see
[Support Matrix](support-matrix.md).

Structural validation answers whether a resource matches registered SCIM schema
metadata. Operation-aware validation answers whether a payload is appropriate at
a specific request or response boundary. `ResourceOperation::CreateRequest` and
`ResourceOperation::ReplaceRequest` reject supplied `readOnly` attributes such
as `id`, `meta`, and `groups`. `ResourceOperation::Response` and
`ResourceOperation::PatchResult` reject `writeOnly` or `returned: never`
attributes such as `password` before a resource is sent to a client.
Structural resource validation also checks top-level `meta.version` values as
SCIM ETags when present.

Adapters should use operation-aware response validation before returning
resources assembled from storage, especially when custom extensions may include
passwords, tokens, secrets, or other sensitive attributes. Auth, authorization,
tenant isolation, and storage-backed uniqueness remain adapter responsibilities.

The registry validates provided JSON attributes against schema metadata:
primitive type, complex sub-attributes, multi-valued arrays, canonical values,
base64-encoded binary values, RFC3339 date-time fields, primary uniqueness in
multi-valued complex attributes, custom extension schemas, and unknown
attributes in strict mode.
Standard canonical checks include common typed values such as `emails[].type`,
`Group.members[].type`, and `User.groups[].type` values of `direct` or
`indirect`.

`SchemaRegistry::scim_v2()` registers the standard User, Group, EnterpriseUser,
Schema, ResourceType, and ServiceProviderConfig schemas. Strict generic
validation treats User, Group, Schema, ResourceType, and ServiceProviderConfig
as top-level resource schemas; EnterpriseUser and custom extension schemas are
validated as extension containers. Discovery resources accept the common
`id`, `externalId`, `schemas`, and `meta` attributes while continuing to reject
arbitrary unknown attributes. Their `meta` sub-attributes are registered as
read-only, with `meta.resourceType` and `meta.version` marked case-exact.

The standard registry metadata is parity-tested against RFC7643 fixture records
for high-signal attributes across all six standard schemas, with dedicated
coverage for discovery `meta` metadata. Those tests check metadata that affects
validation, projection, sorting, filtering, and PATCH behavior, including
`caseExact`, `mutability`, `returned`, `uniqueness`, `canonicalValues`, and
`referenceTypes`. Resource identifier values such as `User.groups[].value` and
`Group.members[].value` are intentionally case-insensitive (`caseExact: false`),
while their `$ref` sub-attributes retain the standard `User` and `Group`
reference types.

In strict mode, the `schemas` array must contain known unique URNs, exactly one
top-level resource schema, and any extension schema must be paired with the
appropriate top-level resource schema. Every extension URN must also be listed
by the matched `ResourceType.schemaExtensions`; `register_extension` registers
schema metadata but does not automatically allow that extension for every
resource type. If `schemas` declares an extension URN, the resource must also
include the matching top-level extension object.

The registry also stores framework-neutral `ResourceType` metadata. Strict
generic validation treats registered ResourceType core schemas as top-level
resource schemas, rejects extension URNs absent from the matched ResourceType
allow-list, and enforces any `schemaExtensions` marked `required`. Callers that
add custom extensions should register or replace the relevant ResourceType
metadata to list each allowed extension.

Uniqueness metadata is represented, but global uniqueness is not enforced
without caller-provided storage policy.

Email identity validation is opt-in. `canonical_email_identity` and
`validate_email_identity` implement a common provisioning policy that selects
primary email, then first email, then `userName`, lowercases the selected value,
and requires a usable email-shaped identity. The core SCIM validator does not
require `userName` to be an email address.
