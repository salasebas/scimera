# HTTP and ETag

> **Purpose and ownership:** the crate supplies feature-gated HTTP-neutral metadata and ETag logic; adapters own frameworks, routing, transport, and persisted versions.

## Scope

ETag values are core protocol helpers. HTTP request-target parsing, content
type and Accept validation, conditional-header decisions, and asynchronous
response metadata require the optional `http` feature. They remain
framework-neutral and do not mount SCIM routes. Exact APIs are documented in
rustdoc on [docs.rs](https://docs.rs/scimera).

```rust
use scimera::v2::ETag;

let etag = ETag::strong("resource-version-42")?;
assert!(!etag.is_weak());
```

With `http` enabled, import request and conditional helpers from the
feature-gated `scimera::v2::http` namespace:

```rust
#[cfg(feature = "http")]
use scimera::v2::http::{ScimHttpRequest, ScimRequestTarget};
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

`ScimHttpRequest::from_parts` receives framework-owned method, path, and query
data and recognizes collection, resource, search, Bulk, discovery, and `/Me`
targets. Resource identifiers remain raw path segments: URL decoding,
normalization, tenant scoping, and subject resolution are adapter-owned so the
protocol layer does not accidentally reinterpret identifier boundaries.

## Related docs

- [010 Errors and error responses](error-handling.md)
- [014 Feature-gated APIs](features.md)
- [HTTP support boundary](../support-matrix.md)

## Runnable quickstart

See [`examples/http_helpers.rs`](../../examples/http_helpers.rs):

```bash
cargo run --example http_helpers --all-features
```

## Main types

| Type | Role | Main construction or parsing entry point |
|---|---|---|
| `ETag` | Strong/weak entity tag | `ETag::parse` |
| `ConditionalRequest` | Parsed precondition metadata | HTTP helper constructors/parsers |
| `ConditionalRequestDecision` | Evaluation result | conditional evaluation |
| `ScimMediaType` | SCIM JSON media type | parser/helper |
| `AsyncResponseMetadata` | HTTP 202 metadata | feature-gated constructor |

## Workflow

1. Parse request metadata at the adapter boundary.
2. Load the adapter's current resource version.
3. Evaluate preconditions with crate helpers.
4. Perform the authorized operation in the adapter.
5. Build framework-specific status, headers, and body.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Malformed ETag/precondition | Structured semantic error with redacted wire detail |
| Unsupported/unacceptable media | 415/406 classification |
| Version mismatch | `invalidVers` where SCIM semantics require it |
| Version creation/storage | Adapter-owned |

## Ownership boundary

| Crate-owned | Adapter-owned |
|---|---|
| ETag parsing and conditional decision logic | Persisted version generation and lookup |
| HTTP-neutral SCIM media metadata | Framework request/response types and routes |
| Optional async response DTOs | Job execution, polling, and delivery |

## Related reference

- [ETag API](../reference/public-api/etag.md) and [HTTP API](../reference/public-api/http.md)
- [Error model](../architecture/error-model.md)
- [Feature guide](features.md)
