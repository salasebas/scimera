# Patch

> **Purpose and ownership:** the crate validates and atomically applies PATCH operations to supplied resources; adapters own authorization, transactions, and persistence.

## Scope

The patch domain represents SCIM PATCH requests, parses SCIM patch paths, and
applies operations to JSON, User, and Group values. Exact APIs are documented
in rustdoc on [docs.rs](https://docs.rs/scimera); this document describes the
protocol workflow.

```rust
use scimera::v2::{Scim, User};

let patch = Scim::default().patch(
    r#"{
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
        "Operations": [{"op": "replace", "path": "displayName", "value": "Ada"}]
    }"#,
)?;
let mut user = User::builder().user_name("ada@example.com").build();
patch.apply(&mut user)?;
```

## Primary entry points

- `Scim::patch` parses and checks a PatchOp message. The body has no byte limit
  here, so bound it in the transport.
- `Patch::operations` returns the operations, to authorize them.
- `Patch::apply` changes a `User`, a `Group`, or a JSON value with the schemas
  of the `Scim` that parsed the message.
- `schema_free::apply_patch` applies the same message to JSON that no
  registered schema describes.

## Validation and semantics

`Patch::apply` enforces mutability, schema paths, extension applicability, and
attribute metadata from the registry of its `Scim`.
`ScimLimits::max_patch_operations` bounds the number of operations, and the
filter limits also bound the filters inside paths.

`PatchPath` permits a top-level attribute or one sub-attribute. A filtered
multi-valued path may have one suffix sub-attribute, and its quote-aware bracket
parser uses the restricted `valFilter` grammar: relative comparisons,
presence, boolean operators, `not (...)`, and parentheses. Nested value paths
and schema-qualified paths inside the brackets are rejected.

A message requires exactly the PatchOp schema, a non-empty `Operations` array,
required values, and a path for each remove. The final check on the resource
runs in tolerant mode, so removing a required attribute succeeds.

`Patch::apply` requires registered resource schemas and paths.
Filtered paths are checked against multi-valued complex metadata, extension
paths and pathless extension objects may add the registered extension URN, and
pathless writes update registered extension attributes without replacing the
whole container. Attempts to mutate read-only protocol attributes such as
`id`, `meta`, or `groups` are rejected, including pathless object merges and
schema-qualified core paths.

An add may append to `schemas` the URN of an extension that the registry allows
for the resource. The same message must also write the extension data. Removing
or replacing `schemas` returns `mutability`. This is library policy: the RFC
does not require a server to accept every change.

`schema_free::apply_patch` cannot tell an extension from a custom core schema.
It rejects `schemas` changes and extension writes, and accepts core names such as
`urn:ietf:params:scim:schemas:core:2.0:User:title`. Register the schema and use
`Patch::apply` to write extension attributes.

Adding a value to an absent multi-valued attribute wraps it in an array;
pathless adds append to existing multi-valued values. An add skips a value that
the attribute already contains, so repeating it changes nothing:

| Attribute | Same value when |
|---|---|
| Group `members` | `value` is equal, with case. `display`, `$ref`, and `type` do not count |
| Objects with a `value` | every assigned field except `display` and `primary` is equal |
| Other objects | every assigned field except `primary` is equal |
| Strings | the text is equal, following `caseExact`. Only ASCII letters ignore case |

A skipped value does not edit the stored one. To change the `display` of a
member, use a filtered path such as `members[value eq "id"].display`.

A value with `primary: true` becomes the only primary, also when the attribute
already contains it. An operation that marks two values as primary returns
`invalidValue`. Replacing a complex value removes the members you omit, although
the RFC keeps them.

Application is atomic. If any operation, schema check, or final validation
fails, the original JSON remains unchanged. Typed User and Group application
also assigns the typed value only after JSON application and typed
deserialization both succeed. A typed `User` keeps its `password` unless an
operation changes it. Serialized output omits it. `ResourceOperation::PatchResult`
checks the resource that you store and accepts the password. Hash the password
before you persist it: RFC 7643 §9.2 forbids storing it in cleartext.
`ResourceOperation::Response` checks the one that you return and rejects it.

Error classifications remain safe and specific: absent targets use
`noTarget`, including a filtered add with no match. Malformed or unknown paths
use `invalidPath`, immutable writes use `mutability`, and invalid filter content uses `invalidFilter`. An unknown schema on
the stored resource is a server fault: HTTP 500 without a `scimType`. A remove
without `path` returns `invalidPath`. The RFC requires `noTarget`. Public details do not expose rejected values.

Patch application transforms a provided value; it does not create a storage
transaction, enforce authorization, or resolve references in a datastore.
Adapters should apply authorization before mutation and retain their own
transaction and concurrency controls around the resulting resource.

## Related docs

- [003 Resource models](../guides/resources.md)
- [004 Schema, validation, extensions, and service provider config](../guides/schema-validation-and-extensions.md)

## Runnable quickstart

See [`examples/apply_patch.rs`](../../examples/apply_patch.rs):

```bash
cargo run --example apply_patch
```

## Main types

| Type | Role | Main construction or parsing entry point |
|---|---|---|
| `Patch` | Checked message, bound to its `Scim` | `Scim::patch` |
| `PatchOperation` | Add, remove, or replace operation | `Patch::operations` |
| `PatchPath` | Structured PATCH path | `str::parse` |
| `PatchRequest` | Message for a client to send | struct literal, `to_json_*` |

## Workflow

1. Parse the body with `Scim::patch`.
2. Authorize the resource and the attributes in `Patch::operations`.
3. Load the resource and call `Patch::apply`.
4. Persist the result inside the adapter's transaction boundary.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Missing target | `noTarget` |
| Malformed/unknown path or filter | `invalidPath` / `invalidFilter` |
| `readOnly` or otherwise immutable write | `mutability` |
| Too many operations | Bounded `tooMany` error |
| Any operation/final validation failure | Original value remains unchanged; public detail omits rejected values |

## Ownership boundary

| Crate-owned | Adapter-owned |
|---|---|
| PatchOp/path parsing and validation | Resource and attribute authorization |
| Schema-aware, atomic in-memory application | Storage transaction, concurrency, and persistence |
| Primary normalization and safe error classification | Reference resolution, `meta.lastModified`, and audit policy |

## Related reference

- [PATCH API](../reference/public-api/patch.md)
- [Error model](../architecture/error-model.md)
- [PATCH reference fixtures](../../fixtures/reference/scim_v2/patch_operations/README.md)
