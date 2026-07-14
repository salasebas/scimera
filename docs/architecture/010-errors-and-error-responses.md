# Errors and Error Responses

## Scope

The error domain separates semantic library failures from the RFC 7644
`ErrorResponse` sent on the wire. Semantic errors preserve typed reasons and
their diagnostic source chains. A single explicit projection assigns the HTTP
status, optional `scimType`, and redacted public detail. The exact current
forms are in [public-api/error.md](public-api/error.md).

This document records the implemented typed-error contract. It does not change
the serialized `ErrorResponse` shape.

## Implemented semantic API

`ScimError` is the single public semantic error type. It is a documented
`thiserror` enum with the following declaration properties and exact top-level
variants:

```rust,ignore
#[non_exhaustive]
#[derive(Debug, thiserror::Error)]
pub enum ScimError {
    Protocol(ProtocolError),
    Filter(FilterError),
    Path(PathError),
    Projection(ProjectionError),
    Search(SearchError),
    Schema(SchemaError),
    Resource(ResourceError),
    Patch(PatchError),
    Bulk(BulkError),
    #[cfg(feature = "http")]
    Http(HttpError),
    ETag(ETagError),
    SecurityEvent(SecurityEventError),
    Json(JsonError),
    Service(ServiceError),
    Internal(InternalError),
}
```

The focused reason types are `ProtocolError`, `FilterError`, `PathError`,
`ProjectionError`, `SearchError`, `SchemaError`, `ResourceError`, `PatchError`,
`BulkError`, feature-gated `HttpError`, `ETagError`, `SecurityEventError`,
`JsonError`, `ServiceError`, and `InternalError`. They live under
`scim_rs::v2::error`, are public and documented, and are non-exhaustive when
callers may need to match them. `ProtocolError` remains narrow: it represents
validation failures for a status, a `scimType`, or raw `ErrorResponse` fields;
it is not a generic carrier for domain failures.

Data-only reason types may implement `Clone + Eq`. `ScimError` itself makes no
`Clone`, `Eq`, or `PartialEq` compatibility promise because a variant may retain
a concrete source error that cannot implement those traits. Because both the
semantic enum and extensible reason enums are non-exhaustive, downstream
matches include a wildcard arm.

The semantic methods are `status()`, `scim_type()`, `public_detail()`, and
`to_error_response()`. Arbitrary and string-only semantic error constructors
have been removed. Diagnostic formatting belongs to `Display`; public protocol
prose belongs only to `public_detail()`.

`From<&ScimError> for ErrorResponse` is the canonical semantic-to-wire
conversion, and `ScimError::to_error_response()` delegates to it. The raw
`ErrorResponse` DTO and its serde field types and names remain unchanged:
`schemas: Vec<String>`, string `status`, optional string `scimType`, and
optional `detail`. `ErrorResponse::new` remains an explicit adapter escape
hatch for authentication, authorization, extension statuses, and other
adapter-owned outcomes that are not produced by library semantics.

The crate-root facade continues to re-export only `ScimError`,
`ErrorResponse`, `ScimStatus`, and `ScimType` from the error domain. Callers
that need reason types import them from `scim_rs::v2::error`.

```rust,ignore
use scim_rs::v2::error::FilterError;
use scim_rs::v2::{ErrorResponse, ScimError};

fn inspect_and_convert(error: &ScimError) -> ErrorResponse {
    match error {
        ScimError::Filter(reason) => {
            // `reason` is a typed `&FilterError`; inspect its documented
            // variants or fields here without parsing `Display` output.
            let _: &FilterError = reason;
        }
        _ => {
            // Required for the non-exhaustive semantic enum.
        }
    }

    ErrorResponse::from(error)
}
```

## Semantic-to-wire classification

The semantic classifier is exhaustive inside the crate. It derives protocol
fields from the reason instead of storing independently chosen status/type
pairs.

| Semantic outcome | Status | `scimType` |
|---|---:|---|
| Malformed or invalid filter | 400 | `invalidFilter` |
| Malformed standalone path | 400 | `invalidPath` |
| Request schema or value failure | 400 | `invalidValue` |
| Malformed request document | 400 | `invalidSyntax` |
| Version mismatch | 400 | `invalidVers` |
| Mutability violation | 400 | `mutability` |
| Uniqueness conflict | 409 | `uniqueness` |
| Bounded parser, PATCH, or projection limit | 400 | `tooMany` |
| Bulk operation-count or payload-size limit | 413 | absent |
| PATCH target absent | 400 | `noTarget` |
| Invalid cursor | 400 | `invalidCursor` |
| Expired cursor | 400 | `expiredCursor` |
| Invalid count | 400 | `invalidCount` |
| Sensitive output policy | 403 | `sensitive` |
| Resource missing or resource conflict | 404 / 409 | absent |
| Unacceptable or unsupported media | 406 / 415 | absent |
| Server resource, output, registry, serialization, or invariant fault | 500 | absent |

Request-operation wrappers delegate `status()` and `scim_type()` to their
source so a typed filter, path, schema, or value failure keeps its protocol
classification. Output, existing-resource, adapter-response, and invariant
wrappers own their classification: they override even a nested request-style
source and return 500 with no `scimType`. This prevents failures in server
state or response generation from being mislabeled as client input errors.

## Public detail and diagnostics

`public_detail()` is an allowlist, not a redaction pass over `Display`. It may
emit only stable category text plus approved field or path names. A reason may
include such a name only when the name itself is not secret and doing so helps
the client locate the error.

The public detail must omit rejected values, raw filter text, cursor contents,
ETag contents, Bulk IDs, header values, serde diagnostics, time diagnostics,
HTTP diagnostics, backend messages, and internal invariant messages. Internal
errors always use a fixed generic detail. Newly added reason fields are private
by default from the public-detail projection until explicitly allowlisted and
covered by a redaction test.

`Display` and `Error::source()` are diagnostic APIs for logs, debugging, and
source traversal. Neither may be used implicitly to populate `public_detail`
or an `ErrorResponse`. Adapters apply their own logging and sensitive-data
policy before recording diagnostic output.

## Primary entry points

- `ScimError` is the semantic error enum; its accessors expose the centralized
  protocol projection without exposing arbitrary status/type construction.
- Focused reason types under `scim_rs::v2::error` preserve structured context
  and concrete sources.
- `From<&ScimError> for ErrorResponse` is the standard library-error response
  conversion.
- `ScimStatus::try_from_u16` validates an untrusted numeric status; `as_u16`
  returns the wire integer.
- `ScimType::parse` and `as_str` map standard SCIM error type strings.
- `ErrorResponse` remains the raw RFC DTO. Its constructors, JSON helpers, and
  `validate` support adapter-owned responses and received wire documents.

## Related docs

- [006 Patch](006-patch.md)
- [009 Bulk](009-bulk.md)
- [011 HTTP and ETag](011-http-and-etag.md)
- [Error response semantics](../standards-traceability.md)
