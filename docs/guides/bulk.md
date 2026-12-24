# Bulk

> **Purpose and ownership:** the crate validates Bulk messages and dependency plans; adapters execute operations and own transaction policy.

## Scope

The bulk domain parses and validates SCIM Bulk messages, resolves `bulkId:`
dependencies, detects cycles, applies configured limits, and constructs a
bounded `BulkResponse`. Operation execution remains adapter-owned. See the
exact rustdoc API on [docs.rs](https://docs.rs/scimera).

```rust
use scimera::v2::{BulkPlanner, BulkRequest, ScimLimits};

let limits = ScimLimits::default();
let raw_body = r#"{
    "schemas": ["urn:ietf:params:scim:api:messages:2.0:BulkRequest"],
    "Operations": [{
        "method": "POST",
        "bulkId": "ada",
        "path": "/Users",
        "data": {"userName": "ada@example.com"}
    }]
}"#;
let request = BulkRequest::from_json_str_with_limits(raw_body, limits)?;
request.validate_with_limits(limits)?;
let plan = BulkPlanner::new(request)
    .limits(limits)
    .resolve_dependencies()?;
```

## Primary entry points

- `BulkRequest::from_json_str` and `from_json_slice` are strict message
  boundaries and apply `ScimLimits::default()` to payload bytes before
  deserialization. Their `*_with_limits` variants apply caller-supplied limits.
- `from_json_str_tolerant` and `from_json_slice_tolerant` accept a missing
  message schema only through explicitly named tolerant APIs. They apply the
  same default payload bound, while their `*_with_limits` variants apply
  caller-supplied limits.
- `from_json_value` and `from_json_value_tolerant` cannot measure the original
  encoded body and therefore do not apply a payload-byte limit.
- `validate_with_limits` checks protocol invariants and the operation-count
  limit. It cannot measure the original transport body.
- `BulkPlanner` resolves dependency order and exposes `BulkPlan`, dependencies,
  and `failOnErrors` behavior. When an adapter has already parsed a request,
  pass the measured raw body length with `payload_size_bytes` before planning to
  enforce the payload-byte limit.
- `build_response` and `try_build_response` turn adapter-produced operation
  responses into `BulkResponse` while respecting the plan.

## Validation and execution boundary

Bulk validation checks message shape, supported methods and paths, `bulkId:`
references, dependency cycles, the operation-count limit, and `failOnErrors`
response limits. Payload bytes are enforced by limits-aware raw string or slice
parsers, or by supplying an externally measured body length to `BulkPlanner`.
`from_json_value` cannot know transport bytes. The crate does not authenticate a
batch, authorize individual operations, persist changes, retry work, queue
asynchronous tasks, or provide transaction isolation. Adapters execute planned
operations and retain the resulting per-operation responses.

Strict requests require exactly one BulkRequest schema and a non-empty
`Operations` array. Validation enforces unique non-empty `bulkId` values,
collection paths for POST, resource paths for PUT/PATCH/DELETE, data for
POST/PUT/PATCH but not DELETE, and versions only for PUT/PATCH/DELETE. Supplied
versions must parse as SCIM ETags. The validator accepts `/Users`, `/Groups`,
`/Schemas`, and `/ResourceTypes` paths. It rejects search,
`/ServiceProviderConfig`, and custom resource endpoints ([#103](https://github.com/salasebas/scimera/issues/103)).

Operation-count and payload-byte limit failures are HTTP 413 errors without a
`scimType`; they are not SCIM `tooMany` errors. Diagnostic errors retain the
observed and configured bounds, but wire detail identifies only the configured
Bulk limit kind. Request-validation, duplicate-ID, unknown-reference, and cycle
diagnostics use zero-based operation indices and never expose `bulkId` values.

Bulk responses are adapter-owned output. Malformed response methods, statuses,
versions, response counts, or response ordering map to a safe HTTP 500 response
without `scimType`. The diagnostic source and zero-based response index remain
available in the Rust error chain, while raw response values remain out of wire
detail.

`BulkPlan::should_stop_after_errors` lets an adapter enforce `failOnErrors`
during execution. Supply responses in plan order, which can differ from request
order. Response construction keeps results through the operation that reaches
the cutoff and drops later ones ([#104](https://github.com/salasebas/scimera/issues/104)). Prefer the fallible
`try_*` helpers for adapter-produced statuses so malformed values cannot bypass
failure counting; the older infallible helpers conservatively count malformed
statuses as failures.

## Related docs

- [004 Schema, validation, extensions, and service provider config](../guides/schema-validation-and-extensions.md)
- [010 Errors and error responses](error-handling.md)

## Runnable quickstart

See [`examples/plan_bulk.rs`](../../examples/plan_bulk.rs):

```bash
cargo run --example plan_bulk
```

## Main types

| Type | Role | Main construction or parsing entry point |
|---|---|---|
| `BulkRequest` | Strict/tolerant BulkRequest message | `BulkRequest::from_json_*` |
| `BulkPlanner` | Limits and dependency planning | `BulkPlanner::new(...).resolve_dependencies()` |
| `BulkPlan` | Ordered operations/dependencies | planner result |
| `BulkOperationResponse` | Adapter-produced operation result | DTO literal plus `validate` |
| `BulkResponse` | Bounded ordered response | `try_build_response` |

## Workflow

1. Parse raw bytes/string with limits so payload size is measurable.
2. Order operations by `bulkId:` dependency. Cycles are rejected, although the RFC
   requires an attempt to resolve them ([#103](https://github.com/salasebas/scimera/issues/103)).
3. Execute operations in plan order under adapter authorization/transaction policy.
   Replace each `bulkId:` reference with the permanent id after its POST succeeds.
   The crate does not substitute ids.
4. Apply `failOnErrors` using fallible helpers.
5. Build and validate the ordered BulkResponse.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Operation-count or payload-byte limit | HTTP 413 with no `scimType` |
| Duplicate/unknown `bulkId` or cycle | Redacted request error with zero-based diagnostic index |
| Malformed adapter status/order/count | Safe HTTP 500 with no `scimType` |
| Partial execution/rollback policy | Adapter-owned |

## Ownership boundary

| Crate-owned | Adapter-owned |
|---|---|
| Message validation, dependency graph, limits | Per-operation authn/authz and execution |
| `failOnErrors` response cutoff | Transactions, retries, queues, and persistence |
| Response order/count/status validation | Backend error mapping and audit policy |

## Related reference

- [Bulk API](../reference/public-api/bulk.md)
- [Error model](../architecture/error-model.md)
- [Support matrix](../support-matrix.md)
