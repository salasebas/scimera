# HTTP and ETag

## Scope

ETag values are core protocol helpers. HTTP request-target parsing, content
type and Accept validation, conditional-header decisions, and asynchronous
response metadata require the optional `http` feature. They remain
framework-neutral and do not mount SCIM routes. See [public-api/etag.md](public-api/etag.md)
and [public-api/http.md](public-api/http.md).

```rust
use scim_rs::v2::ETag;

let etag = ETag::strong("resource-version-42")?;
assert!(!etag.is_weak());
```

With `http` enabled, import request and conditional helpers from the
feature-gated `scim_rs::v2::http` namespace:

```rust
#[cfg(feature = "http")]
use scim_rs::v2::http::{ScimHttpRequest, ScimRequestTarget};
```

## Primary entry points

- `ETag::parse`, `strong`, `weak`, and `weak_sha256` construct or parse SCIM
  version values. `ETagStrength` records weak versus strong semantics.
- `ScimHttpRequest::from_parts` parses an HTTP-neutral request with request
  target validation. Limits-aware construction is available.
- `validate_request_content_type`, `validate_scim_json_content_type`, and
  `validate_scim_accept` enforce SCIM media-type rules.
- `evaluate_conditional_headers` produces a typed
  `ConditionalRequestDecision`; `ScimAsyncPreference` and
  `ScimAsyncAcceptedResponse` model optional asynchronous metadata.

## Boundary and semantics

ETags describe versions; storage chooses the version source and applies the
conditional decision atomically with writes. HTTP helpers parse and validate
headers and request targets, but adapters own route mounting, body extraction,
authentication, authorization, response serialization, and status selection.
Accept quality values and request method semantics should be passed through the
typed HTTP helpers rather than reconstructed by framework glue.

## Related docs

- [010 Errors and error responses](010-errors-and-error-responses.md)
- [014 Feature-gated APIs](014-feature-gated-apis.md)
- [HTTP support boundary](../support-matrix.md)
