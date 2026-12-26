# Bulk

> **Purpose and ownership:** the crate checks Bulk messages, orders their operations, and builds the response; adapters execute operations and own transaction policy.

## Scope

Scimera checks Bulk requests, orders operations, identifies circular references,
and builds a `BulkResponse`.
Your adapter executes each operation. See the exact rustdoc API on
[docs.rs](https://docs.rs/scimera).

```rust
use scimera::v2::{BulkFailure, BulkStep, BulkSuccess, Scim, User};

let mut bulk = Scim::default().bulk(raw_body)?;
while let Some(mut step) = bulk.next_step() {
    let outcome = execute(&mut step);
    step.record(outcome);
}
let response = bulk.finish()?;

fn execute(step: &mut BulkStep<'_>) -> Result<BulkSuccess, BulkFailure> {
    step.resolve_references(|id| lookup_or_reserve_id(id))?;
    let user: User = step.create()?;
    let id = save(user)?;
    Ok(BulkSuccess::created(format!("https://example.com/v2/Users/{id}")))
}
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
- `BulkStep::index` gives the zero-based request position, even after reordering.
- `BulkStep::references` lists distinct POST ids. The subset in
  `deferred_references` needs ids for creates that have yet to run.
- `BulkStep::resolve_references` substitutes the permanent ids your adapter supplies.
- `BulkStep::record` takes a `BulkSuccess` or a `BulkFailure`. `ScimError`
  converts into `BulkFailure`, so `?` fails one operation without ending the
  request.
- `Bulk::finish` builds the response.

## Validation and execution boundary

Bulk validation checks message shape, supported methods and paths, `bulkId:`
references, dependency cycles, the operation-count limit, and `failOnErrors`
response limits. The payload limit counts the bytes that you pass to
`Scim::bulk`. The crate does not authenticate a
batch, authorize individual operations, persist changes, retry work, queue
asynchronous tasks, or provide transaction isolation.

Strict requests require exactly one BulkRequest schema and a non-empty
`Operations` array. Validation enforces unique non-empty `bulkId` values,
collection paths for POST, resource paths for PUT/PATCH/DELETE, data for
POST/PUT/PATCH but not DELETE, and versions only for PUT/PATCH/DELETE. Supplied
versions must parse as SCIM ETags. Both parsers use the resource types in
`scim.registry()`. The endpoint is case-sensitive. Register `Devices` or
`/Devices` to accept POST on `/Devices` and writes on `/Devices/1`.
Discovery, search, and `/Bulk` are reserved. Scimera also rejects `/Me` in
Bulk. This local policy requires a concrete endpoint so the planner can
identify writes to the same resource. The adapter owns authenticated aliases
outside Bulk.

Operation-count and payload-byte limit failures are HTTP 413 errors without a
`scimType`; they are not SCIM `tooMany` errors. Diagnostic errors retain the
observed and configured bounds, but wire detail identifies only the configured
Bulk limit kind. Request and cycle diagnostics use zero-based operation indices.
Public error details omit temporary ids.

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

## Resolve references before execution

The planner takes the earliest ready request index. Writes to one target
keep their relative order. For example, if a Group needs a new User, a
DELETE before that User's POST still runs first. A DELETE that targets a
temporary id waits for earlier operations that reference it. Avoid reusing
that id after the DELETE. A later reference can run before a delayed DELETE.
Your service
must check constraints that depend on stored state. For example, the
planner cannot tell whether a plain string names an existing User that a
later operation deletes.

1. Keep a map of temporary ids to permanent ids for this request only.
2. For each step, check `deferred_references()` and try to reserve those ids.
3. Call `step.resolve_references(|id| ids.get(id).cloned())` before you
   authorize the resolved target or read the data. The method changes the
   path and data together. A missing id leaves both unchanged.
4. Authorize and execute the operation. Use any reserved id for its POST.
   Save each successful POST's mapping. Record the outcome with `step.record`.
5. Call `finish` and serialize the response.

The matcher reads whole JSON string values, resource id segments, URI path
segments in `$ref`, and quoted PATCH filter literals. It ignores prose such
as `about bulkId:foo syntax`. A whole placeholder must name a POST.
For example, `bulkId:user:1` never falls back to `user`. Encode temporary
ids in URI path segments once. When a placeholder fills the entire
`$ref` value, use the literal temporary id, as in `"bulkId:user:1"`.
Supply raw permanent ids. Scimera escapes them
for URI segments and filter strings. Split the resolved path before you
percent-decode its final segment once for the store lookup. For example,
`/Users/x%2Fy` identifies the store key `x/y`.

In the [two-Group example](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7.1),
the first Group defers `ytrewq`. Reserve its id and reuse it for the second
Group. The second Group can now refer to the first by its permanent id.
Use a transaction or equivalent storage guarantees to prevent dangling
links if a later write fails or the error limit stops execution. A recorded
outcome is final. If the store cannot guarantee the link, return `None`
after the failed reservation attempt. Record the resulting 409 as a
`BulkFailure`. Other operations can continue until `failOnErrors` applies.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Operation-count or payload-byte limit | HTTP 413 with no `scimType` |
| Duplicate or unknown `bulkId` | Redacted request error with zero-based diagnostic index |
| Failed reference resolution | HTTP 409 for that step, without `scimType` |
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
