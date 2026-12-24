# Search, List, Pagination, and Sorting

> **Purpose and ownership:** the crate parses search intent and validates list responses; adapters own query execution, cursor security, and authorization.

## Scope

This domain parses SCIM list queries and `/.search` bodies, exposes their
filter, projection, pagination, and sorting, and builds `ListResponse` pages.
It does not query storage or create cursor values. The exact API is documented
in rustdoc on [docs.rs](https://docs.rs/scimera).

```rust
use scimera::v2::{Paging, Scim};

let query = Scim::default().query([
    ("filter", "active eq true"),
    ("sortBy", "userName"),
    ("count", "50"),
])?;
let matches = query.select(users)?;
let page = match query.paging(25)? {
    Paging::Index(page) => page.slice(&matches),
    _ => &matches,
};
let response = query.page(page, matches.len())?;
```

## Primary entry points

- `Scim::query` parses decoded GET pairs. `Scim::search` parses a POST
  `/.search` body. Both return a `Query`.
- `Query::filter`, `sort`, `projection`, and `paging` expose what the client
  asked for, to push it down to your store.
- `Query::select` filters and sorts resources in memory.
- `Query::page` projects one page and builds its response.
  `Query::cursor_page` does the same with continuation tokens.
- `Query::deny_conflicting_selectors` rejects a GET request that uses both
  `attributes` and `excludedAttributes`. `Scim::search` always rejects it.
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

`Scim::query` and `Scim::search` normalize index pagination:
`startIndex <= 0` becomes `1`, a count without a start index starts at `1`,
and negative `count` becomes `0`. `paging(default_count)` supplies the adapter's
page size when the client selects a page without a count. It returns
`Paging::Unspecified` when the client asks for no page at all. Both explicit and
default counts are checked against the applicable maximum, with excess values
classified as `invalidCount`.

Cursor pagination preserves an opaque RFC 3986-unreserved token. A request
cannot combine `cursor` with `startIndex`; count normalization still applies,
and `paging` then returns `Paging::Cursor`. The adapter owns cursor
encoding, signing, storage, expiration, authorization continuity, and stable
query execution. ServiceProviderConfig does not advertise cursor support unless
the caller opts in.

Sorting honors `caseExact`, compares date-times as instants, chooses the
primary item of a multi-valued complex attribute, supports registered extension
paths, and rejects unknown or structurally invalid paths. `schema_free::sort`
is best-effort. Missing values sort last ascending and first descending.

`Query::page` caps a page at `max_search_results` when the client asked for one,
and fails when the client asked for a cursor. Projection needs `schemas` on each
resource.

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
| `Query` | Checked list or search request | `Scim::query`, `Scim::search` |
| `TolerantQuery` | Request with a possibly malformed filter | `Scim::query_tolerant`, `Scim::search_tolerant` |
| `Paging`, `Pagination` | Requested page | `Query::paging` |
| `ListResponse<T>` | Response page | `Query::page`, `Query::cursor_page` |
| `SearchRequest` | Message for a client to send | struct literal, `to_json_*` |

## Workflow

1. Parse the request with `Scim::query` or `Scim::search`.
2. Map its filter, sort, and paging to an allowlisted, authorized backend query,
   or call `select` on resources in memory.
3. Apply stable ordering and adapter-owned cursor policy.
4. Build the response with `page` or `cursor_page`.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Count above `max_search_results` | `invalidCount` |
| Cursor combined with `startIndex` | Rejected |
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
- [Standards traceability](../standards-traceability.md)
