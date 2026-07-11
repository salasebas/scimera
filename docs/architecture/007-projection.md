# Projection

## Scope

Projection models the SCIM `attributes` and `excludedAttributes` query
parameters, validates their attribute paths, and applies the result to JSON,
User, or Group values. The [generated projection reference](public-api/projection.md)
lists every public parser and application helper.

```rust
use scim_rs::v2::{Projection, ScimLimits};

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

## Related docs

- [004 Schema, validation, extensions, and service provider config](004-schema-validation-extensions-and-service-provider-config.md)
- [008 Search, list, pagination, and sorting](008-search-list-pagination-and-sorting.md)
- [Projection semantics](../projection-semantics.md)
