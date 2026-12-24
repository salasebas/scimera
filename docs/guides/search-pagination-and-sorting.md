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
let page = request.index_page(25, ScimLimits::default());
let sort = request.sort_spec()?;
```

## Primary entry points

- `ListQuery::from_pairs` parses collection query parameters. `SearchRequest`
  parses the POST `/.search` message shape.
- `TolerantListQuery` and `TolerantSearchRequest` preserve a malformed filter
  for an adapter that needs to report it separately; `into_strict` restores a
  strict type or returns `InvalidFilter`.
- `index_page` returns the page for a provider that supports only `startIndex`.
  `page` returns a `PageRequest` for a provider that supports cursors.
- `reject_excess_count` refuses a `count` above the maximum.
- `projection` and `sort_spec` derive the other typed request components.
- `Pagination` validates index boundaries. `PaginationMethod` distinguishes
  index and cursor capability descriptions.
- `SortSpec` validates the SCIM path and can sort JSON values, with registry
  variants for schema-aware behavior.
- `ListResponse::new`, `page`, and `validate` create and check the SCIM list
  response shape.

## Semantics and limits

`ScimLimits::max_search_results` is the largest page that a request resolves to.
Cursor strings are
protocol fields, not secure tokens created or verified by this crate. The
adapter owns cursor issuance, signing, expiration, query execution, stable
backend ordering, resource authorization, and result counts.

Sorting and projection operate on supplied values. A backend mapping must be
allowlisted, and result authorization must occur before serializing a
`ListResponse`.

### Query policies

The RFCs leave these cases to the provider. GET and POST use the same defaults.

| Request | Default | Other choice |
|---|---|---|
| `count` above the maximum | Reduced to the maximum. The `count` field keeps the requested value | Call `reject_excess_count` first to return `invalidCount` |
| `cursor` sent to a provider without cursor support | `index_page` ignores it and keeps `count` and `startIndex` | Check the `cursor` field and return an error |
| `attributes` with `excludedAttributes` | `invalidValue`. An empty list does not conflict | None |
| POST body without `schemas` | Accepted as a SearchRequest. A wrong, extra, empty, or `null` value is rejected | None |
| `null` selector list in JSON | Same as `[]` and as an absent list | None |

Choose rejection for `count` if your clients treat a page shorter than `count`
as the last page. RFC 7644 lets a provider return fewer results than requested,
so other clients read `totalResults` or `nextCursor` instead.

### Pages

`startIndex` below `1` becomes `1`, and a negative `count` becomes `0`. A `count`
that does not fit the platform integer is an `invalidValue` error. A JSON number
too large to decode at all is `invalidSyntax`. When the request has no `count`, `index_page` and `page` use the default size that you
pass, reduced to the maximum if needed.

```rust
use scimera::v2::{ListQuery, PageRequest, PaginationMethod, ScimLimits};

let limits = ScimLimits::default();
let query = ListQuery::from_pairs([("cursor", "abc"), ("count", "5")])?;

// The provider supports only `startIndex`.
let page = query.index_page(25, limits);
assert_eq!((page.offset(), page.count), (0, 5));

// The provider supports both methods and defaults to `startIndex`.
match query.page(PaginationMethod::Index, 25, limits)? {
    PageRequest::Index(page) => { /* read page.count rows from page.offset() */ }
    PageRequest::Cursor { cursor, count } => { /* `None` asks for the first page */ }
}
```

`page` returns `invalidCursor` when the cursor has characters outside the RFC 3986
unreserved set, or when it comes with `startIndex`. Parsing and `validate` do not
check the cursor, because they do not know which methods the provider supports.
If the request selects neither method, `page` uses the default that you pass. A
provider that supports only cursors must also handle `PageRequest::Index`, which
means that the client sent `startIndex`.

The adapter owns cursor encoding, signing, storage, expiration, authorization
continuity, and stable query execution. RFC 9865 expects the same `count` on every
page of a cursor query. Compare the `count` field, not the reduced page size.
ServiceProviderConfig does not advertise cursor support unless the caller opts in.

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
| `Pagination` | Index window | `index_page` |
| `PageRequest` | Index window or cursor page | `page` |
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
| Count above `max_search_results` | Reduced to the maximum, or `invalidCount` from `reject_excess_count` |
| Cursor combined with `startIndex` | `invalidCursor` from `page`; `index_page` ignores the cursor |
| Both projection selectors | `invalidValue` |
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
