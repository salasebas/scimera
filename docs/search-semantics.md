# Search And List Semantics

`SearchRequest` models the SCIM POST search body and defaults missing `schemas`
to `urn:ietf:params:scim:api:messages:2.0:SearchRequest`. Callers can use
`SearchRequest::validate` to require exactly that message schema URN, reject
duplicate or extra message schemas, validate `sortBy`, and enforce pagination
limits.

For the public support boundary and adapter-owned backend search behavior, see
[Support Matrix](support-matrix.md).

`SearchRequest::pagination` mirrors the GET `ListQuery` helper: when either
`startIndex` or `count` is present and no cursor is present, it returns a
validated index `Pagination` value with a zero-based offset helper for storage
adapters. GET query parsing and SearchRequest JSON deserialization accept signed
boundary numbers and normalize RFC 7644 index pagination before callers inspect
the parsed fields: `startIndex` values of `0` or below become `1`, a missing
`startIndex` becomes `1` when `count` is present, and negative `count` values
become `0`. A missing `count` stays absent until `pagination(default_count)` is
called, where the caller-provided default page size is used. That default page
size is separate from the maximum page size; `pagination(default_count)` still
checks against `ScimLimits::default().max_search_results`, while
`pagination_with_limits` checks against the supplied limits. Count values above
the configured maximum produce SCIM `invalidCount`. Use the `*_with_limits`
helpers when request parsing, request validation, and advertised page-size
policy should share one limit. `SearchRequest::projection` builds the same
`attributes`/`excludedAttributes` projection used by list queries.

RFC 9865 cursor pagination is modeled at the DTO boundary. `ListQuery`,
`TolerantListQuery`, `SearchRequest`, and `TolerantSearchRequest` preserve the
opaque `cursor` string and validate that non-empty values contain only RFC 3986
unreserved characters. Empty or omitted cursor values can represent the first
cursor-paginated request. A request must not include both `cursor` and
`startIndex`, because those fields select different pagination methods. When
`cursor` is present, `count` still uses the same normalization and maximum
checks, but the index `pagination()` helper returns `None`; adapters own cursor
decoding, signing, storage, expiry, authorization, and result-window execution.
The crate can emit `invalidCursor` for malformed cursor strings or ambiguous
cursor/index method selection, but it does not attempt to detect expired
cursors.

`ServiceProviderConfig` omits the RFC 9865 `pagination` capability by default,
so existing configs do not advertise cursor support accidentally. Callers that
support cursor pagination can set `PaginationConfig` through the builder. Index
pagination remains the compatibility default unless the caller explicitly sets
`defaultPaginationMethod` to `cursor`.

`SearchRequest` and `ListQuery` remain strict: malformed filter strings fail
immediately. `TolerantSearchRequest` and `TolerantListQuery` are server-side
variants for request ingestion. They preserve attributes, exclusions, sorting,
and pagination while storing the malformed filter as `InvalidFilter`; converting
them with `into_strict` produces an error that maps to SCIM `invalidFilter`.

`SearchRequest::sort_spec` and `ListQuery::sort_spec` parse `sortBy` and
`sortOrder` into `SortSpec`; `ListQuery` parsing plus strict and tolerant
SearchRequest validation reject malformed `sortBy` paths. `SortSpec` can sort
JSON resources directly or with `SchemaRegistry` metadata. Registry-aware
sorting honors `caseExact`, parses `dateTime` values as instants, rejects
unknown `sortBy` attributes or resources without a `schemas` array of
registered schema URN strings, rejects complex attributes without a
sub-attribute, and chooses the primary value for multi-valued complex attributes
when present. Schema-free sorting remains best-effort and infers scalar sort
types from JSON values. Missing values sort last in ascending order and first in
descending order. Registered extension attributes can be sorted through
schema-qualified URN paths.

`ListResponse::page` creates a validated index response page from resources,
`totalResults`, and a 1-based `startIndex`. `ListResponse::validate` verifies
that exactly one ListResponse schema URN is present, `startIndex` is valid, and
`itemsPerPage` matches the length of `Resources`. Non-empty index pages must not
return more resources than `totalResults`; an empty page may use a `startIndex`
beyond `totalResults` to represent a request past the end of the index result
set. Cursor responses can include `nextCursor` and `previousCursor`; `nextCursor`
omission means no more pages, `previousCursor` is rejected on the first page,
and `totalResults` may be omitted when the provider cannot estimate it. Cursor
responses may also omit `startIndex`; `ListResponse::validate` allows that when
the response has cursor metadata or omits `totalResults`.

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
