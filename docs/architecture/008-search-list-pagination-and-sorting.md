# Search, List, Pagination, and Sorting

## Scope

This domain parses SCIM list-query parameters and `SearchRequest` bodies,
derives projection, filter, pagination, and sorting intent, and validates
`ListResponse` shapes. It does not query storage or create cursor values. The
exact API is in [public-api/search.md](public-api/search.md).

```rust
use scim_rs::v2::{ScimLimits, SearchRequest};

let request = SearchRequest::from_json_value(serde_json::json!({
    "schemas": ["urn:ietf:params:scim:api:messages:2.0:SearchRequest"],
    "filter": "active eq true",
    "sortBy": "userName",
    "sortOrder": "ascending",
    "count": 50
}))?;
request.validate_with_limits(ScimLimits::default())?;
let sort = request.sort_spec()?;
```

## Primary entry points

- `ListQuery::from_pairs` parses collection query parameters. `SearchRequest`
  parses the POST `/.search` message shape.
- `TolerantListQuery` and `TolerantSearchRequest` preserve a malformed filter
  for an adapter that needs to report it separately; `into_strict` restores a
  strict type or returns `InvalidFilter`.
- `pagination`, `projection`, and `sort_spec` derive typed request components.
- `Pagination` validates index boundaries. `PaginationMethod` distinguishes
  index and cursor capability descriptions.
- `SortSpec` validates the SCIM path and can sort JSON values, with registry
  variants for schema-aware behavior.
- `ListResponse::new`, `page`, and `validate` create and check the SCIM list
  response shape.

## Semantics and limits

`ScimLimits::max_search_results` caps a requested page. Cursor strings are
protocol fields, not secure tokens created or verified by this crate. The
adapter owns cursor issuance, signing, expiration, query execution, stable
backend ordering, resource authorization, and result counts.

Sorting and projection operate on supplied values. A backend mapping must be
allowlisted, and result authorization must occur before serializing a
`ListResponse`.

## Related docs

- [005 Filter](005-filter.md)
- [007 Projection](007-projection.md)
- [004 Schema, validation, extensions, and service provider config](004-schema-validation-extensions-and-service-provider-config.md)
- [Search semantics](../search-semantics.md)
