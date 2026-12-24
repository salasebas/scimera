# Projection

> **Purpose and ownership:** the crate parses and applies SCIM projection policy to supplied values; adapters own authorization and backend field selection.

## Scope

Projection models the SCIM `attributes` and `excludedAttributes` query
parameters, validates their attribute paths, and applies the result to JSON,
User, or Group values. Exact APIs are documented in rustdoc on
[docs.rs](https://docs.rs/scimera).

```rust
use scimera::v2::{Projection, ScimLimits};

let projection = Projection::from_query_strict_with_limits(
    Some("userName,displayName"),
    None,
    ScimLimits::default(),
)?;
let projected = projection.apply_json(&serde_json::json!({
    "userName": "ada@example.com",
    "displayName": "Ada",
    "password": "not for a response",
}))?;
```

## Primary entry points

- `Projection::from_query` and `from_query_with_limits` provide the compatible
  query boundary.
- `from_query_strict` and `from_query_strict_with_limits` reject conflicting
  `attributes` and `excludedAttributes` input.
- `attributes` and `excluded_attributes` expose parsed paths.
- `apply_json`, `apply_to_user`, and `apply_to_group` apply the projection;
  registry variants use schema metadata.

## Boundary and limits

Projection parsing bounds comma-separated paths with
`ScimLimits::max_projection_paths`. A projection controls fields selected from
the supplied value; it does not authorize a response. Before sending a SCIM
response, adapters should apply operation-aware validation so writeOnly and
`returned: never` attributes do not escape through an otherwise valid
projection.

Structural `schemas` and `id` are retained when available and cannot be
removed through exclusions. Projection removes `password` in any letter case. The compatible
`from_query` constructor applies requested attributes first and exclusions
second when both are supplied; strict constructors and request validation reject
that conflict with `invalidValue`.

Projection preserves multi-valued complex shape. Selecting
`emails.value,emails.type` returns an array of objects, and excluding
`emails.value` removes that field from each item without collapsing the array.

Registry-aware projection requires a `schemas` array containing registered
URNs and rejects unknown requested or excluded paths with `invalidValue`. Typed
User and Group helpers use the built-in registry; custom extensions require the
corresponding `*_with_registry` helper.

The `returned` characteristic is applied recursively:

- `always` values present in the source are restored despite narrowing or
  exclusion, including sub-attributes inside multi-valued extension values.
- `never` values are removed even when explicitly requested.
- `writeOnly` values are removed for every `returned` value, including `always`.
- `request` values appear only for that exact requested path or a descendant;
  requesting a parent complex value does not leak request-only children.

Removal of `never` and `writeOnly` values ignores letter case in attribute names.
Registry-aware projection applies it to every schema that the registry resolves.
`apply_json` has no schema metadata, so it removes `password` only.

If a containing complex attribute is excluded or is itself `returned:
request`, it may remain only as the structural wrapper needed for present
`always` descendants.

## Related docs

- [004 Schema, validation, extensions, and service provider config](../guides/schema-validation-and-extensions.md)
- [008 Search, list, pagination, and sorting](search-pagination-and-sorting.md)

## Runnable quickstart

See [`examples/project_resource.rs`](../../examples/project_resource.rs):

```bash
cargo run --example project_resource
```

## Main types

| Type | Role | Main construction or parsing entry point |
|---|---|---|
| `Projection` | Requested/excluded attribute selection | `Projection::from_query*` |
| `ProjectionSelector` | Identifies request control in errors | enum variant |
| `SchemaRegistry` | `returned` and `mutability` metadata | `SchemaRegistry::scim_v2` |

## Workflow

1. Parse attributes and excluded attributes with limits.
2. Use the strict constructor when both controls must be rejected together.
3. Authorize the full resource before projection.
4. Apply with registry metadata to JSON or a typed resource.
5. Check the exact response that you will send.
6. Serialize only the checked response.

Strict validation rejects a legal partial response, because required
attributes are absent ([#97](https://github.com/salasebas/scimera/issues/97)). Until that changes, run Strict
validation before you apply a client selector. This does not replace step 5.
Check the final output yourself: confirm that it holds only attributes that the
caller may read. Follow the
[adapter contract](adapter-and-deployment-contract.md).

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Malformed or over-limit selector | Structured projection/path error |
| Both controls at strict boundary | Rejected as ambiguous |
| `returned = never` output | Projection filters it by registry metadata. Check the final output |
| `writeOnly` output | Projection filters it by registry metadata, and response validation rejects it. Check the final output |
| Unauthorized field | Adapter must remove/deny before serialization |

## Ownership boundary

| Crate-owned | Adapter-owned |
|---|---|
| Projection parsing, limits, and application | Resource and attribute authorization |
| Registry-aware `returned` and `writeOnly` behavior | Backend column selection and data fetching |
| Safe output transformation | Tenant policy and response transport |

## Related reference

- [Projection API](../reference/public-api/projection.md)
- [Error model](../architecture/error-model.md)
- [Support matrix](../support-matrix.md)
