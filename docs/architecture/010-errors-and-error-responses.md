# Errors and Error Responses

## Scope

The error domain represents SCIM errors internally and on the wire. It gives
callers typed HTTP status and `scimType` values without asking them to construct
arbitrary error response JSON. The exact forms are in
[public-api/error.md](public-api/error.md).

```rust
use scim_rs::v2::{ErrorResponse, ScimError, ScimStatus, ScimType};

let response = ErrorResponse::new(
    ScimStatus::BAD_REQUEST,
    Some(ScimType::InvalidValue),
    "userName is required",
);
response.validate()?;

let equivalent = ScimError::invalid_value("userName is required")
    .to_error_response();
```

## Primary entry points

- `ScimError` provides constructors for standard SCIM conditions and exposes
  `status`, `scim_type`, `detail`, and `to_error_response`.
- `ScimStatus::try_from_u16` converts an untrusted status value with protocol
  validation; `as_u16` returns the wire integer.
- `ScimType::parse` and `as_str` map standard SCIM error type strings.
- `ErrorResponse::new` constructs from typed status values;
  `ErrorResponse::try_new` handles an untrusted numeric status. JSON helpers
  and `validate` define the response message boundary.

## Semantics

An `ErrorResponse` must represent an error, not a successful HTTP response.
Validation protects the SCIM error shape, but adapters decide how framework
errors, authentication failures, and internal logs map to a response. Avoid
putting credentials, tokens, tenant details, or otherwise sensitive backend
context in the public `detail` string.

## Related docs

- [006 Patch](006-patch.md)
- [009 Bulk](009-bulk.md)
- [011 HTTP and ETag](011-http-and-etag.md)
- [Error response semantics](../standards-traceability.md)
