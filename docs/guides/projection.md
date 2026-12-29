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

`Query::index_response` and `Query::cursor_response` project list responses for you.

## Primary entry points

- `Scim::projection` parses the `attributes` and `excludedAttributes` pairs of a
  request for one resource and rejects a request that uses both. It ignores
  other pairs.
- `Projection::attributes` and `excluded_attributes` expose the parsed paths.
- `Scim::project` applies the projection to a `User`, a `Group`, or a JSON value
  with schema metadata and returns the response body.
- `schema_free::project` applies it to JSON without schema metadata.
- `Projection::for_write` and `Projection::for_patch` record what the client wrote,
  so the response can include `returned: request` attributes.
- `Scim::validate_response` checks a projected body against its projection.

## Responses to writes

POST, PUT, and PATCH accept the same selectors as GET. Build the response from
the stored resource, and pass the parsed request to the projection:

```rust
let request: User = scim.create(body)?;
let stored = store(&request)?;
let projection = scim.projection(query)?.for_write(&request)?;
let response = scim.project(&stored, &projection)?;
scim.validate_response(&response, &projection)?;
```

Here, `store` is your database write. After a PATCH, call `for_patch(&patch)`
instead of `for_write(&request)`.

Never pass the stored or patched resource to `for_write`, because the response
would then expose every `returned: request` attribute in that resource.

[RFC 7643 §7](https://www.rfc-editor.org/rfc/rfc7643.html#section-7) returns a
`returned: request` attribute after a write if the client specified it. The
`attributes` selector replaces only the default set, so it keeps that attribute.
The `excludedAttributes` selector can remove it.

## Boundary and limits

Projection parsing bounds comma-separated paths with
`ScimLimits::max_projection_paths`. A projection controls fields selected from
the supplied value; it does not authorize a response. Before sending a SCIM
response, adapters should call `Scim::validate_response`. It rejects writeOnly and
`returned: never` attributes that your code adds to the body after projection.

Structural `schemas` and `id` are retained when available and cannot be
removed through exclusions. Projection removes `password` in any letter case.
A request with values in both lists fails with `invalidValue`, because
[RFC 7644 §3.9](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.9) calls the
two parameters mutually exclusive. GET and POST search follow the same rule.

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
  requesting a parent complex value does not leak request-only children. The
  same rule covers the paths that `for_write` and `for_patch` record.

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
2. Authorize the full resource before projection.
3. Apply with `Scim::project`.
4. Check the exact response with `Scim::validate_response` and the same projection.
5. Serialize only the checked response.

`validate_response` accepts a missing required attribute only when the projection
can remove it. It also rejects attributes that the projection does not select.
It does not check permissions, so confirm that the response holds only
attributes that the caller may read. Follow the
[adapter contract](adapter-and-deployment-contract.md).

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Malformed or over-limit selector | Structured projection/path error |
| Both controls with values | `invalidValue` |
| `returned: never` or `writeOnly` output | Projection filters it by registry metadata, and response validation rejects it |
| Required attribute missing from a response | `Scim::validate_response` returns a server error unless the projection can remove it |
| Attribute that the projection does not select | `Scim::validate_response` returns a server error |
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
