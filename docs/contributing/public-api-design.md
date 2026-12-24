# Public API design rules

> **Normative:** these rules govern new and changed public Rust APIs in `scimera`.

The import surface is `scimera::v2::{...}`. The modules `error`, `http`,
`security_event`, `schema_free`, and `testkit` are public because they name a
boundary. All other modules are private.

## Language

| Term | Meaning |
|---|---|
| **MUST** | Required for review and release. |
| **SHOULD** | Expected unless the change documents a concrete reason. |
| **MAY** | Acceptable when it improves the API without weakening guarantees. |

## Core rules

| Area | Rule |
|---|---|
| Names | Public names MUST use SCIM vocabulary and Rust naming conventions. Do not carry Java or wire casing into Rust identifiers. |
| Protocol version | SCIM 2.0 APIs MUST live under `v2`; a future protocol revision uses a sibling module. |
| Ownership | Inputs SHOULD borrow (`&str`, `&[T]`) when ownership is unnecessary. Builders MAY accept `impl Into<String>`. |
| Failure | Fallible work MUST return `Result<_, ScimError>`; public protocol code MUST NOT panic on untrusted input. |
| Options | Public parameters SHOULD NOT use ambiguous booleans or unexplained `Option` values. Prefer enums, typed options, or named builder methods. |
| Exhaustiveness | Extensible public enums SHOULD be `#[non_exhaustive]`; crate-internal matches SHOULD remain exhaustive. |
| Configuration | An operation that needs schemas or limits MUST be a method on `Scim` or on a value that `Scim` returns. It MUST NOT take them as arguments or use hidden defaults. |
| Input | A public method that reads untrusted input MUST return a checked value. A name that skips a check MUST say so with `unvalidated`, `tolerant`, or `schema_free`. |
| One path | Each item MUST have one public path and each operation one spelling. |
| Limits | Every parser or operation over untrusted, repeatable input MUST apply the limits of its `Scim` or document why the input is already bounded. |
| Security | Validation MUST fail closed. Missing, malformed, unknown, or unauthorized inputs MUST NOT silently become valid. |
| Dependencies | New integrations MUST remain optional and feature-gated. |

## Good and bad shapes

Prefer one call that returns a checked value:

```rust
use scimera::v2::{Scim, ScimError, User};

fn update(scim: &Scim, body: &[u8], user: &mut User) -> Result<(), ScimError> {
    scim.patch(body)?.apply(user)
}
```

Avoid ambiguous flags, string errors, and a value that the caller must remember
to validate:

```rust,ignore
pub fn patch(body: String, strict: bool, limit: Option<usize>) -> Result<PatchRequest, String>;
```

Return a value that keeps its configuration when an operation has several
steps. `Bulk` holds the `Scim` that parsed it, so no step can use other limits:

```rust,ignore
let mut bulk = scim.bulk(body)?;
while let Some(step) = bulk.next_step() {
    let outcome = execute(&step);
    step.record(outcome);
}
let response = bulk.finish()?;
```

Do not force every type to expose identical `new`, `parse`, `validate`,
builder, or JSON methods. The correct shape follows the type category below.

## Requirements by public type category

| Category | MUST expose | SHOULD expose | Must not imply |
|---|---|---|---|
| Syntax parser | A `Scim` method when limits apply; otherwise `FromStr` returning `ScimError` | `FromStr` with the default limits for text written in the program | Backend authorization or resource validation |
| Received message | A `Scim` method that takes `impl AsRef<[u8]>` and returns a checked value | Accessors for what the adapter must authorize | That the caller is authorized |
| Sent message | Public fields and `Serialize` | `to_json_*` | That the peer accepts it |
| Builder | A finalizer with a type-appropriate result; chain methods named for the field or policy | `#[must_use]` on consuming chain methods | That required fields were validated unless the finalizer is fallible and documents it |
| DTO | Public fields when literal wire construction is valuable, otherwise focused accessors | Whole-object equality and serde coverage where useful | Storage, tenancy, uniqueness, or authorization guarantees |
| Fallible operation | `Result<_, ScimError>`, limits and schemas from `Scim` | A convenience method using documented defaults | Panics, partial commits, or arbitrary string errors |
| Tolerant boundary | An unmistakable `tolerant` or `unvalidated` name and a conversion back to the strict type | Preservation of malformed data only when adapters need it | That tolerated input is safe to execute or return |

## Facade and re-export rules

- A public type MUST be exported from `scimera::v2` or from one of the public
  modules, never from both.
- A specialized reason type MUST stay under `scimera::v2::error`.
- A re-export MUST NOT expose a private parser, lexer, or raw representation.
- Feature-gated exports MUST carry the same feature gate as their defining
  module.
- Do not add aliases or parallel names for taste.

The generated [public API reference](../reference/public-api/README.md) records the
current reachable surface. Rustdoc remains the canonical rich documentation.

## Validation, limits, and security

| Concern | Requirement |
|---|---|
| Schema and extension URNs | Unknown, malformed, inapplicable, or duplicated standard extension data MUST fail closed at strict boundaries. |
| Mutability and returned policy | `readOnly`, `writeOnly`, `returned`, and `mutability` rules MUST be enforced at the relevant operation boundary. |
| PATCH | Validated application MUST be atomic and MUST redact rejected values from public errors. |
| Filters and paths | Parsing MUST remain structured and bounded; do not add ad hoc string splitting for protocol syntax. |
| Bulk and search | Counts and payloads MUST use configured limits. Bulk size/count failures retain HTTP 413 without `scimType`. |
| Cursors | Cursor strings are opaque protocol fields; signing, expiry, storage, and authorization continuity remain adapter-owned. |
| Errors | Wire detail MUST be produced from an allowlist, never by copying `Display`, source errors, raw input, tokens, or backend diagnostics. |
| Output | Server-state and response-construction faults MUST classify as safe server errors, not client input errors. |

## Documentation and test requirements

Every new public item MUST have rustdoc describing its role. Fallible APIs MUST
document important error conditions. Feature-gated APIs MUST identify their
feature in module or item docs.

Public behavior changes MUST include focused integration or doc tests. Private
parser and normalization edge cases MAY use colocated unit tests when the
public API cannot reach them cleanly. Tests MUST avoid `unwrap`, `expect`,
and `panic!`; fallible setup SHOULD return
`Result<(), Box<dyn std::error::Error>>` and use `?`.

Examples intended for guides SHOULD live in `examples/` and compile under:

```bash
cargo test --examples --all-features
```

## Checklist for adding or changing a public API

- [ ] The API belongs to a protocol domain and uses SCIM vocabulary.
- [ ] The category in the table above justifies its constructors, parsers,
      builders, validation, and JSON helpers.
- [ ] Ownership is explicit; borrowed inputs and typed identifiers are used
      where practical.
- [ ] Fallible behavior returns `ScimError` and cannot panic on untrusted input.
- [ ] Tolerant and unvalidated boundaries say so in their name.
- [ ] Limits and schemas come from `Scim`.
- [ ] Feature gates and adapter responsibilities are
      explicit.
- [ ] New public enums and matching obligations have an exhaustiveness plan.
- [ ] The `v2` facade re-export decision is deliberate.
- [ ] Rustdoc includes role, errors, feature requirements, and a concise example
      or a link to one.
- [ ] Public behavior has integration/doc coverage; private edge cases have
      unit coverage where useful.
- [ ] `docs/guides/`, the support matrix, and standards traceability are
      updated if the capability or ownership boundary changed.
- [ ] The generated reference was regenerated and checked.
- [ ] Formatting, examples, clippy/tests appropriate to the change, docs, and
      package contents pass.

## Related records

- [Public API boundaries](../architecture/public-api-boundaries.md)
- [Error model](../architecture/error-model.md)
- [Guide template](../guides/README.md)
- [Support matrix](../support-matrix.md)
