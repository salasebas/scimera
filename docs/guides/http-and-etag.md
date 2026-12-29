# HTTP and ETag

> **Purpose and ownership:** the crate supplies feature-gated HTTP-neutral metadata and ETag logic; adapters own frameworks, routing, transport, and persisted versions.

## Scope

ETag values are core protocol helpers. HTTP request-target parsing, content
type validation, response negotiation, conditional-header decisions, and asynchronous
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
use scimera::v2::http::{ConditionalHeaders, ScimHttpMethod, ScimRequestTarget};
```

## Primary entry points

- `ETag::parse`, `strong`, `weak`, and `weak_sha256` construct or parse SCIM
  version values. `ETagStrength` records weak versus strong semantics.
- `Scim::http_request` classifies a request target, then decodes and parses its
  query with your limits.
- `validate_request_content_type` and `negotiate_scim_media_type` enforce SCIM
  media-type rules.
- `ConditionalHeaders::evaluate` produces a typed
  `ConditionalRequestDecision`; `ScimAsyncPreference` and
  `ScimAsyncAcceptedResponse` model optional asynchronous metadata.

## Boundary and semantics

ETags describe versions; storage chooses the version source and applies the
conditional decision atomically with writes. HTTP helpers parse and validate
headers and request targets, but adapters own route mounting, body extraction,
authentication, authorization, response serialization, and status selection.

## Media types

Bound the headers and body in your adapter. Pass `BodyPresence::Absent` for
a bodyless request, including GET and DELETE. The helper ignores
`Content-Type` in that case. For any request with a body, pass
`BodyPresence::Present` and the single header value. Reject repeated
`Content-Type` fields in the adapter.

Scimera accepts `application/scim+json` and `application/json` for compatibility.
It treats an absent request header as SCIM JSON. These are input policies.
[RFC 7644 §3.8](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.8)
names the two types for `Accept`. Both input types require the same SCIM
validation and UTF-8. The charset can be quoted. Other charsets, parameters,
and media types return 415. Cookie-authenticated services must enforce
their own CSRF checks even when the header is absent.

Combine repeated `Accept` fields with commas. Before a write, call
`negotiate_scim_media_type` and handle any error. Use the returned value as
the response `Content-Type` and include `Accept` in `Vary`.

An absent `Accept` selects `application/scim+json`. An empty list or a refusal
of both types returns 406. For each type, an exact match overrides
`application/*`, which overrides `*/*`. A matching UTF-8 parameter before
`q` makes a range more specific. Other media parameters before `q` prevent
that range from matching. Scimera rejects repeated `q` parameters in one
range with 400 to avoid ambiguous weights. Among equally specific matches, the
highest weight wins. Equal positive weights across types favor SCIM JSON.
For example, `application/scim+json;q=0, */*` selects `application/json`.

## Request targets and response metadata

`Scim::http_request` receives framework-owned method, path, and query
data and recognizes root, collection, resource, search, Bulk, discovery, and
`/Me` targets. Resource identifiers remain raw path segments: URL decoding,
normalization, tenant scoping, and subject resolution are adapter-owned so the
protocol layer does not accidentally reinterpret identifier boundaries.

Pass a path relative to the service root. Strip a prefix such as `/v2` first.
The helper returns 404 for a path that it does not recognize, such as
`/Users/1/x`, or whose endpoint is not in the registry, such as `/v2/Users`.
Register a custom resource type to receive its requests as
`ScimResourceEndpoint::Custom`. Return 404 yourself for any target that you do
not serve, custom targets included. For `/Me`, RFC 7644 §3.11 recommends 501.

Pass the raw query string. The helper splits it, then decodes each name and
value once. An invalid escape or invalid UTF-8 returns 400. `+` becomes a space,
because common HTTP clients encode a space that way. A client that means a plus
must send `%2B`. To keep a raw `+`, decode the pairs yourself and call
`Scim::query` or `Scim::projection`.

A GET on the root or a collection fills `list_query`. A request that returns one
resource, including `/Me`, fills `projection`.

## Check a resource version

After authorization, return 404 first if the operation requires an existing
resource and it is missing. For operations that can create a resource, pass
`CurrentResource::Missing` when none exists. Otherwise pass
`CurrentResource::Untagged` or `CurrentResource::Tagged(&etag)`.

A standalone `*` matches either existing state. A quoted `"*"` is a tag.
Commas inside quotes belong to the tag. Scimera rejects a wildcard in a list
with 400 to prevent a malformed condition from authorizing a write.
It validates both headers before it evaluates `If-Match` and then
`If-None-Match`. The latter always compares opaque values regardless of strength.

By default, `If-Match` requires two identical strong tags under
[RFC 7232 §3.1](https://www.rfc-editor.org/rfc/rfc7232#section-3.1).
For clients that send weak tags as in
[RFC 7644 §3.14](https://www.rfc-editor.org/rfc/rfc7644#section-3.14),
`evaluate_with_policy(method, current, IfMatchPolicy::AllowIdenticalWeak)`
also accepts two identical weak tags. This departs from HTTP strong comparison.
Use it only if your store changes the tag on every revision you need to
protect. Reusing a weak tag can let a stale write overwrite a newer revision.

`ETag::weak_sha256` produces a weak tag. Exclude `meta.version` from the
hash so assigning the result does not change the next hash. Include computed
values such as `groups`. Use `ETag::strong` only if the version changes with
every visible change to the GET representation. It checks syntax alone.

## Commit and respond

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
| `ConditionalRequestDecision` | Evaluation result | `ConditionalHeaders::evaluate` |
| `ScimHttpRequest` | Classified request target and query | `Scim::http_request` |
| `ScimAsyncAcceptedResponse` | HTTP 202 metadata | `ScimAsyncAcceptedResponse::new` |

## Workflow

1. Parse request metadata at the adapter boundary.
2. Authorize the operation and load the resource.
3. Return 404 if the operation requires a resource that is missing.
4. Evaluate preconditions and apply any allowed write atomically.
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
