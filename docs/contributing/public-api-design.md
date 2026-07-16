# Public API design rules

> **Normative:** these rules govern new and changed public Rust APIs in `scim-rs`.

The canonical import surface is `scim_rs::v2::{...}`. Public domain modules
remain available when they make a call site clearer, but implementation
modules are private by default.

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
| JSON | Structured boundary helpers MUST use explicit `from_json_*` and `to_json_*` names. Deserialization alone MUST NOT imply schema validation. |
| Limits | Every parser or operation over untrusted, repeatable input MUST apply `ScimLimits` or document why the input is already bounded. |
| Security | Validation MUST fail closed. Missing, malformed, unknown, or unauthorized inputs MUST NOT silently become valid. |
| Dependencies | New integrations MUST remain optional and feature-gated. |

## Good and bad shapes

Prefer a typed, fallible boundary:

```rust
use scim_rs::v2::{PatchRequest, ScimLimits};

fn parse_patch(body: &str, limits: ScimLimits) -> Result<PatchRequest, scim_rs::v2::ScimError> {
    let request = PatchRequest::from_json_str(body)?;
    request.validate_with_limits(limits)?;
    Ok(request)
}
```

Avoid ambiguous flags, string errors, and validation hidden behind a vague
constructor:

```rust,ignore
pub fn patch(body: String, strict: bool, limit: Option<usize>) -> Result<PatchRequest, String>;
```

Prefer a named builder chain when several optional policy choices exist:

```rust
use scim_rs::v2::{BulkPlanner, BulkRequest, ScimLimits};

# fn plan(request: BulkRequest) -> Result<(), scim_rs::v2::ScimError> {
let plan = BulkPlanner::new(request)
    .limits(ScimLimits::default())
    .resolve_dependencies()?;
# let _ = plan;
# Ok(())
# }
```

Do not force every type to expose identical `new`, `parse`, `validate`,
builder, or JSON methods. The correct shape follows the type category below.

## Requirements by public type category

| Category | MUST expose | SHOULD expose | Must not imply |
|---|---|---|---|
| Syntax parser | A named strict parser returning `ScimError`; limits-aware entry point when input can grow | `FromStr` when it preserves the same strict semantics | Backend authorization or resource validation |
| JSON message | Explicit `from_json_str`, `from_json_slice`, and/or `from_json_value`; `validate` when message invariants are separate | `*_with_limits` for raw input limits; `to_json_*` for output DTOs | That serde deserialization performed operation-aware validation |
| Builder | A finalizer with a type-appropriate result; chain methods named for the field or policy | `#[must_use]` on consuming chain methods | That required fields were validated unless the finalizer is fallible and documents it |
| DTO | Public fields when literal wire construction is valuable, otherwise focused accessors | Whole-object equality and serde coverage where useful | Storage, tenancy, uniqueness, or authorization guarantees |
| Fallible operation | `Result<_, ScimError>`, explicit limits/registry inputs or configured state | A convenience method using documented defaults | Panics, partial commits, or arbitrary string errors |
| Tolerant boundary | An unmistakable `tolerant` or `raw` name and a conversion back to the strict type | Preservation of malformed data only when adapters need it | That tolerated input is safe to execute or return |

## Facade and re-export rules

- A broadly useful domain type SHOULD be re-exported from `scim_rs::v2`.
- A specialized reason type or implementation detail SHOULD stay under its
  domain module.
- A re-export MUST NOT expose a private parser, lexer, raw representation, or
  applier implementation accidentally.
- Feature-gated facade exports MUST carry the same feature gate as their
  defining module.
- Aliases MUST preserve wire behavior and have a migration purpose. Do not add
  parallel names merely for taste.
- Rust examples SHOULD use canonical facade imports when the import list stays
  readable.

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
- [ ] Strict and tolerant/raw boundaries are named distinctly.
- [ ] Limits, schema registries, feature gates, and adapter responsibilities are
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
