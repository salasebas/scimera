# Schema, Validation, Extensions, and Service Provider Config

> **Purpose and ownership:** the crate owns schema metadata and protocol validation; adapters decide deployed capabilities and service policy.

## Scope

This domain models SCIM schema metadata, validates resources and operation
boundaries, registers extensions, and describes server capabilities through
`ServiceProviderConfig`. Exact symbols and fields are documented in rustdoc on
[docs.rs](https://docs.rs/scimera).

```rust
use scimera::v2::{SchemaRegistry, User};

let user = User::builder().user_name("ada@example.com").build();
let registry = SchemaRegistry::scim_v2();
registry.validate_user(&user)?;
```

## Primary entry points

- `SchemaRegistry::scim_v2()` creates the standard SCIM registry.
- `SchemaRegistry::validator()` creates an operation-aware validator.
- `validate_user`, `validate_group`, and `validate_resource` provide focused
  validation entry points.
- `register_extension_for_resource(core_schema, schema, required)` records an
  extension's applicable resource and whether it is required in strict mode.
- `ExtensionRegistry` delegates extension registration while exposing the
  underlying schema registry.
- `Schema::builder`, `SchemaAttribute::builder`, `ResourceType`, and
  `ServiceProviderConfig::builder` construct discovery metadata.

## Validation boundary

Strict validation checks registered schemas, unique and known URNs, top-level
resource schema selection, extension applicability, required attributes, and
schema metadata such as mutability, returned, and writeOnly behavior. The
`ResourceOperation` passed to validation distinguishes create, replace, patch
result, and response boundaries.

Operation-aware create and replace validation rejects supplied `readOnly`
attributes such as `id`, `meta`, and `groups`. The RFC says to ignore them
([#98](https://github.com/salasebas/scimera/issues/98)). Until that changes, remove them before validation. Response and PATCH-result
validation rejects `writeOnly` or `returned: never` attributes such as
`password` before output, in any letter case. Every `*_for_operation` method also
requires a registered top-level resource schema in `schemas`, in both modes. An
empty or extension-only `schemas` array is rejected. Structural validation also parses top-level
`meta.version` as a SCIM ETag when present.

`writeOnly` is an output-disclosure rule, not a ban on authorized SCIM input.
An adapter may accept `User.password` in an authorized create, replace, or
PATCH operation, subject to its policy and the operation-aware validator.
Passwords and other writeOnly values must never be logged, echoed, serialized
into responses, or placed in unsafe diagnostics. `Debug` output redacts
`User::password`, `PatchOperation::value`, `BulkOperation::data`,
`BulkOperationResponse::response`, and the raw JSON values in `User`, `Group`,
`DynamicExtension`, and the security event types. Keys, URNs, and typed fields
stay visible. Caller authentication
credentials and bearer/transport tokens are a separate boundary and must not
be represented as SCIM resource attributes.

Registry validation checks primitive types, complex sub-attributes,
multi-valued arrays, canonical values, RFC 3339 date-times, base64 or base64url
binary values, reference values, and uniqueness of `primary: true` within a
multi-valued complex attribute. In strict mode it rejects unknown attributes.
High-signal standard metadata, including `caseExact`, `mutability`,
`returned`, `uniqueness`, canonical values, and reference types, is covered by
RFC fixture and registry tests.

The standard registry contains the User, Group, EnterpriseUser, Schema,
ResourceType, and ServiceProviderConfig schemas. User, Group, and the discovery
schemas are top-level resources; EnterpriseUser and custom extension schemas
are extension containers. A strict `schemas` array must contain unique known
URNs, exactly one top-level resource schema, and only extensions allowed by the
matched `ResourceType.schemaExtensions`. A declared extension requires its
matching top-level object, and extensions marked required must be present.
Registering schema metadata alone does not allow that extension for every
resource type.

`ValidationMode::Lax` permits common partial payloads while retaining
structural and response-protection safeguards. It is the default. Select `ValidationMode::Strict` for
protocol enforcement. Registry validation is not authorization, global
uniqueness, tenancy isolation, persistence, or provider-specific policy.
Uniqueness metadata is represented, but global uniqueness requires
caller-provided storage policy.

Email identity validation is deliberately opt-in.
`canonical_email_identity` and `validate_email_identity` select the primary
email, then the first email, then `userName`, lowercase the result, and require
a usable email-shaped identity. Core SCIM validation does not require
`userName` to be an email address.

## Service provider capabilities

`ServiceProviderConfig` reports capabilities; it does not enable them in an
adapter. Use named constructors such as `Supported::enabled`,
`BulkConfig::enabled`, `FilterConfig::enabled`, and
`PaginationConfig::cursor_and_index`, plus matching builder methods, so
advertised support remains clear at call sites.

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
| `SchemaRegistry` | Standard/custom schema registry | `SchemaRegistry::scim_v2`, registration methods |
| `Schema`, `SchemaAttribute` | Discovery metadata | constructors and JSON helpers |
| `ResourceType` | Resource/extension applicability | constructors and registry lookup |
| `ServiceProviderConfig` | Advertised protocol capabilities | builder |
| `ResourceOperation` | Operation-aware validation context | enum variant |

## Workflow

1. Start with the standard registry.
2. Register custom schemas and applicable resource types explicitly.
3. Parse a resource or protocol message.
4. Validate against the registry and intended operation.
5. Advertise only capabilities the adapter actually implements.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Unknown or inapplicable extension URN | Fails closed |
| Required/canonical/type/primary rule violation | Structured schema error |
| `*_for_operation` without a top-level schema | Fails closed in both modes |
| `writeOnly` response or forbidden `readOnly` request value | Operation-aware rejection |
| Backend uniqueness or reference integrity | Adapter-owned |

## Ownership boundary

| Crate-owned | Adapter-owned |
|---|---|
| Standard metadata and registry validation | Deployed endpoint/resource catalog |
| Extension applicability and attribute rules | Storage-backed uniqueness and references |
| Capability DTO validation | Truthful runtime capability selection |

## Related reference

- [Schema API](../reference/public-api/schema.md) and [Extension API](../reference/public-api/extension.md)
- [Public API boundaries](../architecture/public-api-boundaries.md)
- [Standards traceability](../standards-traceability.md)
