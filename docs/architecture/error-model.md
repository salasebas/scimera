# Error model

## Scope

The error domain separates semantic library failures from the RFC 7644
`ErrorResponse` sent on the wire. Semantic errors preserve typed reasons and
their diagnostic source chains. A single explicit projection assigns the HTTP
status, optional `scimType`, and redacted public detail. Exact current forms
are documented in rustdoc on [docs.rs](https://docs.rs/scimera).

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
`scimera::v2::error`, are public and documented, and are non-exhaustive when
callers may need to match them. `ProtocolError` remains narrow: it represents
validation failures for a status, a `scimType`, or raw `ErrorResponse` fields;
it is not a generic carrier for domain failures.

Data-only reason types may implement `Clone + Eq`. `ScimError` itself makes no
`Clone`, `Eq`, or `PartialEq` compatibility promise because a variant may retain
a concrete source error that cannot implement those traits. Because both the
semantic enum and extensible reason enums are non-exhaustive, downstream
matches include a wildcard arm.

The semantic methods are `status()`, `scim_type()`, `public_detail()`,
`to_error_response()`, and, with the `http` feature, `to_http_response()`.
Arbitrary and string-only semantic error constructors
have been removed. Diagnostic formatting belongs to `Display`; public protocol
prose belongs only to `public_detail()`.

`ScimError::to_error_response()` is the only semantic-to-wire conversion.
`to_http_response()` wraps its result and sets the same HTTP status. The raw
`ErrorResponse` DTO and its serde field types and names remain unchanged:
`schemas: Vec<String>`, string `status`, optional string `scimType`, and
optional `detail`. `ErrorResponse::new` remains an explicit adapter escape
hatch for authentication, authorization, extension statuses, and other
adapter-owned outcomes that are not produced by library semantics.

`scimera::v2` re-exports only `ScimError`, `ErrorResponse`, `ScimStatus`, and
`ScimType` from the error domain. Callers
that need reason types import them from `scimera::v2::error`.

```rust,ignore
use scimera::v2::error::FilterError;
use scimera::v2::{ErrorResponse, ScimError};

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

    error.to_error_response()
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
| Uniqueness conflict on create, replace, or PATCH | 409 | `uniqueness` |
| Query that matches too many results | 400 | `tooMany` |
| Filter, PATCH, or projection limit | 400 | absent |
| Bulk operation-count or payload-size limit | 413 | absent |
| PATCH target absent | 400 | `noTarget` |
| Invalid cursor | 400 | `invalidCursor` |
| Expired cursor | 400 | `expiredCursor` |
| Invalid count | 400 | `invalidCount` |
| Sensitive information in the request URI | 403 | `sensitive` |
| Resource missing or resource conflict | 404 / 409 | absent |
| Failed precondition | 412 | absent |
| Unacceptable or unsupported media | 406 / 415 | absent |
| Server resource, output, registry, serialization, or invariant fault, including output that holds a protected attribute and an invalid `ErrorResponse` | 500 | absent |

Two rows are project policy, because RFC 7644 leaves the choice open:

- **Uniqueness.** §3.3 requires 409 for create. For PUT and PATCH, Table 9 lists
  `uniqueness` under 400. Table 8 allows 409 for both methods but does not
  mention a duplicate value there. The crate sends 409 for all three, so one
  condition has one status. `ErrorResponse::validate` accepts both, and also
  400 and 403 for `sensitive`.
- **Local limits.** Table 9 defines `tooMany` as a filter that yields too many
  results, so a client reacts by narrowing the filter. That does not shorten a long
  filter or a PATCH request, so a filter, PATCH, or projection limit has no
  `scimType`. The number of terms in a filter has no limit of its own.
  `max_filter_length` bounds it.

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
policy before recording diagnostic output, because reasons may still name
attributes, schemas, and other identifiers taken from the input.

Reasons that report a JSON failure store a `RedactedJsonError` instead of the
`serde_json::Error`. It keeps the failure category and, for malformed or
truncated JSON, the line and column. Serde messages quote the rejected value,
and custom `Deserialize` and `Serialize` implementations can put any text in
them, so the message is dropped from `Display`, `Debug`, and the whole source
chain. The expected type is dropped with it: serde exposes it only as part of
that free-form message. Data failures, where valid JSON does not fit the target
type, also drop the position, because `serde_json` can read it from the end of
the message.
`RedactedJsonError` can be built from any `serde_json::Error`, and a new reason
that reports a JSON failure must use it.

## Consequences

Domain operations return one semantic error family instead of independently
choosing wire status/type/detail. New reasons must join the exhaustive internal
classifier and remain absent from public detail until explicitly allowlisted
and tested. Output-state failures override nested request-style classifications
to avoid blaming clients for server faults.

Construction, inspection, and conversion mechanics are in the
[error-handling guide](../guides/error-handling.md).

## Related docs

- [006 Patch](../guides/patch.md)
- [009 Bulk](../guides/bulk.md)
- [011 HTTP and ETag](../guides/http-and-etag.md)
- [Error response semantics](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.12)
