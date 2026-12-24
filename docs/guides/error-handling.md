# Error handling

> **Purpose and ownership:** the crate classifies protocol failures and builds
> safe SCIM error responses; adapters decide how to log, transport, and extend
> those responses.

## Quickstart

```rust
use scimera::v2::{ErrorResponse, Filter, ScimError};

fn parse_for_response(input: &str) -> Result<(), ErrorResponse> {
    Filter::parse(input)
        .map(|_| ())
        .map_err(|error: ScimError| ErrorResponse::from(&error))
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
| `ErrorResponse` | RFC 7644 wire DTO | `ErrorResponse::from(&error)` or `ErrorResponse::new` |
| `ScimStatus` | Validated SCIM status | `ScimStatus::try_from_u16` |
| `ScimType` | Standard SCIM error type | `ScimType::parse` |
| Reason enums | Domain-specific diagnostic context | Import from `scimera::v2::error` |

## Workflow

1. Call a strict crate API and retain its `ScimError`.
2. Inspect a typed reason only when adapter policy needs it; downstream matches
   on non-exhaustive enums include a wildcard.
3. Convert with `ErrorResponse::from(&error)` or
   `error.to_error_response()`.
4. Serialize the wire DTO with its `to_json_*` helper.
5. Log diagnostics separately under the adapter's sensitive-data policy.

## Validation and error behavior

| Boundary | Result |
|---|---|
| Malformed status or `scimType` | `ProtocolError` through `ScimError` |
| Semantic error conversion | Central status, optional `scimType`, and allowlisted public detail |
| Raw adapter-owned outcome | `ErrorResponse::new`, followed by `validate` |
| Internal/output invariant | HTTP 500, no `scimType`, generic public detail |

`public_detail()` is an allowlist. Never copy `Display`, raw filters,
cursors, ETags, Bulk IDs, tokens, header values, serde text, backend messages,
or source-chain diagnostics into a response.

JSON failures carry a `RedactedJsonError` source. It reports the failure
category and, for malformed or truncated JSON, the line and column. It never
includes the serde message, which can quote the rejected value:

```rust
use scimera::v2::{error::JsonError, ScimError, User};

let result = User::from_json_str(r#"{"active":"rejected"}"#);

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
- [Standards traceability](../standards-traceability.md)
