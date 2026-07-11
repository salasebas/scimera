# Patch

## Scope

The patch domain represents SCIM PATCH requests, parses SCIM patch paths, and
applies operations to JSON, User, and Group values. The exact surface is in
[public-api/patch.md](public-api/patch.md); this document describes the
protocol workflow.

```rust
use scim_rs::v2::{PatchRequest, ScimLimits};

let request = PatchRequest::from_json_value(serde_json::json!({
    "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
    "Operations": [{"op": "replace", "path": "displayName", "value": "Admins"}]
}))?;
request.validate_with_limits(ScimLimits::default())?;
```

## Primary entry points

- `PatchRequest::from_json_*` parses a PATCH message and `validate` checks its
  message schema; limits-aware validation uses `validate_with_limits`.
- `PatchPath::parse` and `FromStr` validate SCIM patch path syntax.
- `PatchApplier::new` configures a schema-aware applier; `schema_free` is an
  explicit alternative for callers that intentionally do not have a registry.
- `apply_json`, `apply_to_user`, and `apply_to_group` apply requests. The
  `apply_validated_*` variants accept a request already validated by the caller.

## Validation and semantics

Use a `SchemaRegistry` on `PatchApplier` when mutability, schema paths,
extension applicability, and attribute metadata must be enforced. Validate a
request before calling an `apply_validated_*` method. The maximum operation
count is bounded by `ScimLimits::max_patch_operations`.

Patch application transforms a provided value; it does not create a storage
transaction, enforce authorization, or resolve references in a datastore.
Adapters should apply authorization before mutation and retain their own
transaction and concurrency controls around the resulting resource.

## Related docs

- [003 Resource models](003-resource-models.md)
- [004 Schema, validation, extensions, and service provider config](004-schema-validation-extensions-and-service-provider-config.md)
- [Patch semantics](../patch-semantics.md)
