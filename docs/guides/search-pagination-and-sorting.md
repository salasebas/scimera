# Search, List, Pagination, and Sorting

> **Purpose and ownership:** the crate parses search intent and validates list responses; adapters own query execution, cursor security, and authorization.

## Scope

This domain parses SCIM list queries and `/.search` bodies, exposes their
filter, projection, pagination, and sorting, and builds `ListResponse` pages.
It does not query storage or create cursor values. The exact API is documented
in rustdoc on [docs.rs](https://docs.rs/scimera).

```rust
use scimera::v2::Scim;

let query = Scim::default().query([
    ("filter", "active eq true"),
    ("sortBy", "userName"),
    ("count", "50"),
])?;
let matches = query.select(users)?;
let page = query.index_page(25);
let response = query.index_response(page.slice(&matches), matches.len())?;
```

## Primary entry points

- `Scim::query` parses decoded GET pairs. `Scim::search` parses a POST
  `/.search` body. Both return a `Query`.
- `Query::filter`, `sort`, and `projection` expose what the client asked for, to
  push it down to your store.
- `Query::index_page` returns the page for a provider that supports only
  `startIndex`. `Query::page` returns a `PageRequest` for a provider that
  supports cursors.
- `Query::reject_excess_count` refuses a `count` above the maximum.
- `Query::select` filters and sorts resources in memory.
- `Query::index_response` projects one page and builds its response.
  `Query::cursor_response` does the same with continuation tokens.
- `Scim::query_tolerant` and `Scim::search_tolerant` keep a malformed filter as
  data. `into_strict` returns it as an error, and `discard_invalid_filter`
  drops it, so the query then matches every resource.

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
| `count` above the maximum | Reduced to the maximum. `Query::count` keeps the requested value | Call `reject_excess_count` first to return `invalidCount` |
| `cursor` sent to a provider without cursor support | `index_page` ignores it and keeps `count` and `startIndex` | Check `Query::cursor` and return an error |
| `attributes` with `excludedAttributes` | `invalidValue`. An empty list does not conflict | None |
| POST body without `schemas` | Accepted as a SearchRequest. A wrong, extra, empty, or `null` value is rejected | None |
| Known GET parameter sent twice | `invalidValue`, because a gateway might read the other value. Repeated unknown parameters are ignored | Join the values before you call `Scim::query` |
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
use scimera::v2::{PageRequest, PaginationMethod, Scim};

let query = Scim::default().query([("cursor", "abc"), ("count", "5")])?;

// The provider supports only `startIndex`.
let page = query.index_page(25);
assert_eq!((page.offset(), page.count()), (0, 5));

// The provider supports both methods and defaults to `startIndex`.
match query.page(PaginationMethod::Index, 25)? {
    PageRequest::Index(page) => { /* read page.count() rows from page.offset() */ }
    PageRequest::Cursor { cursor, count } => { /* `None` asks for the first page */ }
}
```

`page` returns `invalidCursor` when the cursor has characters outside the RFC 3986
unreserved set, or when it comes with `startIndex`. Parsing does not
check the cursor, because it does not know which methods the provider supports.
If the request selects neither method, `page` uses the default that you pass. A
provider that supports only cursors must also handle `PageRequest::Index`, which
means that the client sent `startIndex`.

The adapter owns cursor encoding, signing, storage, expiration, authorization
continuity, and stable query execution. RFC 9865 expects the same `count` on every
page of a cursor query. Compare `Query::count`, not the reduced page size.
ServiceProviderConfig does not advertise cursor support unless the caller opts in.

### Sorting

Sorting honors `caseExact`, compares date-times as instants, chooses the
primary item of a multi-valued complex attribute, supports registered extension
paths, and rejects unknown or structurally invalid paths. `schema_free::sort`
is best-effort. Missing values sort last ascending and first descending.

### Responses

`Query::index_response` and `Query::cursor_response` reject a page above the
requested `count` or `max_search_results`. The one exception is a complete
index result for a client that sent neither `startIndex` nor `count`. Projection
needs `schemas` on each resource.

When you decode a list, Scimera uses the length of `Resources` for a missing
`itemsPerPage`. Only a list with `totalResults: 0` can omit `Resources`.
Call `ListResponse::validate` to check the schema, page size, indices, and
cursors. It applies no local limit to the number of resources received.

An index page needs a total. A nonempty page must fit within that total.
Read the page and total from the same snapshot to avoid inconsistent results.
An empty page may start past the end.

A cursor page can omit the total. Set `PageCursors::next` to `None` on the
last page. An empty `nextCursor` would restart the query. A last page can
omit both cursors and `startIndex`, so the response alone cannot tell you
whether the provider omitted a continuation by mistake.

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
| `Query` | Checked list or search request | `Scim::query`, `Scim::search` |
| `TolerantQuery` | Request with a possibly malformed filter | `Scim::query_tolerant`, `Scim::search_tolerant` |
| `Pagination` | Index window | `Query::index_page` |
| `PageRequest` | Index window or cursor page | `Query::page` |
| `ListResponse<T>` | Response page | `Query::index_response`, `Query::cursor_response` |
| `SearchRequest` | Message for a client to send | struct literal, `to_json_*` |

## Workflow

1. Parse the request with `Scim::query` or `Scim::search`.
2. Map its filter, sort, and page to an allowlisted, authorized backend query,
   or call `select` on resources in memory.
3. Apply stable ordering and adapter-owned cursor policy.
4. Build the response with `index_response` or `cursor_response`.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Count above `max_search_results` | Reduced to the maximum, or `invalidCount` from `reject_excess_count` |
| Cursor combined with `startIndex` | `invalidCursor` from `page`; `index_page` ignores the cursor |
| Both projection selectors | `invalidValue` |
| Malformed filter | `invalidFilter`; the tolerant methods keep it as data |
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
- [RFC support](../support-matrix.md)
