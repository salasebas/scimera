# Feature-Gated APIs

## Scope

The default feature set is empty. Feature gates add optional integration or
tooling APIs without changing the core SCIM model surface. The generated
inventory is built with `all-features`; each gated namespace and item identifies
its controlling feature.

```toml
[dependencies]
scim-rs = { version = "...", features = ["http", "json-schema"] }
```

## `http`

The `http` feature enables framework-neutral request-target, header,
conditional ETag, asynchronous response, and HTTP response helpers. It uses
the `http` crate's types but does not provide route mounting or a web framework
adapter. See [011 HTTP and ETag](011-http-and-etag.md) and
[public-api/http.md](public-api/http.md).

## `json-schema`

The `json-schema` feature enables `json_schema_for_schema` and
`JSON_SCHEMA_DIALECT`. These export JSON Schema Draft 2020-12 values derived
from SCIM schema metadata. They are tooling output; registry validation remains
the protocol correctness authority. See [public-api/schema.md](public-api/schema.md).

## `testkit`

The `testkit` feature exposes conformance corpus metadata through
`ConformanceCase` and `ConformanceCaseKind`. It supports fixture runners and
does not provide a hosted conformance service or a SCIM server. See
[public-api/testkit.md](public-api/testkit.md).

## Feature checks

When a feature boundary changes, run the relevant focused tests and regenerate
the all-features rustdoc reference. The repository's standard boundary command
remains:

```bash
cargo check -p scim-rs --no-default-features
cargo test --all-features
cargo test --examples --all-features
cargo doc --all-features --no-deps
```

## Related docs

- [001 Naming, conventions, and facade](001-naming-conventions-and-facade.md)
- [Generated public API reference](public-api/README.md)
- [Dependency policy](../dependency-policy.md)
