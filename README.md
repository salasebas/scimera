# scimera

Build SCIM 2.0 integrations in Rust. Scimera parses filters, validates
resources, applies PATCH in memory, and orders Bulk operations. Your service
handles HTTP routing, authorization, tenant isolation, and persistence.

- [Support by operation](docs/support-matrix.md) lists tested paths and gaps.
- [Runnable examples](examples/README.md) and [guides](docs/guides/README.md)
  show how to use the engine.
- [RFC coverage](docs/rfcs/coverage.md) tracks source checks and audit status.

## Install

```toml
[dependencies]
scimera = "0.1"
```

## Example

```rust
use scimera::v2::{Scim, User};

fn main() -> Result<(), scimera::v2::ScimError> {
    let scim = Scim::default();

    let mut user: User = scim.create(r#"{
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "ada@example.com",
        "active": true
    }"#)?;

    let patch = scim.patch(r#"{
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
        "Operations": [{"op": "replace", "path": "active", "value": false}]
    }"#)?;
    patch.apply(&mut user)?;

    let filter = scim.filter(r#"userName co "@example.com" and active eq false"#)?;
    assert!(scim.matches(&filter, &user)?);
    Ok(())
}
```

`Scim` holds your schemas and limits. Build one when the service starts and
parse every request with it. A request that parses has already passed its
checks.

| Request | Call |
|---|---|
| `POST /Users` | `scim.create(body)` |
| `PUT /Users/{id}` | `scim.replace(body)` |
| `PATCH /Users/{id}` | `scim.patch(body)?.apply(&mut user)` |
| `GET /Users` | `scim.query(pairs)` |
| `POST /.search` | `scim.search(body)` |
| `POST /Bulk` | `scim.bulk(body)` |

To see every type and signature, open [the public API on one page](docs/reference/public-api/overview.md).
If you use an earlier revision, follow the [migration guide](docs/guides/migration.md).

The [scim-rs facade](crates/scim-rs/README.md) preserves the historical
package name and forwards features. New applications can use `scimera` directly.

## Features

Default features are empty (`default = []`).

- `http`: enables framework-neutral request, conditional, and media-type helpers using
  the `http` crate.
- `testkit`: enables conformance corpus case metadata used by the fixture runner.
- `json-schema`: enables dependency-free JSON Schema Draft 2020-12 export from
  SCIM schema metadata.

Vendor compatibility profiles are part of the core protocol surface and are not
feature-gated. This crate currently does not advertise no-std support or a
feature that changes default validation strictness.

`Scim::default()` uses the standard SCIM schemas. Use the functions in
`schema_free` only for JSON that no registered schema describes, and enforce
equivalent controls elsewhere.

## Project status

The API is experimental. See [Contributing](CONTRIBUTING.md) for local checks,
[benchmarks](benchmarks/README.md) for performance results and workloads, and
[Security](SECURITY.md) for disclosure and deployment boundaries.

## License

[MPL-2.0](LICENSE) covers this version. Copied fixtures keep their
[original terms](THIRD_PARTY_NOTICES.md).
