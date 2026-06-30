# Bulk Semantics

The Bulk planner parses standard BulkRequest operations, discovers `bulkId:`
references in paths and operation data, orders operations by dependency, and
rejects cycles or references to unknown `bulkId` values. It does not execute
storage operations.

Payload-size enforcement is transport-neutral. Callers with a raw request body
can parse with `BulkRequest::from_json_slice_with_limits`, and callers that have
already parsed a `BulkRequest` can pass an externally measured body length to
`BulkPlanner::payload_size_bytes`. Both paths use `ScimLimits` and return a
SCIM `tooMany` error when `max_bulk_payload_size` is exceeded.

`BulkRequest::validate` and `validate_with_limits` provide strict message
validation for exactly one BulkRequest schema URN, non-empty `Operations`,
operation count limits, unique non-empty `bulkId` values, method-specific
operation paths, required `bulkId` on POST, required `data` on POST/PUT/PATCH,
no `data` on DELETE, and `version` only on PUT/PATCH/DELETE. When `version` is
present on PUT/PATCH/DELETE, it must parse as a SCIM ETag. This lets adapters
enforce SCIM message shape without tying the core crate to a router or request
type. `BulkPlanner::resolve_dependencies` runs the same request validation
before dependency analysis.

Bulk operation paths are restricted to standard SCIM resource endpoints. POST
targets a collection such as `/Users`, while PUT, PATCH, and DELETE target a
specific resource such as `/Users/{id}`. Paths outside the standard resource
endpoint allowlist, paths with empty segments, and search/discovery singleton
targets are rejected before planning.

`BulkPlan` exposes the request `failOnErrors` limit and
`should_stop_after_errors` for callers that execute operations one by one.
`build_response` also applies the same limit to caller-provided operation
responses, keeping responses up to and including the response that reached the
limit. Status codes `>= 400` count as failed operations.

When operation responses come from external adapter code, prefer
`try_should_stop_after_errors` and `try_build_response`. These fallible helpers
validate each operation response status string before classifying failures.
Malformed status strings are invalid protocol data and cannot bypass
`failOnErrors`. The older infallible helpers remain compatibility APIs; they
count malformed statuses as failures instead of successes.

`BulkResponse::validate` checks that the response carries exactly one
BulkResponse schema URN and that each operation response has a non-empty method
and a string HTTP status code. Optional operation response `version` values
must also parse as SCIM ETags.
