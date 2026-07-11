# Schema, Validation, Extensions, and Service Provider Config

## Scope

This domain models SCIM schema metadata, validates resources and operation
boundaries, registers extensions, and describes server capabilities through
`ServiceProviderConfig`. Its exact symbols are in
[public-api/schema.md](public-api/schema.md) and
[public-api/extension.md](public-api/extension.md).

```rust
use scim_rs::v2::{SchemaRegistry, User};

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

`ValidationMode::Lax` permits common partial payloads while retaining
structural safeguards. `ValidationMode::Strict` is the appropriate default for
protocol enforcement. Registry validation is not authorization, global
uniqueness, tenancy isolation, persistence, or provider-specific policy.

## Service provider capabilities

`ServiceProviderConfig` reports capabilities; it does not enable them in an
adapter. Use named constructors such as `Supported::enabled`,
`BulkConfig::enabled`, `FilterConfig::enabled`, and
`PaginationConfig::cursor_and_index`, plus matching builder methods, so
advertised support remains clear at call sites.

## Related docs

- [003 Resource models](003-resource-models.md)
- [009 Bulk](009-bulk.md)
- [012 Security events](012-security-events.md)
- [Validation semantics](../validation-semantics.md)
