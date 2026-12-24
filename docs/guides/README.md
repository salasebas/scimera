# User guides

Use these guides for task-oriented SCIM workflows:

- [Resources](resources.md)
- [Schema validation and extensions](schema-validation-and-extensions.md)
- [Filters](filters.md)
- [PATCH](patch.md)
- [Projection](projection.md)
- [Search, pagination, and sorting](search-pagination-and-sorting.md)
- [Bulk](bulk.md)
- [Error handling](error-handling.md)
- [HTTP and ETag](http-and-etag.md)
- [Security events](security-events.md)
- [Adapter and deployment contract](adapter-and-deployment-contract.md)
- [Compatibility profiles](compatibility-profiles.md)
- [Features](features.md)
- [Migrating to `Scim`](migration.md)

## Required template for new guides

Every guide should use this shape:

```markdown
# Topic

> **Purpose and ownership:** one sentence naming what the crate owns and what
> remains outside it.

## Quickstart

A runnable snippet or a link to a compiled example, with the exact
`cargo run --example NAME [--all-features]` command.

## Main types

| Type | Role | Main construction or parsing entry point |
|---|---|---|

## Workflow

1. Parse or construct.
2. Validate or derive protocol intent.
3. Hand adapter-owned work to the integration.
4. Validate and serialize output.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|

## Ownership boundary

| Crate-owned | Adapter-owned |
|---|---|

## Related reference

Links to architecture, the generated reference, rustdoc, support, and
standards material where relevant.
```
