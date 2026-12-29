# Resource construction and operation checks

## Context

[Issue #55](https://github.com/salasebas/scimera/issues/55) asks how a handler
can tell which checks ran. Today all three expressions produce a `User`.

```rust
let peer: User = decode_unvalidated(body)?;
let draft = User::builder().build();
let request: User = scim.create(body)?;
```

Only the last call checks a create request. A function taking `User` accepts
all three, even the draft without a `userName`. The following prototypes
describe a future API. Neither crate exports the proposed types yet.

## Options

### Keep checks at each use

```rust
fn insert(scim: &Scim, user: User) -> Result<(), ScimError> {
    scim.validate(&user, ResourceOperation::CreateRequest)?;
    save(user)
}

let user: User = scim.create(body)?;
insert(&scim, user)?;
```

This works with editable DTOs. Each consumer must remember the check, can
select a different registry, and repeats work for a checked request. Removing
`Deserialize` would still leave the builder path open.

### Give each operation its own result

```rust
fn insert(request: Create<User>) -> Result<(), ScimError> {
    save(request.into_inner())
}

let request: Create<User> = scim.create(body)?;
insert(request)?;
```

A handler can now require a checked create request. A decoded `User`, a
builder result, and a `Replace<User>` all fail to type-check at `insert`.
Here `save` stands for the adapter's work, including authorization,
server-assigned fields, uniqueness checks, and atomic persistence.

## Current choice

Choose operation results. Keep `User`, `Group`, and `serde_json::Value` as
editable data behind the sealed `Resource` trait.
Each result owns its input and a cheap clone of the immutable
[`Scim`](../../src/v2/scim.rs) that checked it. Further steps use that
configuration. Two instances of `Scim` have the same Rust type, so a handler
must still select the right tenant before parsing.

| State | How callers obtain it | What it guarantees |
| --- | --- | --- |
| Original input | Retain the bounded byte slice | Exact bytes, including whitespace, number spelling, and repeated names. No syntax guarantee. |
| Decoded data | `decode_unvalidated`, serde, or a DTO builder | Only the shape and local invariants of that representation. A builder can leave required attributes unset. |
| Validated definitions | Finish the configured registry build | All schema and resource type definitions work together in one immutable snapshot. |
| Operation result | `scim.create::<User>(body)?` or `scim.prepare_create(draft)?` | The supplied input passed the engine's checks for this operation and configuration. |

Only the engine can construct an operation result. Give it private fields,
shared access, and a consuming `into_inner`. Omit public constructors,
`Default`, mutable access, and serde implementations. A tolerant check
produces no operation result. A builder that assembles data returns a DTO.
A builder that promises checked definitions must finish with a `Result`.

### Check definitions once

Treat `Schema` and `ResourceType` as drafts, including those read from
discovery. Check nested attributes, names, references, and extension membership
together before publishing the registry. Apply the
[metadata defaults](rfc7643-metadata-profile.md) to the effective definitions.
Preserve the original declarations for inspection. A failed build leaves the
active configuration intact. Only validated definitions feed operations and
discovery. [Issue #58](https://github.com/salasebas/scimera/issues/58)
owns the registry interface and detailed checks.

### Check the complete input before converting it

The adapter bounds bytes before buffering. Apply the configured structural
limits during parsing and traversal, including for programmatic drafts.
Bound definition checks and diagnostic counts under the same configuration.
Direct serde and peer decoding require caller-bounded input. Only the original
bytes support exact replay. A [JSON object in memory](https://docs.rs/serde_json/1.0.157/serde_json/value/enum.Value.html#variant.Object)
cannot retain repeated names.

For wire requests, detect ambiguous names before collecting a map. Preserve
omission, explicit nulls, and unknown members until the operation resolves
them. Keep unfamiliar extension objects available in the generic document
for inspection. A typed peer view can lose fields. Never rebuild a wire
request from that view. Preparing a draft checks only the supplied data.

Resolve schemas and applicable extensions against the selected resource
type. As library policy, fail closed on unresolved extensions and unknown
attributes at the checked write boundary. Apply operation rules before
requiring values or filling defaults. For example, ignore client-supplied
read-only values on create under
[RFC 7644 §3.3](https://www.rfc-editor.org/rfc/rfc7644.html#section-3.3).
Keep server-generated values out of decoding. Validate the resulting document
before converting to the requested representation. Reject a conversion that
would discard accepted data. Drafts must supply write-only values directly,
since response serialization can omit them.

### Editing and returning a resource

```rust
let mut user = request.into_inner();
user.id = Some(id);
user.meta = Some(meta);
let candidate = scim.prepare_storage(user)?;
let stored = commit(candidate)?;
let response = scim.response(stored, &projection)?;
let bytes = serde_json::to_vec(&response)?;
```

Extracting the DTO ends the guarantee. After assigning server fields, check
the full candidate for storage. The adapter takes `ForStorage<User>` at
`commit` and returns the actual stored DTO. Replace needs prior state to check
immutable attributes. Build and check the full response before
projection, which can omit required fields. Apply disclosure rules such as
[`returned: never`](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.2)
before emitting bytes. Only the projected response represents server output.
DTO serialization alone cannot enforce disclosure rules.
[Issue #60](https://github.com/salasebas/scimera/issues/60) owns the lifecycle
steps and their context.

### Errors and diagnostics

Return `Result<_, ScimError>` at each fallible engine boundary. Distinguish
malformed input, limit violations, invalid definitions, and operation errors.
Keep bounded reason codes and safe locations in local diagnostics. Inspection
can report skipped members alongside decoded data. Never include submitted
values in diagnostics or copy them into wire errors. Use the
[error model](../architecture/error-model.md) to distinguish client faults
from invalid server state.

## When to change it

Revisit separate operation types if real adapters always discard them before
the first handoff. A simpler interface must still prevent an unchecked draft
from reaching a consumer that requires checked input.

## Consequences

Changing the return type breaks callers that mutate a create result directly.
They must extract the DTO first. Bulk steps must return the same operation
types as individual requests. The `scim-rs` facade reexports those types.

The design borrows two Rust patterns. [jsonschema 0.33](https://docs.rs/jsonschema/0.33.0/jsonschema/struct.Validator.html)
compiles a reusable validator, but its successful check leaves the original
value in the caller's hands. [rustls 0.23.35](https://docs.rs/rustls/0.23.35/rustls/struct.ConfigBuilder.html)
uses state parameters to restrict which methods are available. Keep that
compile-time distinction only where callers hand off a checked result.
Separate operation names avoid a state parameter on every DTO.

Before shipping, compile a valid create handoff and reject the three invalid
calls above. Run the same body with an unknown `name.middleInitial` through
both targets. Today the [typed path](../../src/v2/resource/typed.rs) drops
it while the generic path reports an error
([#158](https://github.com/salasebas/scimera/issues/158)). Both must report
the same error. Verify that a registered extension survives both paths and
that a write-only attribute never reaches a projected response.
