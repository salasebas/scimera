# Resource Models

## Scope

The resource layer contains common primitives plus the standard `User`,
`Group`, and Enterprise User extension DTOs. It is designed for direct serde
interoperation while keeping protocol correctness in the schema validation
layer.

```rust
use scim_rs::v2::{EnterpriseUser, Group, SchemaRegistry, User};

let user = User::builder()
    .user_name("ada@example.com")
    .enterprise_user(EnterpriseUser::builder().department("Engineering").build())
    .build();

SchemaRegistry::scim_v2().validate_user(&user)?;
```

## Canonical imports

Use `AnyResource`, `ExternalId`, `Meta`, `ResourceKind`, `ResourceTypeName`,
`SchemaUrn`, `ScimDateTime`, and `ScimId` for common resource values. Use
`User`, `Group`, `EnterpriseUser`, and their builders for standard resources.
The generated references are [resource primitives](public-api/resource.md),
[user](public-api/user.md), [group](public-api/group.md), and
[enterprise user](public-api/enterprise-user.md).

## Resource workflow

1. Build a value or deserialize a JSON document with its `from_json_*` helper.
2. Use `try_extension` for an extension value that can fail during mutation.
3. Use `set_extension`, `extension`, and `remove_extension` when changing an
   existing User or Group extension container.
4. Validate through `SchemaRegistry` or an operation-aware `Validator` before
   a request crosses a protocol boundary or a response is emitted.

`UserBuilder::build` and `GroupBuilder::build` return the DTO directly; they
do not run registry validation. `schemas` and extension maps are public raw
DTO data. Extension identity and required-extension correctness are enforced
by schema validation, not by deserialization alone.

## Semantics and limits

Resource IDs, metadata, schema URNs, and extension maps are protocol-sensitive
values. A caller should not treat a successfully deserialized resource as
authorized, tenant-scoped, or storage-unique. `Meta` provides resource metadata
shape and ETag values remain adapter-supplied.

The Enterprise User value is an extension container. A User's Enterprise User
accessors are convenience helpers, but the standard extension URN must still
be accepted for the resource by the active schema registry.

## Related docs

- [004 Schema, validation, extensions, and service provider config](004-schema-validation-extensions-and-service-provider-config.md)
- [006 Patch](006-patch.md)
- [007 Projection](007-projection.md)
- [Resource semantics](../validation-semantics.md)
