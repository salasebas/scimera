# scimera

Build SCIM 2.0 integrations in Rust. Scimera parses filters, validates
resources, applies PATCH in memory, and plans Bulk operations. Your service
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
use scimera::v2::{Filter, PatchApplier, PatchRequest, User};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = User::builder()
        .id("usr_123")
        .user_name("old@example.com")
        .active(true)
        .email("old@example.com")
        .build();

    let filter = Filter::parse(r#"active eq true and userName co "@example.com""#)?;
    assert!(filter.evaluate_user(&user)?);

    let patch = PatchRequest::from_json_str(r#"{
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
        "Operations": [
            {"op": "replace", "path": "userName", "value": "new@example.com"}
        ]
    }"#)?;
    PatchApplier::new().apply_validated_to_user(&mut user, patch)?;

    assert_eq!(user.user_name(), Some("new@example.com"));
    Ok(())
}
```

The [scim-rs facade](crates/scim-rs/README.md) preserves the historical
package name and forwards features. New applications can use `scimera` directly.

## Features

Default features are empty (`default = []`).

- `http`: enables HTTP-neutral response/content-type helpers using the `http` crate.
- `testkit`: enables conformance corpus case metadata used by the fixture runner.
- `json-schema`: enables dependency-free JSON Schema Draft 2020-12 export from
  SCIM schema metadata.

Vendor compatibility profiles are part of the core protocol surface and are not
feature-gated. This crate currently does not advertise no-std support or a
feature that changes default validation strictness.

`PatchApplier::new()` uses the standard SCIM v2 schema registry by default.
Call `PatchApplier::schema_free()` only for intentionally tolerant JSON flows
that enforce equivalent schema controls elsewhere.

## Project status

The API is experimental. See [Contributing](CONTRIBUTING.md) for local checks,
[benchmarks](benchmarks/README.md) for performance workloads, and
[Security](SECURITY.md) for disclosure and deployment boundaries.

## License

[MPL-2.0](LICENSE) covers this version. Previously released MIT code retains
its [MIT notice](LICENSE-MIT). Copied fixtures keep their
[original terms](THIRD_PARTY_NOTICES.md).
