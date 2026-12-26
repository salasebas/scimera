# Handle HTTP requests and conditional writes

Enable `http` for request and header helpers. The core `ETag` type works
without it. Run [the HTTP example](../../examples/http_helpers.rs) with
`cargo run --example http_helpers --features http`.

## Parse the target

Pass `Scim::http_request` a path relative to the service root. Strip
`/v2` first or the helper interprets `/v2/Users` as a resource named
`Users` in the collection `/v2`. Decode resource IDs once after splitting
the path. Resolve `/Me` in the authenticated caller's tenant.

For collection GETs, the helper splits query pairs without percent-decoding.
For encoded queries, classify the path with `None` for the query. Split
the raw query into pairs, decode each name and value once, and use
`Scim::query` for the actual search. This keeps `%26` inside a value.
Check [access and sensitive filters](../adapter-contract.md#before-lookup)
before querying the store.

## Media types

Reject repeated `Content-Type` fields. Pass the actual body presence to
`validate_request_content_type` regardless of method. With no body, the
helper ignores the field. With a body, an absent field defaults to
`application/scim+json`. Enforce CSRF protection for cookie authentication
even if the header is missing.

Scimera also accepts `application/json` for compatibility. Validate both
as UTF-8 SCIM payloads. A quoted UTF-8 charset is valid. Unsupported
types, charsets, or parameters return 415. A missing parameter assignment
returns 400.

Before writing, join repeated `Accept` fields with commas and call
`negotiate_scim_media_type`. Set the response `Content-Type` to the result
and include `Accept` in `Vary`.

- An absent field or a positive tie selects SCIM JSON. An empty list or
  refusal of both types returns 406. Repeated weights in one range return 400.
- Each type takes the highest weight among its most specific matches.
  An exact match beats `application/*`, which beats `*/*`. A UTF-8 charset
  before `q` increases specificity. Other parameters before `q` prevent
  a match. For example, `application/scim+json;q=0, */*` selects JSON.

## Check a resource version

After authorization, return 404 if the operation requires an existing
resource and none exists. If creation is possible, pass
`CurrentResource::Missing` for an absent resource. For an existing resource,
pass `CurrentResource::Untagged` or `CurrentResource::Tagged(&etag)`.

Call `ConditionalHeaders::evaluate` in the same transaction as the write.
It validates both headers before checking `If-Match` and then `If-None-Match`.
A standalone `*` matches any existing resource. A quoted `"*"` is a tag.
Preserve commas inside quoted tags. A wildcard in a list returns 400.

- `If-Match` requires identical strong tags by default under
  [RFC 7232 §3.1](https://www.rfc-editor.org/rfc/rfc7232#section-3.1).
  A failed match returns a 412 decision.
- `If-None-Match` ignores tag strength. A match gives 304 for GET or HEAD
  and 412 for writes. Only `Proceed` allows the operation to continue.

For clients that send weak tags as in
[RFC 7644 §3.14](https://www.rfc-editor.org/rfc/rfc7644#section-3.14),
`evaluate_with_policy(method, current, IfMatchPolicy::AllowIdenticalWeak)`
also accepts identical weak tags. This departs from HTTP strong comparison.
Use it only if the tag changes on every revision you need to protect.
Reusing a weak tag can allow a stale write.

## Return the committed version

Use `ETag::strong` only when every change to the GET representation changes
the version. The constructor checks syntax alone. For `ETag::weak_sha256`,
include computed values such as `groups` and exclude `meta.version` so the
tag does not hash itself. Emit the committed tag with `ETag::to_header_value`
and keep it consistent with `meta.version`.
