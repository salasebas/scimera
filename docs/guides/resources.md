# Resource Models

> **Purpose and ownership:** the crate models and validates SCIM resources; adapters own persistence, authorization, tenancy, and public URLs.

## Scope

The resource layer contains common primitives plus the standard `User`,
`Group`, and Enterprise User extension DTOs. It is designed for direct serde
interoperation while keeping protocol correctness in the schema validation
layer.

```rust
use scimera::v2::{EnterpriseUser, Group, SchemaRegistry, User};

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
The crate facade is the preferred import surface; [docs.rs](https://docs.rs/scimera)
provides the exact rustdoc reference.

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
accessors expose singular typed storage for the standard extension. Dynamic
custom extensions remain available for non-standard schemas, but the standard
Enterprise User object must not be stored a second time in the dynamic
extension map. Its URN must still be accepted for the resource by the active
schema registry.

`ScimId` and `ExternalId` preserve the string-shaped wire representation while
making identifier roles explicit in Rust. Builders accept string inputs;
adapters use `as_str()` or `to_string()` at their own boundaries. JSON helper
names (`from_json_str`, `from_json_slice`, `from_json_value`,
`to_json_string`, and `to_json_value`) make serde boundaries explicit and do
not imply registry validation.

## Related docs

- [004 Schema, validation, extensions, and service provider config](../guides/schema-validation-and-extensions.md)
- [006 Patch](patch.md)
- [007 Projection](projection.md)

## Runnable quickstart

See [`examples/create_user.rs`](../../examples/create_user.rs):

```bash
cargo run --example create_user
```

## Main types

| Type | Role | Main construction or parsing entry point |
|---|---|---|
| `User`, `Group` | Standard resource DTOs | `User::builder`, `Group::builder`, `from_json_*` |
| `EnterpriseUser` | Standard typed extension | `EnterpriseUser::builder` |
| `AnyResource` | Heterogeneous built-in resource | `AnyResource::from_json_*` |
| `ScimId`, `ExternalId`, `Meta` | Typed resource primitives | builders and explicit constructors |

## Workflow

1. Construct or parse the typed resource.
2. Register any custom extension schemas.
3. Validate for the intended create, replace, patch-result, or response operation.
4. Apply authorization and persistence in the adapter.
5. Serialize only after response validation and projection.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Missing required core attribute | Structured schema/resource error in Strict mode |
| Standard Enterprise extension duplicated dynamically | Rejected to preserve singular typed storage |
| `readOnly` input on create/replace | Rejected by operation-aware validation. The RFC says to ignore it ([#98](https://github.com/salasebas/scimera/issues/98)) |
| Storage uniqueness or tenant conflict | Adapter-owned; not inferred by the DTO |

## Ownership boundary

| Crate-owned | Adapter-owned |
|---|---|
| Wire shapes, typed identifiers, JSON helpers | ID generation and global uniqueness |
| Registry-driven operation validation | Authentication, authorization, and tenancy |
| Built-in User, Group, and Enterprise extension behavior | Persistence, references, URLs, and ETags |

## Related reference

- [Resource API](../reference/public-api/resource.md), [User API](../reference/public-api/user.md), and [Group API](../reference/public-api/group.md)
- [Rustdoc](https://docs.rs/scimera)
- [Support matrix](../support-matrix.md)
