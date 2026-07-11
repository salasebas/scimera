# Naming, Conventions, and Facade

## Scope

This document defines the current public vocabulary used across the v2 API.
The canonical import surface is `scim_rs::v2::{...}`; public submodules remain
available for deliberate domain imports. The exact facade is generated in
[public-api/facade.md](public-api/facade.md).

```rust
use scim_rs::v2::{Filter, Group, PatchRequest, SchemaRegistry, User};
```

## Construction and parsing

- `new` is reserved for obvious, infallible construction. A fallible public
  boundary uses `try_new`, `parse`, `FromStr`, or a `Result`-returning helper.
- SCIM syntaxes use `parse` or `FromStr`: `Filter`, `ScimPath`, and `PatchPath`
  reject malformed input instead of relying on callers to interpret strings.
- `from_json_str`, `from_json_slice`, and `from_json_value` identify serde
  boundaries. They deserialize protocol shapes; validation remains an explicit
  step where the domain exposes it.
- `*_with_limits` lets an adapter choose bounded parsing behavior. Default
  helpers use `ScimLimits::default()` where the API supplies one.
- Resource and configuration builders collect optional values. Their setters
  are infallible unless named `try_*`; a builder does not imply registry
  validation.

## Facade and domains

`src/v2/mod.rs` is the reviewed facade. It explicitly re-exports the common
domain entry points, constants, errors, and limits. A caller may import a
domain namespace for focused code, for example
`scim_rs::v2::schema::SchemaRegistry`, but examples should prefer the facade
when it stays readable.

Public modules represent protocol domains, not implementation convenience.
Parser, lexer, raw, and applier details are not new public commitments merely
because a parent namespace is public. New re-exports should be deliberate and
documented in the generated facade reference.

## Validation convention

Serde success is not SCIM validity. Resources and messages use explicit
`validate`, `validate_with_limits`, registry, or operation-aware validation at
their protocol boundary. Normal application errors are returned as `ScimError`
or domain-specific typed results; public APIs do not use panics for malformed
SCIM input.

## Feature gates

Every feature-gated namespace or facade export identifies its feature in the
generated reference. HTTP helpers are behind `http`, conformance fixtures are
behind `testkit`, and JSON Schema helpers are behind `json-schema`. See
[014 Feature-gated APIs](014-feature-gated-apis.md).

## Related docs

- [002 Public API map and contract](002-public-api-map-and-contract.md)
- [003 Resource models](003-resource-models.md)
- [013 Compatibility profiles and JSON boundaries](013-compatibility-profiles-and-json-boundaries.md)
- [014 Feature-gated APIs](014-feature-gated-apis.md)
