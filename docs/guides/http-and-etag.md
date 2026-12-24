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

Pass a path relative to the service root. Strip a prefix such as `/v2` first:
the helper reads `/v2/Users` as a resource named `Users` under `/v2`. The
helper does not decode the query. For an encoded query, split the raw string,
decode each name and value once, and call `ListQuery::from_pairs`. [#105](https://github.com/salasebas/scimera/issues/105)
tracks both limits.

`If-Match` uses strong comparison, as RFC 7232 requires, so a weak tag never
matches. `ETag::weak_sha256` creates weak tags. `ETag::strong` checks only the
syntax of the tag. Use it only when your version changes with every change that
a client can see in a GET response body. If you hash the resource, leave out
`meta.version`, because adding the version changes the hash. Include every
other returned value, also those that you compute, such as `groups`. See [#110](https://github.com/salasebas/scimera/issues/110).

An RFC 9967 `Location`, transaction ID, or job ID is correlation data, not a
bearer credential. Every completion or result-retrieval request independently
establishes authentication (or an explicitly permitted bounded caller
context), tenant, and authorization before lookup or disclosure. Responses and
errors must not reveal whether an unauthorized cross-tenant result exists.

For a state-changing operation, validate the intended state before commit.
After persistence supplies the committed identifier, `meta`, version,
location, and ETag, apply response authorization, projection, returned/writeOnly
rules, and minimization, then validate that exact final resource/message and
header set before serialization. A final-response validation failure does not
roll back already committed state; the adapter must return a safe bounded
failure and truthfully audit the mutation, response-construction, and delivery
states for recovery.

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
| `ConditionalRequestDecision` | Evaluation result | `evaluate_conditional_headers` |
| `ScimHttpRequest` | Classified request target and query | `ScimHttpRequest::from_parts` |
| `ScimAsyncAcceptedResponse` | HTTP 202 metadata | `ScimAsyncAcceptedResponse::new` |

## Workflow

1. Parse request metadata at the adapter boundary.
2. Load the adapter's current resource version.
3. Evaluate preconditions with crate helpers.
4. Perform the authorized operation in the adapter.
5. After a commit, materialize the committed identifier, `meta`, version,
   location, and ETag; authorize, project, and minimize the response; validate
   that exact final resource or message and header set; then serialize and
   transport the framework-specific response.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Malformed ETag/precondition | Structured semantic error with redacted wire detail |
| Unsupported/unacceptable media | 415/406 classification |
| ETag mismatch | `ConditionalRequestDecision::PreconditionFailed` (HTTP 412) |
| Version creation/storage | Adapter-owned |

## Ownership boundary

| Crate-owned | Adapter-owned |
|---|---|
| ETag parsing and conditional decision logic | Persisted version generation and lookup |
| HTTP-neutral SCIM media metadata | Framework request/response types and routes |
| Optional async response DTOs | Job execution and persistence; independently authenticated, tenant-scoped, authorized polling; and delivery |

## Related reference

- [ETag API](../reference/public-api/etag.md) and [HTTP API](../reference/public-api/http.md)
- [Error model](../architecture/error-model.md)
- [Feature guide](features.md)
