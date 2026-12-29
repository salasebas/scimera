# Error handling

> **Purpose and ownership:** the crate classifies protocol failures and builds
> safe SCIM error responses; adapters decide how to log, transport, and extend
> those responses.

## Quickstart

```rust
use scimera::v2::{ErrorResponse, Scim, User};

fn create_user(scim: &Scim, body: &[u8]) -> Result<User, ErrorResponse> {
    scim.create(body).map_err(|error| error.to_error_response())
}
```

See [`examples/build_error.rs`](../../examples/build_error.rs). Run it with:

```bash
cargo run --example build_error
```

## Main types

| Type | Role | Main entry point |
|---|---|---|
| `ScimError` | Typed semantic library failure | Returned by fallible crate APIs |
| `ErrorResponse` | RFC 7644 wire DTO | `ScimError::to_error_response` or `ErrorResponse::new` |
| `ScimStatus` | Validated SCIM status | `ScimStatus::try_from` |
| `ScimType` | Standard SCIM error type | `str::parse` |
| Reason enums | Domain-specific diagnostic context | Import from `scimera::v2::error` |

## Workflow

1. Call a strict crate API and retain its `ScimError`.
2. Inspect a typed reason only when adapter policy needs it; downstream matches
   on non-exhaustive enums include a wildcard.
3. Report what only your service can detect with a `ScimError` constructor:

   | Outcome | Constructor | Status |
   |---|---|---|
   | The resource does not exist | `ScimError::not_found("User")` | 404 |
   | A value is taken, on create, replace, or PATCH | `ScimError::not_unique("userName")` | 409 `uniqueness` |
   | `If-Match` or another precondition failed | `ScimError::precondition_failed()` | 412 |
   | The query matches too many results | `ScimError::too_many_results()` | 400 `tooMany` |
   | The URL carries sensitive information | `ScimError::sensitive_uri()` | 403 `sensitive` |

4. Build the response with `error.to_http_response()` (`http` feature). It sets
   the HTTP status, an `ErrorResponse` body, and an `application/scim+json`
   `Content-Type`. Replace that header if `negotiate_scim_media_type` selected
   `application/json`. Serialize the body with `to_json_string()` or the JSON type
   of your framework. Without the feature, send `error.to_error_response()` with
   the status from `error.status()`.
5. Log diagnostics separately under the adapter's sensitive-data policy.

## Validation and error behavior

| Boundary | Result |
|---|---|
| Malformed status, `scimType`, or `ErrorResponse` | `ProtocolError` through `ScimError`, HTTP 500 without a `scimType` |
| Semantic error conversion | Central status, optional `scimType`, and allowlisted public detail |
| Raw adapter-owned outcome | `ErrorResponse::new`, followed by `validate` |
| Filter, PATCH, or projection limit | HTTP 400, no `scimType` |
| Internal/output invariant, or a response that holds a password | HTTP 500, no `scimType`, generic public detail |

`public_detail()` is an allowlist. Never copy `Display`, raw filters,
cursors, ETags, Bulk IDs, tokens, header values, serde text, backend messages,
or source-chain diagnostics into a response.

JSON failures carry a `RedactedJsonError` source. It reports the failure
category and, for malformed or truncated JSON, the line and column. It never
includes the serde message, which can quote the rejected value:

```rust
use scimera::v2::{decode_unvalidated, error::JsonError, ScimError, User};

let result = decode_unvalidated::<User>(r#"{"active":"rejected"}"#);

assert!(matches!(
    result,
    Err(ScimError::Json(JsonError::Decode { source, .. }))
        if source.to_string() == "invalid JSON data"
));
```

Other diagnostics may still name attributes, schemas, or identifiers from the
input, so apply the adapter's logging policy to them.

## Ownership boundary

| Crate-owned | Adapter-owned |
|---|---|
| Semantic reason types and source chains | Logging and observability policy |
| Exhaustive semantic-to-wire classification | Authentication/authorization responses not produced by crate semantics |
| Standard status and `scimType` validation | HTTP transport and headers |
| Redacted, stable public detail | Correlation IDs and extension-specific fields |

## Related reference

- [Error-model architecture](../architecture/error-model.md)
- [Public API reference](../reference/public-api/README.md)
- [Rustdoc](https://docs.rs/scimera)
- [RFC support](../support-matrix.md)
