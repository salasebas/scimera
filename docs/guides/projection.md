# Projection

> **Purpose and ownership:** the crate parses and applies SCIM projection policy to supplied values; adapters own authorization and backend field selection.

## Scope

Projection models the SCIM `attributes` and `excludedAttributes` query
parameters, validates their attribute paths, and applies the result to JSON,
User, or Group values. Exact APIs are documented in rustdoc on
[docs.rs](https://docs.rs/scimera).

```rust
use scimera::v2::{Scim, User};

let scim = Scim::default();
let projection = scim.projection([("attributes", "userName,displayName")])?;
let user = User::builder().user_name("ada@example.com").build();
let body = scim.project(&user, &projection)?;
```

`Query::page` and `Query::cursor_page` project list responses for you.

## Primary entry points

- `Scim::projection` parses the `attributes` and `excludedAttributes` pairs of a
  request for one resource. It ignores other pairs.
- `Projection::deny_conflicting_selectors` rejects a request that uses both.
- `Projection::attributes` and `excluded_attributes` expose the parsed paths.
- `Scim::project` applies the projection to a `User`, a `Group`, or a JSON value
  with schema metadata and returns the response body.
- `schema_free::project` applies it to JSON without schema metadata.

## Boundary and limits

Projection parsing bounds comma-separated paths with
`ScimLimits::max_projection_paths`. A projection controls fields selected from
the supplied value; it does not authorize a response. Before sending a SCIM
response, adapters should apply operation-aware validation so writeOnly and
`returned: never` attributes do not escape through an otherwise valid
projection.

Structural `schemas` and `id` are retained when available and cannot be
removed through exclusions. Projection removes `password` in any letter case.
When a request has both selectors, `Scim::projection` applies the requested
attributes first and the exclusions second. `deny_conflicting_selectors` and
`Scim::search` reject that conflict with `invalidValue`.

Projection preserves multi-valued complex shape. Selecting
`emails.value,emails.type` returns an array of objects, and excluding
`emails.value` removes that field from each item without collapsing the array.

`Scim::project` requires a `schemas` array containing registered URNs and
rejects unknown requested or excluded paths with `invalidValue`. Register custom
extensions in the `SchemaRegistry` of your `Scim`.

The `returned` characteristic is applied recursively:

- `always` values present in the source are restored despite narrowing or
  exclusion, including sub-attributes inside multi-valued extension values.
- `never` values are removed even when explicitly requested.
- `writeOnly` values are removed for every `returned` value, including `always`.
- `request` values appear only for that exact requested path or a descendant;
  requesting a parent complex value does not leak request-only children.

Removal of `never` and `writeOnly` values ignores letter case in attribute names.
`Scim::project` applies it to every schema that the registry resolves.
`schema_free::project` has no schema metadata, so it removes `password` only.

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
| `Projection` | Requested/excluded attribute selection | `Scim::projection` |
| `ProjectionSelector` | Identifies request control in errors | enum variant |
| `SchemaRegistry` | `returned` and `mutability` metadata | `SchemaRegistry::scim_v2` |

## Workflow

1. Parse the selectors with `Scim::projection`.
2. Call `deny_conflicting_selectors` when both controls must be rejected together.
3. Authorize the full resource before projection.
4. Apply with `Scim::project`.
5. Check the exact response that you will send.
6. Serialize only the checked response.

Strict validation rejects a legal partial response, because required
attributes are absent ([#97](https://github.com/salasebas/scimera/issues/97)). Until that changes, run Strict
validation before you apply a client selector. This does not replace step 4.
Check the final output yourself: confirm that it holds only attributes that the
caller may read. Follow the
[adapter contract](adapter-and-deployment-contract.md).

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Malformed or over-limit selector | Structured projection/path error |
| Both controls with `deny_conflicting_selectors` | Rejected as ambiguous |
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
