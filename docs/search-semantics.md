# Search And List Semantics

`SearchRequest` models the SCIM POST search body and defaults missing `schemas`
to `urn:ietf:params:scim:api:messages:2.0:SearchRequest`. Callers can use
`SearchRequest::validate` to require exactly that message schema URN, reject
duplicate or extra message schemas, and enforce 1-based `startIndex`.

`SearchRequest::pagination` mirrors the GET `ListQuery` helper: when either
`startIndex` or `count` is present, it returns a validated `Pagination` value
with a zero-based offset helper for storage adapters. Pagination rejects zero
`startIndex` values and rejects `count` values above the configured maximum;
the default maximum comes from `ScimLimits::default().max_search_results`.
Use the `*_with_limits` helpers when request parsing, request validation, and
`ServiceProviderConfig::from_limits` should share one advertised page-size
policy. `SearchRequest::projection` builds the same
`attributes`/`excludedAttributes` projection used by list queries.

`SearchRequest` and `ListQuery` remain strict: malformed filter strings fail
immediately. `TolerantSearchRequest` and `TolerantListQuery` are server-side
variants for request ingestion. They preserve attributes, exclusions, sorting,
and pagination while storing the malformed filter as `InvalidFilter`; converting
them with `into_strict` produces an error that maps to SCIM `invalidFilter`.

`SearchRequest::sort_spec` and `ListQuery::sort_spec` parse `sortBy` and
`sortOrder` into `SortSpec`. `SortSpec` can sort JSON resources directly or with
`SchemaRegistry` metadata. Registry-aware sorting honors `caseExact`, parses
`dateTime` values as instants, rejects unknown `sortBy` attributes or resources
without a `schemas` array of registered schema URN strings, rejects complex
attributes without a sub-attribute, and chooses the primary value for
multi-valued complex attributes when present. Schema-free sorting remains
best-effort and infers scalar sort types from JSON values. Missing values sort
last in ascending order and first in descending order. Registered extension
attributes can be sorted through schema-qualified URN paths.

`ListResponse::page` creates a validated response page from resources,
`totalResults`, and a 1-based `startIndex`. `ListResponse::validate` verifies
that exactly one ListResponse schema URN is present, `startIndex` is valid, and
`itemsPerPage` matches the length of `Resources`.

For callers that need to parse mixed resource lists, `ListResponse<AnyResource>`
uses schema-URN dispatch for built-in User, Group, Schema, ResourceType, and
ServiceProviderConfig resources. User/Group payloads require an explicit
top-level schema URN; structural fallbacks are limited to discovery resources
that commonly omit `schemas`.

When the optional `http` feature is enabled, `ScimHttpRequest::from_parts`
normalizes framework-owned method, path, and query data into SCIM request
targets such as collection, resource, search, Bulk, and discovery endpoints.
GET collection requests expose the same `ListQuery` parser described above.
The helper deliberately does not mount routes, extract bodies, authenticate
callers, resolve tenants, or execute storage operations; adapters keep those
responsibilities. Resource identifiers are kept as raw path segments, so
URL decoding remains adapter-owned.
