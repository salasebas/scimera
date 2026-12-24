# Patch

> **Purpose and ownership:** the crate validates and atomically applies PATCH operations to supplied resources; adapters own authorization, transactions, and persistence.

## Scope

The patch domain represents SCIM PATCH requests, parses SCIM patch paths, and
applies operations to JSON, User, and Group values. Exact APIs are documented
in rustdoc on [docs.rs](https://docs.rs/scimera); this document describes the
protocol workflow.

```rust
use scimera::v2::{PatchRequest, ScimLimits};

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
- `apply_json`, `apply_to_user`, and `apply_to_group` apply requests that the
  caller already validated when its boundary requires strict PatchOp
  validation. The `apply_validated_*` variants validate and apply in one call.

## Validation and semantics

Use a `SchemaRegistry` on `PatchApplier` when mutability, schema paths,
extension applicability, and attribute metadata must be enforced. The
`apply_validated_*` methods validate before applying; direct `apply_*` methods
are for boundaries that already performed strict validation or deliberately
accept the documented tolerant behavior. The maximum operation count is
bounded by `ScimLimits::max_patch_operations`.

`PatchPath` permits a top-level attribute or one sub-attribute. A filtered
multi-valued path may have one suffix sub-attribute, and its quote-aware bracket
parser uses the restricted `valFilter` grammar: relative comparisons,
presence, boolean operators, `not (...)`, and parentheses. Nested value paths
and schema-qualified paths inside the brackets are rejected.

Validated entry points require exactly the PatchOp schema, a non-empty
`Operations` array, required values, required remove paths, and configured
operation limits. Direct applier methods intentionally tolerate an omitted
`schemas` member for vendor payloads. `PatchApplier::new` uses the standard
registry. Its final check runs in Lax mode, so removing a required attribute
succeeds ([#100](https://github.com/salasebas/scimera/issues/100)); `schema_free` is an explicit
alternative for callers that enforce equivalent controls elsewhere.

In schema-aware mode, registered resource schemas and paths are required.
Filtered paths are checked against multi-valued complex metadata, extension
paths and pathless extension objects may add the registered extension URN, and
pathless writes update registered extension attributes without replacing the
whole container. Attempts to mutate read-only protocol attributes such as
`id`, `meta`, `schemas`, or `groups` are rejected, including pathless object
merges and schema-qualified core paths.

Adding a value to an absent multi-valued attribute wraps it in an array;
pathless adds append to existing multi-valued values. When an incoming complex
value sets `primary: true`, schema-aware mode clears the other primary flags.
Repeating an add appends a duplicate ([#101](https://github.com/salasebas/scimera/issues/101)). Replacing a complex value
removes the members you omit, although the RFC keeps them ([#99](https://github.com/salasebas/scimera/issues/99)).

Application is atomic. If any operation, schema check, or final validation
fails, the original JSON remains unchanged. Typed User and Group application
also assigns the typed value only after JSON application and typed
deserialization both succeed, preserving the same rollback guarantee.

Error classifications remain safe and specific: absent targets use
`noTarget`, malformed or unknown paths use `invalidPath`, immutable writes use
`mutability`, and invalid filter content uses `invalidFilter`. An unknown schema on
the stored resource is a server fault: HTTP 500 without a `scimType`. A remove
without `path` returns `invalidPath` from the validated entry points and
`invalidValue` from the direct applier methods. The RFC requires `noTarget` ([#100](https://github.com/salasebas/scimera/issues/100)). Public details do not expose rejected values.

Patch application transforms a provided value; it does not create a storage
transaction, enforce authorization, or resolve references in a datastore.
Adapters should apply authorization before mutation and retain their own
transaction and concurrency controls around the resulting resource.

## Related docs

- [003 Resource models](../guides/resources.md)
- [004 Schema, validation, extensions, and service provider config](../guides/schema-validation-and-extensions.md)

## Runnable quickstart

See [`examples/apply_patch.rs`](../../examples/apply_patch.rs):

```bash
cargo run --example apply_patch
```

## Main types

| Type | Role | Main construction or parsing entry point |
|---|---|---|
| `PatchRequest` | PatchOp message | `PatchRequest::from_json_*` |
| `PatchPath` | Structured PATCH path | `PatchPath::parse` |
| `PatchApplier` | Schema-aware atomic application | `PatchApplier::new`, `apply_validated_*` |
| `PatchOperation` | Add/remove/replace operation | parsed inside `PatchRequest` |

## Workflow

1. Parse through `PatchRequest::from_json_*`.
2. Configure limits and the applicable schema registry.
3. Authorize the requested resource and attribute changes.
4. Call an `apply_validated_*` method to validate and apply atomically.
5. Persist the resulting resource inside the adapter's transaction boundary.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Missing target | `noTarget` |
| Malformed/unknown path or filter | `invalidPath` / `invalidFilter` |
| `readOnly` or otherwise immutable write | `mutability` |
| Too many operations | Bounded `tooMany` error |
| Any operation/final validation failure | Original value remains unchanged; public detail omits rejected values |

## Ownership boundary

| Crate-owned | Adapter-owned |
|---|---|
| PatchOp/path parsing and validation | Resource and attribute authorization |
| Schema-aware, atomic in-memory application | Storage transaction, concurrency, and persistence |
| Primary normalization with a registry, and safe error classification | Reference resolution and audit policy |

## Related reference

- [PATCH API](../reference/public-api/patch.md)
- [Error model](../architecture/error-model.md)
- [PATCH reference fixtures](../../fixtures/reference/scim_v2/patch_operations/README.md)
