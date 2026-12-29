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
required values, and a path for each remove. `Patch::apply` rejects any operation
that clears a required attribute or sub-attribute with `mutability`. This includes
removing the last record in a required list. Use replace to change a required
value. A remove followed by an add fails at the remove and rolls back the request.
The final check tolerates a required top-level attribute that was already absent
and that the request leaves untouched.

`Patch::apply` requires registered resource schemas and paths.
Filtered paths need a multi-valued attribute. Extension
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

In a list of simple values, `value` names the item itself. For example,
`tags[value eq "a"]` selects the matching strings. A remove deletes them, and an
add or a replace changes each one to the value you send. RFC 7644 §3.5.2.2 lets
a filter compare a "value" of any multi-valued attribute, but §3.5.2 describes
such paths only for complex ones. Scimera accepts both. It rejects
`tags eq "a"`, the syntax that held
[erratum 7122](https://www.rfc-editor.org/errata/eid7122) proposes.

Adding a value to an absent multi-valued attribute wraps it in an array;
pathless adds append to existing multi-valued values. An add skips a value that
the attribute already contains, so repeating it changes nothing:

| Attribute | Same value when |
|---|---|
| Group `members` | `value` is equal, with case. `display`, `$ref`, and `type` do not count |
| Objects with a `value` | every assigned field except `display` and `primary` is equal |
| Other objects | every assigned field except `primary` is equal |
| Strings | the text is equal, following `caseExact`. Only ASCII letters ignore case |

A skipped value does not edit the stored one. To edit it, use a filtered path
such as `emails[value eq "a@example.com"].display`. The sub-attributes of a group
member are `immutable`: a filtered path can set a missing `display` once. To
change it, remove the member and add it again.

A value with `primary: true` becomes the only primary, also when the attribute
already contains it. An operation that marks two values as primary returns
`invalidValue`.

### What replace changes

| Target | Result |
|---|---|
| Complex attribute, such as `name` | Changes the sub-attributes you send and keeps the rest |
| Extension object, by pathless value or by a `path` that is its registered URN | Changes the attributes you send and keeps the rest |
| List without a filter, such as `members` | Discards every stored item and stores the new ones |
| Records that a filter selects, such as `emails[type eq "work"]` | Changes the sub-attributes you send in every match and keeps the rest |
| Attribute without a value | Same result as `add` |

A `path` that is an extension URN needs a last segment that is a valid attribute
name, such as `User`. For a URN that ends in `2.0`, use the pathless form.

An empty extension object is stored when the resource has none. An add or a
replace that names an extension of another resource type fails with
`invalidPath`, for example the Enterprise User extension on a Group.

RFC 7644 does not say whether a filtered replace keeps the sub-attributes you
omit. Scimera keeps them, so send `null` for each one you want to clear.

### Clear a value with null

RFC 7643 treats `null`, an empty list, and an absent attribute as the same
state. A `null` in an add or a replace removes the key, also inside a complex
value. With a filter and no sub-attribute, it removes the matching records. A
`null` for a whole extension also removes its URN from `schemas`. A replace with
`[]` clears a list, and an add with `[]` to a list keeps its items. An operation
without `value` still fails with `invalidValue`.

### Protected values

- An `immutable` attribute accepts its first value and a repeat of the same
  value. Any other change fails with `mutability`.
- A `readOnly` value in the request always fails with `mutability`, even when it
  equals the stored value. One that you omit stays as it was.
- Clearing a complex attribute or extension with `null` fails with `mutability` when it
  holds an `immutable` or `readOnly` value. For example, you cannot clear a
  `manager` with a stored `displayName`. Values inside list items do not count,
  because a client may clear the list itself. A remove checks the named attribute
  and its parents, not its children, so removing `manager` can also delete its
  stored `displayName`.

### Result and errors

Application is atomic. If any operation, schema check, or final validation
fails, the original JSON remains unchanged. Typed User and Group application
also assigns the typed value only after JSON application and typed
deserialization both succeed. A typed `User` keeps its `password` unless an
operation changes it. Serialized output omits it. `ResourceOperation::PatchResult`
checks the resource that you store and accepts the password. Hash the password
before you persist it: RFC 7643 §9.2 forbids storing it in cleartext.
`ResourceOperation::Response` checks the one that you return and rejects it.

A remove without `path` returns `noTarget`. An empty, malformed, or unknown path
returns `invalidPath`. If a remove filter selects no records, the next operation
runs. For an absent list, `Patch::apply` first checks that the schema places
the list at that path. Qualify extension paths with the schema URN.
`schema_free::apply_patch` returns `noTarget` for an absent list.
A filtered add or replace with no match
returns `noTarget`. Invalid filter content returns `invalidFilter`.

A path cannot enter a list without a filter. `Patch::apply` returns
`invalidPath` for `emails.type`, or `mutability` when the sub-attribute is
protected. Use `emails[type eq "work"].value` or replace the whole list.
`schema_free::apply_patch` has no schema to check, so a path that does not fit
the stored data returns `noTarget`.

An operation that cannot read stored data because it contradicts the schema
returns HTTP 500 without a `scimType`, for example an unknown schema or a string
in place of a list. If an earlier operation of the request wrote the bad value,
the request fails with `invalidValue`. Public
details omit rejected values.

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
| Remove filter selects no records | Success without changes |
| Missing target in other cases | `noTarget` |
| Malformed/unknown path or filter | `invalidPath` / `invalidFilter` |
| `readOnly` write, change to an `immutable` value, or clearing a required attribute | `mutability` |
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
