# Bulk

> **Purpose and ownership:** the crate checks Bulk messages, orders their operations, and builds the response; adapters execute operations and own transaction policy.

## Scope

The bulk domain parses SCIM Bulk messages, resolves `bulkId:` dependencies,
rejects cycles, applies the configured limits, and builds a `BulkResponse`.
Your adapter executes each operation. See the exact rustdoc API on
[docs.rs](https://docs.rs/scimera).

```rust
use scimera::v2::{BulkFailure, BulkStep, BulkSuccess, Scim, User};

let mut bulk = Scim::default().bulk(raw_body)?;
while let Some(step) = bulk.next_step() {
    let outcome = execute(&step);
    step.record(outcome);
}
let response = bulk.finish()?;

fn execute(step: &BulkStep<'_>) -> Result<BulkSuccess, BulkFailure> {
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
- `BulkStep::references` lists the `bulkId` values that the operation uses, and
  `data_mut` lets you replace them.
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
versions must parse as SCIM ETags. The validator accepts `/Users`, `/Groups`,
`/Schemas`, and `/ResourceTypes` paths. It rejects search,
`/ServiceProviderConfig`, and custom resource endpoints ([#103](https://github.com/salasebas/scimera/issues/103)).

Operation-count and payload-byte limit failures are HTTP 413 errors without a
`scimType`; they are not SCIM `tooMany` errors. Diagnostic errors retain the
observed and configured bounds, but wire detail identifies only the configured
Bulk limit kind. Request-validation, duplicate-ID, unknown-reference, and cycle
diagnostics use zero-based operation indices and never expose `bulkId` values.

Outcomes are adapter-owned output. `Bulk::finish` returns a safe HTTP 500 error
without `scimType` when a status does not fit its outcome or when you drop a
step without recording it. The method and `bulkId` of each entry come from the
request. The diagnostic source and zero-based response index remain
available in the Rust error chain, while raw response values remain out of wire
detail.

After `failOnErrors` failures, `next_step` returns `None` and `finish` builds a
response with the operations that ran. Entries follow the execution order, which
can differ from the request order ([#104](https://github.com/salasebas/scimera/issues/104)).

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

## Workflow

1. Parse the raw body with `Scim::bulk`. Cycles are rejected, although the RFC
   requires an attempt to resolve them ([#103](https://github.com/salasebas/scimera/issues/103)).
2. Take each step and authorize it.
3. Replace each `bulkId:` reference with the permanent id after its POST
   succeeds. The crate does not substitute ids.
4. Execute the operation under your transaction policy and record its outcome.
5. Call `finish` and serialize the response.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Operation-count or payload-byte limit | HTTP 413 with no `scimType` |
| Duplicate/unknown `bulkId` or cycle | Redacted request error with zero-based diagnostic index |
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
