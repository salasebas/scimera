# Bulk

## Scope

The bulk domain parses and validates SCIM Bulk messages, resolves `bulkId:`
dependencies, detects cycles, applies configured limits, and constructs a
bounded `BulkResponse`. Operation execution remains adapter-owned. See the
[generated bulk reference](public-api/bulk.md).

```rust
use scim_rs::v2::{BulkPlanner, BulkRequest, ScimLimits};

let limits = ScimLimits::default();
let raw_body = r#"{
    "schemas": ["urn:ietf:params:scim:api:messages:2.0:BulkRequest"],
    "Operations": [{
        "method": "POST",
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

- `BulkRequest::from_json_*` is the strict message boundary and requires the
  Bulk request schema. `from_json_str_with_limits` and
  `from_json_slice_with_limits` enforce payload bytes before deserialization.
- `from_json_*_tolerant` accepts a missing message schema only through an
  explicitly named tolerant API; its limits-aware string and slice helpers
  enforce the same payload-byte boundary.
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

## Related docs

- [004 Schema, validation, extensions, and service provider config](004-schema-validation-extensions-and-service-provider-config.md)
- [010 Errors and error responses](010-errors-and-error-responses.md)
- [Bulk semantics](../bulk-semantics.md)
