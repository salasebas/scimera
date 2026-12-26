# Execute a Bulk request

Run [the in-memory example](../../examples/run_bulk.rs) with
`cargo run --example run_bulk`. The request starts with a PATCH on
`/Users/bulkId:ada`. The POST that creates Ada runs first. The response
lists 201 for the POST, 200 for the PATCH, and 404 for an unrelated DELETE.

## Check the batch before executing it

Bound the body while reading it. Pass the original bytes to `Scim::bulk`
so the payload limit applies before JSON decoding. Exceeding the byte or
operation limit returns 413 without a `scimType`.

Supply the BulkRequest schema and a nonempty `Operations` array.
`Scim::bulk_tolerant` also accepts an omitted `schemas` field.
A malformed operation can [reject the whole batch](../support/rfc7644.md#bulk)
before any step runs. Each step still needs its own resource validation.

- Use the exact case of an endpoint in the registry. Scimera excludes
  discovery, search, and nested Bulk requests. It also excludes `/Me`
  because the planner needs a concrete target to order writes.
- POST to a collection with a unique, nonempty `bulkId`.
  Use a resource path for PUT, PATCH, and DELETE. Supply `data` for all
  methods except DELETE, which forbids it.
  Only PUT, PATCH, and DELETE accept a `version`. Scimera checks ETag
  syntax. Your store checks the version against the current resource.

## Resolve references before execution

Keep a map of temporary IDs to permanent IDs for this batch alone.
For each step from `bulk.next_step()`, use `step.index()` to identify
the original request position, starting at zero.

1. Attempt to resolve each pending create in `step.deferred_references()`
   by reserving its ID. Check the storage guarantees for cycles below.
2. Call `step.resolve_references(|id| ids.get(id).cloned())` before reading
   the operation data. If an earlier POST failed and an ID is missing,
   resolution leaves the path and data unchanged. Record the 409 failure.
3. Authorize the resolved target and attributes. Validate the operation
   data with `step.create()`, `step.replace()`, or `step.patch()` as applicable.
   Check stored references and [commit each write atomically](../adapter-contract.md#commit-and-respond).
4. Reuse any reserved ID for its POST. Save each successful POST's mapping.
   Call `step.record(outcome)` once, including on failure. Keep `?` inside
   the per-step function as in the example so an error reaches `record`.

The planner chooses the earliest ready operation and preserves write order
on one target. A DELETE of a temporary ID waits for earlier references to
that ID. Avoid references after the DELETE. They can run before a delayed
DELETE. The planner cannot infer dependencies from ordinary stored IDs.

## Encode IDs once

Scimera matches whole JSON strings, resource ID segments, URI path segments
in `$ref`, and quoted PATCH filter literals. It leaves prose alone.
`bulkId:user:1` refers to the POST named `user:1`, never `user`.

Use a literal placeholder for a whole `$ref` value. Percent-encode temporary
IDs inside URI segments. Supply raw permanent IDs to the resolver. Scimera
escapes them for URI segments and filter strings. Split the resolved path
before decoding the last segment once. For example, `/Users/x%2Fy` identifies
the store key `x/y`.

## Handle cycles and partial results

In the [two-Group example](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.7.1),
the first Group needs the ID of the second, `ytrewq`. Reserve it before
writing the first Group. A recorded success is final. If your store cannot
prevent dangling links when a later write fails or execution stops, return
`None` for the reservation and record the resulting 409.

When `failOnErrors` stops execution, earlier successes stand. A limit of
zero stops after the first failure. Call `bulk.finish()` after the loop.
It returns the recorded outcomes in execution order. An unrecorded step
or an inconsistent status causes a 500 error without a `scimType`.
