# Schema, Validation, Extensions, and Service Provider Config

> **Purpose and ownership:** the crate owns schema metadata and protocol validation; adapters decide deployed capabilities and service policy.

## Scope

This domain models SCIM schema metadata, validates resources and operation
boundaries, registers extensions, and describes server capabilities through
`ServiceProviderConfig`. Exact symbols and fields are documented in rustdoc on
[docs.rs](https://docs.rs/scimera).

```rust
use scimera::v2::{AttributeType, Schema, SchemaRegistry, Scim, CORE_USER_SCHEMA};

let mut schemas = SchemaRegistry::scim_v2();
schemas.register_optional_extension(
    CORE_USER_SCHEMA,
    Schema::builder("urn:example:params:scim:schemas:extension:billing:2.0:User")
        .attribute("plan", AttributeType::String)
        .build()?,
)?;
let scim = Scim::new(schemas);
```

Every method of `scim` now accepts the extension: `create`, `patch`, `filter`,
`query`, `project`, and `bulk`.

## Primary entry points

- `SchemaRegistry::scim_v2` holds the standard schemas.
  `SchemaRegistry::empty` holds none.
- `register_optional_extension` and `register_required_extension` add an
  extension to one resource type.
- `register_schema` and `register_resource_type` add a custom resource type.
- `Scim::create` and `Scim::replace` read and validate a request body.
- `Scim::validate` checks a value for one `ResourceOperation`.
  `Scim::validate_tolerant` accepts common deviations in vendor payloads.
- `Scim::schemas_response`, `resource_types_response`, and
  `service_provider_config` build the discovery responses from the registry and
  the limits that you enforce.

## Validation boundary

`Scim::validate`, `create`, and `replace` check registered schemas, unique and known URNs, top-level
resource schema selection, extension applicability, required attributes, and
schema metadata such as mutability, returned, and writeOnly behavior. The
`ResourceOperation` distinguishes create, replace, patch
result, and response boundaries.

Operation-aware create and replace validation rejects supplied `readOnly`
attributes such as `id`, `meta`, and `groups`. The RFC says to ignore them. Remove them before validation. Response
validation rejects `writeOnly` or `returned: never` attributes such as
`password` before output, in any letter case. PATCH-result validation accepts
them, because it checks the resource that you store.

Response validation accepts a missing required attribute if `writeOnly` or
`returned` can keep that attribute out of the response. It also accepts every
`returned: request` value, because it does not see the client's request. Check the
body that you send with [`Scim::validate_response`](projection.md#responses-to-writes).

`validate` and `validate_tolerant` both require a registered top-level resource
schema in `schemas`. An empty or extension-only `schemas` array is rejected. Structural validation also parses top-level
`meta.version` as a SCIM ETag when present.

`writeOnly` is an output-disclosure rule, not a ban on authorized SCIM input.
An adapter may accept `User.password` in an authorized create, replace, or
PATCH operation, subject to its policy and the operation-aware validator.
Passwords and other writeOnly values must never be logged, echoed, serialized
into responses, or placed in unsafe diagnostics. `Debug` output redacts
`User::password`, `PatchOperation::value`, `BulkOperation::data`,
`BulkOperationResponse::response`, and the raw JSON values in `User`, `Group`,
and the security event types. Keys, URNs, and typed fields
stay visible. Caller authentication
credentials and bearer/transport tokens are a separate boundary and must not
be represented as SCIM resource attributes.

Registry validation checks primitive types, complex sub-attributes,
multi-valued arrays, canonical values, RFC 3339 date-times, base64 or base64url
binary values, reference values, and uniqueness of `primary: true` within a
multi-valued complex attribute. `validate_tolerant` does not reject unknown attributes.
High-signal standard metadata, including `caseExact`, `mutability`,
`returned`, `uniqueness`, canonical values, and reference types, is covered by
RFC fixture and registry tests. The RFC contradicts itself in places. The
[metadata decision](../adr/rfc7643-metadata-profile.md) records how the standard
registry resolves it. To use different metadata, change a schema and register it
again with `register_schema`.

The standard registry contains the User, Group, EnterpriseUser, Schema,
ResourceType, and ServiceProviderConfig schemas. User, Group, and the discovery
schemas are top-level resources; EnterpriseUser and custom extension schemas
are extension containers. The `schemas` array must contain unique known
URNs, exactly one top-level resource schema, and only extensions allowed by the
matched `ResourceType.schemaExtensions`. A declared extension requires its
matching top-level object. A response may omit that object unless it has a
required attribute that projection must keep. The `schemas` array must list every
extension marked required.
Registering schema metadata alone does not allow that extension for every
resource type.

`Scim::validate_tolerant` accepts missing required attributes, unknown
attributes, and declared extensions without an object. It keeps data types,
canonical values, sub-attribute rules, and response protection, and it rejects
extension data that `schemas` does not declare. Validation is not authorization, global
uniqueness, tenancy isolation, persistence, or provider-specific policy.
Uniqueness metadata is represented, but global uniqueness requires
caller-provided storage policy.

Email identity validation is deliberately opt-in.
`canonical_email_identity` selects the primary email, then the first email, then
`userName`, lowercases the result, and requires a usable email-shaped identity. Core SCIM validation does not require
`userName` to be an email address.

## Service provider capabilities

`ServiceProviderConfig` reports capabilities; it does not enable them in an
adapter. `Scim::service_provider_config` starts with nothing advertised. Call
the `*_supported` method of each capability that the service implements, and add
every authentication scheme.

`bulk_supported` publishes the limits that the Bulk parser enforces.
`filter_supported` publishes `max_search_results`, which caps each page that
`Query` builds. `Query::index_response` still accepts a larger complete result
when the request has neither `startIndex` nor `count`. Return a page instead, so
the response stays within the published limit. To publish other limits, change
`ScimLimits`.

## Related docs

- [003 Resource models](../guides/resources.md)
- [009 Bulk](bulk.md)
- [012 Security events](security-events.md)

## Runnable quickstart

See [`examples/extension_registry.rs`](../../examples/extension_registry.rs):

```bash
cargo run --example extension_registry
```

## Main types

| Type | Role | Main construction or parsing entry point |
|---|---|---|
| `Scim` | Registry and limits for every operation | `Scim::default`, `Scim::new` |
| `SchemaRegistry` | Standard/custom schema registry | `SchemaRegistry::scim_v2`, registration methods |
| `Schema`, `SchemaAttribute` | Discovery metadata | `Schema::builder`, `SchemaAttribute::builder` |
| `ResourceType` | Resource/extension applicability | `ResourceType::user`, `group`, registry lookup |
| `ServiceProviderConfig` | Advertised protocol capabilities | `Scim::service_provider_config` |
| `ResourceOperation` | Operation-aware validation context | enum variant |

## Workflow

1. Start with the standard registry.
2. Register custom schemas and applicable resource types explicitly.
3. Build one `Scim` from it when the service starts.
4. Read requests with its methods, and validate responses with `Scim::validate`.
5. Advertise only capabilities the adapter actually implements.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Unknown or inapplicable extension URN | Fails closed |
| Required/canonical/type/primary rule violation | Structured schema error |
| No top-level resource schema | Fails closed, also in `validate_tolerant` |
| `writeOnly` response or forbidden `readOnly` request value | Operation-aware rejection |
| Backend uniqueness or reference integrity | Adapter-owned |

## Ownership boundary

| Crate-owned | Adapter-owned |
|---|---|
| Standard metadata and registry validation | Deployed endpoint/resource catalog |
| Extension applicability and attribute rules | Storage-backed uniqueness and references |
| Capability DTO validation | Truthful runtime capability selection |

## Related reference

- [Schema API](../reference/public-api/schema.md)
- [Public API boundaries](../architecture/public-api-boundaries.md)
- [RFC support](../support-matrix.md)
