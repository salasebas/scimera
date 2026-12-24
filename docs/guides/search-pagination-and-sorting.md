# Search, List, Pagination, and Sorting

> **Purpose and ownership:** the crate parses search intent and validates list responses; adapters own query execution, cursor security, and authorization.

## Scope

This domain parses SCIM list-query parameters and `SearchRequest` bodies,
derives projection, filter, pagination, and sorting intent, and validates
`ListResponse` shapes. It does not query storage or create cursor values. The
exact API is documented in rustdoc on [docs.rs](https://docs.rs/scimera).

```rust
use scimera::v2::{ScimLimits, SearchRequest};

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

GET query parsing and SearchRequest deserialization normalize index pagination:
`startIndex <= 0` becomes `1`, a count without a start index starts at `1`,
and negative `count` becomes `0`. A missing count stays absent until
`pagination(default_count)` supplies the adapter's page size. Both explicit and
default counts are checked against the applicable maximum, with excess values
classified as `invalidCount`.

Cursor pagination preserves an opaque RFC 3986-unreserved token. A request
cannot combine `cursor` with `startIndex`; count normalization still applies,
but the index `pagination()` helper then returns `None`. The adapter owns cursor
encoding, signing, storage, expiration, authorization continuity, and stable
query execution. ServiceProviderConfig does not advertise cursor support unless
the caller opts in.

Strict request types reject malformed filters during parsing. Tolerant list and
search types preserve every other request field while carrying
`InvalidFilter`; `into_strict` later produces the redacted `invalidFilter`
error.

`SortSpec` validates the SCIM path. Registry-aware sorting honors `caseExact`,
compares date-times as instants, chooses the primary item of a multi-valued
complex attribute, supports registered extension paths, and rejects unknown or
structurally invalid paths. Schema-free sorting remains best-effort. Missing
values sort last ascending and first descending.

`ListResponse::validate` requires exactly the ListResponse schema, validates
`itemsPerPage` against `Resources`, and checks index-page consistency. It rejects
pages over 200 resources, whatever limit you configure ([#106](https://github.com/salasebas/scimera/issues/106)). Empty
index pages may start beyond `totalResults`. Cursor responses may omit
`totalResults` and `startIndex`, and may carry next and previous cursors. The
current validator only identifies some first/final-page shapes; see the known
RFC 9865 gaps in [RFC traceability](../rfcs/rfc9865.md) before treating it as a
complete cursor-response conformance boundary.

`ListResponse<AnyResource>` dispatches heterogeneous built-in resources by
top-level schema URN. User and Group require explicit discriminators;
structural fallbacks are limited to discovery resources that commonly omit
`schemas`.

## Related docs

- [005 Filter](filters.md)
- [007 Projection](projection.md)
- [004 Schema, validation, extensions, and service provider config](../guides/schema-validation-and-extensions.md)

## Runnable quickstart

See [`examples/search_and_pagination.rs`](../../examples/search_and_pagination.rs):

```bash
cargo run --example search_and_pagination
```

## Main types

| Type | Role | Main construction or parsing entry point |
|---|---|---|
| `ListQuery` | GET collection query | `ListQuery::from_pairs`, `from_json_*` |
| `SearchRequest` | POST `/.search` message | `SearchRequest::from_json_*` |
| `Pagination` | Validated index window | `pagination(default_count)` |
| `SortSpec`, `Projection` | Derived query intent | `sort_spec`, `projection` |
| `ListResponse<T>` | Validated response page | `ListResponse::page`, `validate` |

## Workflow

1. Parse a strict GET query or SearchRequest body.
2. Derive filter, projection, pagination, and sorting intent.
3. Map intent to an allowlisted, authorized backend query.
4. Apply stable ordering and adapter-owned cursor policy.
5. Construct and validate `ListResponse` before serialization.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Count above `max_search_results` | `invalidCount` |
| Cursor combined with `startIndex` | Rejected |
| Malformed filter at strict boundary | `invalidFilter`; tolerant types preserve it as data |
| Invalid response counts/cursors | Safe output-invariant server error |
| Cursor signing, expiry, or lookup | Adapter-owned |

## Ownership boundary

| Crate-owned | Adapter-owned |
|---|---|
| Query/message parsing and typed intent | Storage query and pushdown |
| Index/cursor field validation and response shape | Cursor creation, signing, expiry, and invalidation |
| In-memory/schema-aware sorting and projection | Stable backend ordering, authorization, and totals |

## Related reference

- [Search API](../reference/public-api/search.md)
- [Public API boundaries](../architecture/public-api-boundaries.md)
- [Standards traceability](../standards-traceability.md)
