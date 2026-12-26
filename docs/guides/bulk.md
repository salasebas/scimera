# Bulk

> **Purpose and ownership:** the crate checks Bulk messages, orders their operations, and builds the response; adapters execute operations and own transaction policy.

## Execute a Bulk request

Scimera validates the batch and plans each step. Your adapter executes it.
Use one id map per request. After each successful POST, store the permanent
id under its `bulkId`. Before you authorize and execute a dependent operation,
replace its references. The [runnable example](../../examples/run_bulk.rs)
uses this pattern for a PATCH that precedes its POST.

```rust
let mut bulk = scim.bulk(raw_body)?;
while let Some(mut step) = bulk.next_step() {
    let outcome = step.resolve_references(|id| created.get(id).map(String::as_str))
        .map_err(BulkFailure::from)
        .and_then(|()| execute(&step, &mut created));
    step.record(outcome);
}
let response = bulk.finish()?;
```

## Primary entry points

- `Scim::bulk` checks the payload size before it decodes the body, then checks
  the message and orders its operations.
- `Scim::bulk_tolerant` also accepts a body without `schemas`. Every other rule
  still applies.
- `Bulk::next_step` returns operations in dependency order and stops when
  `failOnErrors` is reached.
- `BulkStep::create`, `replace`, and `patch` read the operation data with the
  same checks as the `Scim` methods of the same name.
- `BulkStep::references` lists the `bulkId` values that the operation uses, and
  `index` identifies the operation in the original request.
- `BulkStep::record` takes a `BulkSuccess` or a `BulkFailure`. `ScimError`
  converts into `BulkFailure`, so `?` fails one operation without ending the
  request.
- `Bulk::finish` builds the response.

## Validation and execution boundary

Bulk validation checks message shape, supported methods and paths, `bulkId:`
references, the operation-count limit, and `failOnErrors`
response limits. The payload limit counts the bytes that you pass to
`Scim::bulk`. The crate does not authenticate a
batch, authorize individual operations, persist changes, retry work, queue
asynchronous tasks, or provide transaction isolation.

Strict requests require exactly one BulkRequest schema and a non-empty
`Operations` array. Validation enforces unique non-empty `bulkId` values,
collection paths for POST, resource paths for PUT/PATCH/DELETE, data for
POST/PUT/PATCH but not DELETE, and versions only for PUT/PATCH/DELETE. Supplied
versions must parse as SCIM ETags. Both parsers use the resource type endpoints
in your registry. Discovery, search, nested Bulk, and unknown routes fail.
The bare [`/Me` alias](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.11)
works with all four methods. Your adapter must resolve and authorize the
subject and return the permanent location. If you do not support the alias,
the RFC recommends a 501 response for that operation.

Operation-count and payload-byte limit failures are HTTP 413 errors without a
`scimType`; they are not SCIM `tooMany` errors. Diagnostic errors retain the
observed and configured bounds, but wire detail identifies only the configured
Bulk limit kind. Request errors identify duplicate or unknown ids by request
index. A cycle passes validation. Failed resolution reports the affected
indices without exposing the ids.

Outcomes are adapter-owned output. `Bulk::finish` returns a safe HTTP 500 error
without `scimType` when a status does not fit its outcome or when you drop a
step without recording it. The method and `bulkId` of each entry come from the
request. The diagnostic source and zero-based response index remain
available in the Rust error chain, while raw response values remain out of wire
detail.

After `failOnErrors` failures, `next_step` returns `None` and `finish` builds a
response with the operations that ran. Entries follow the execution order, which
can differ from the request order.

## Related docs

- [004 Schema, validation, extensions, and service provider config](../guides/schema-validation-and-extensions.md)
- [010 Errors and error responses](error-handling.md)

## Runnable quickstart

See [`examples/run_bulk.rs`](../../examples/run_bulk.rs):

```bash
cargo run --example run_bulk
```

## Main types

| Type | Role | Main construction or parsing entry point |
|---|---|---|
| `Bulk` | Checked request in execution order | `Scim::bulk` |
| `BulkStep` | One operation to execute | `Bulk::next_step` |
| `BulkSuccess`, `BulkFailure` | Outcome of one operation | `BulkSuccess::created`, `ok`, `no_content`; `ScimError::into` |
| `BulkResponse` | Ordered response | `Bulk::finish` |
| `BulkRequest` | Message for a client to send | struct literal, `to_json_*` |

## Resolve references

`next_step` chooses the earliest ready operation. A cycle takes the position
of its last member so later creates cannot jump ahead of intervening deletes. Writes to the same resource
path keep their relative order. The planner cannot infer aliases or storage
constraints such as uniqueness across paths. Check these in your adapter.

`resolve_references` uses the same matcher as the planner. It recognizes a
whole JSON string, a resource id segment, a URI path segment in a `$ref` field,
or a quoted literal in a PATCH operation path. A PATCH path that targets
`manager.$ref` directly is outside the supported path grammar. It also checks extension data.
For example, `bulkId:user:1` names the POST with id `user:1`. The display name
`about bulkId:foo syntax` stays unchanged. Declared ids can contain spaces.
An undeclared suffix that is empty or contains whitespace stays literal.
Other unknown placeholders such as `bulkId:missing` fail validation.
Supply raw ids. Decode URI segments
once when routing the resolved path. Never use a failed POST's id.

## Resolve a cycle

The provider [must attempt resolution](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7.1).
The planner waits for external dependencies, then returns cycle members
together in request order. On the first step, inspect `step.cycle()` to get
each request index and operation. Authorize the group before reserving ids.
`step.deferred_references()` names the ids that this step needs from itself
or later members.

For two groups A and B that refer to each other, reserve both ids before
creating A. Resolve A's reference to B with the reserved id, then resolve
B's reference to A. If your store assigns ids on insert, stage the resources
privately and complete the links before publishing them. The adapter owns
the transaction. Record final outcomes only. The session cannot undo a
recorded success.

If the attempt fails, discard provisional writes. A lookup that returns
`None` leaves the operation unchanged. Record the error with
`step.record(Err(error.into()))` to report 409 and count it toward
`failOnErrors`. Independent operations can still run.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Operation-count or payload-byte limit | HTTP 413 with no `scimType` |
| Duplicate or unknown `bulkId` | Redacted request error with zero-based diagnostic index |
| Missing permanent id after a resolution attempt | HTTP 409 for that operation |
| Contradictory status or unrecorded step | Safe HTTP 500 with no `scimType` |
| Partial execution/rollback policy | Adapter-owned |

## Ownership boundary

| Crate-owned | Adapter-owned |
|---|---|
| Message validation, dependency graph, limits | Per-operation authn/authz and execution |
| `failOnErrors` response cutoff | Transactions, retries, queues, and persistence |
| Response order and status validation | Backend error mapping and audit policy |

## Related reference

- [Bulk API](../reference/public-api/bulk.md)
- [Error model](../architecture/error-model.md)
- [Support matrix](../support-matrix.md)
