# Feature-Gated APIs

> **Purpose and ownership:** the crate keeps optional API/dependency boundaries explicit; integrators enable only the features their adapter uses.

## Scope

The implementation enables no optional features by default. The
[compatibility facade](../../crates/scim-rs/Cargo.toml) forwards all three
features and enables its historical no-op `serde` flag by default.

```toml
[dependencies]
scimera = { version = "0.1", features = ["http", "json-schema"] }
```

## `http`

The `http` feature enables framework-neutral request-target, header,
conditional ETag, asynchronous response, and HTTP response helpers. It uses
the `http` crate's types but does not provide route mounting or a web framework
adapter. See [HTTP and ETag](http-and-etag.md).

## `json-schema`

The `json-schema` feature enables `json_schema_for_schema` and
`JSON_SCHEMA_DIALECT`. These export JSON Schema Draft 2020-12 values derived
from SCIM schema metadata. They are tooling output; registry validation remains
the protocol correctness authority.

The exporter deliberately produces dependency-free `serde_json::Value`
documents rather than introducing a schema-generator dependency. SCIM scalar
and container metadata map to JSON Schema `type`, `properties`, `items`, and
`required`. Semantics that JSON Schema cannot enforce faithfully remain
annotations: `x-scim-mutability`, `x-scim-returned`,
`x-scim-uniqueness`, `x-scim-caseExact`,
`x-scim-canonicalValues`, and `x-scim-referenceTypes`. The SCIM registry is
the source of truth; exported schemas are for tooling, documentation, and
adapter integration.

## `testkit`

The `testkit` feature exposes conformance corpus metadata through
`ConformanceCase` and `ConformanceCaseKind`. It supports fixture runners and
does not provide a hosted conformance service or a SCIM server.

## Feature checks

Run the [workspace checks](../../CONTRIBUTING.md#checks) and review the
[dependency policy](../../CONTRIBUTING.md#dependencies-and-releases) when
changing a feature boundary. Check semver for both packages.

## Runnable quickstart

The HTTP feature is exercised by [`examples/http_helpers.rs`](../../examples/http_helpers.rs):

```bash
cargo run -p scimera --example http_helpers --all-features
```

## Main types

| Feature | Public surface | Main entry point |
|---|---|---|
| `http` | HTTP-neutral media, conditional, and async metadata | `scimera::v2::http` and facade re-exports |
| `json-schema` | Dependency-free JSON Schema export | schema export helpers |
| `testkit` | Conformance case metadata | `scimera::v2::testkit` |

## Workflow

1. Keep `default = []` for the core protocol engine.
2. Enable the smallest explicit feature set required by the adapter.
3. Import the feature-gated namespace or facade items.
4. Run no-default and all-features checks.
5. Regenerate the all-features public API reference.

## Validation, limits, and errors

| Condition | Crate behavior |
|---|---|
| Feature disabled | Gated module and facade exports are absent at compile time |
| Feature enabled | Its documented dependency/API boundary becomes available |
| Inert placeholder feature | Not allowed |
| Runtime capability absent | Adapter must not advertise it merely because code compiled |

## Ownership boundary

| Crate-owned | Adapter-owned |
|---|---|
| Feature flags and conditional public API | Cargo feature selection |
| No-default core compatibility | Deployment capability selection |
| All-features reference and CI coverage | Framework/storage integrations outside the crate |

## Related reference

- [Public API index](../reference/public-api/README.md)
- [Public API design rules](../contributing/public-api-design.md)
- [Support matrix](../support-matrix.md)
