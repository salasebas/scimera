# scimera

Framework-agnostic SCIM 2.0 protocol engine for Rust.

`scimera` is not a SCIM server. It does not mount routes, store users,
authenticate requests, or require a web framework.

It provides the protocol pieces needed to build SCIM integrations:

- SCIM User, Group, EnterpriseUser, Schema, ResourceType, and ServiceProviderConfig models
- typed SCIM identifiers, typed EnterpriseUser access, and serde JSON support
- schema-driven validation
- SCIM filter parser, evaluator, and query compiler
- PATCH parser and schema-aware JSON/typed PATCH applier
- `attributes` / `excludedAttributes` projection and `sortBy` / `sortOrder` sorting
- ListResponse, SearchRequest, and ErrorResponse builders
- Bulk request planning
- meta/version/ETag helpers
- custom extension registry
- RFC 9967 security events discovery, decoded event DTOs, and async HTTP metadata helpers
- vendor compatibility profiles

For current support boundaries, see the public
[Support Matrix](docs/support-matrix.md). Initial standards evidence maps and
the literal-audit method live in [RFC Traceability](docs/rfcs/README.md), with
audit state summarized in the
[RFC Coverage Dashboard](docs/rfcs/coverage.md).

Use it inside your own SCIM server, RustAuth plugin, Axum handler, Actix
service, test suite, or provisioning integration. The core crate does not
depend on a web framework, database, tenant model, JWT/SET signing, or auth
system.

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

    let patch = PatchRequest::from_json_value(serde_json::json!({
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
        "Operations": [
            {"op": "replace", "path": "userName", "value": "new@example.com"}
        ]
    }))?;
    PatchApplier::new().apply_validated_to_user(&mut user, patch)?;

    assert_eq!(user.user_name(), Some("new@example.com"));
    Ok(())
}
```

## Scope

This table is an ecosystem responsibility map, not a list of packages built by
this workspace.

| Ecosystem component | Relationship to this workspace | Responsibility |
|---|---|---|
| `scimera` | Workspace implementation package, imported as `scimera` | Protocol engine: resources, PATCH, filters, projection, sorting, validation, errors, Bulk planning, extensions, and HTTP-neutral helpers |
| `scim-rs` | Workspace compatibility-facade package under `crates/scim-rs`, imported as `scim_rs` | Reexports the `scimera` implementation and forwards compatible features |
| `scim_v2` | External ecosystem/design reference; not built or published by this workspace | Reference point for SCIM models and utilities |
| `scim-server` | External ecosystem/design reference; not built or published by this workspace | Reference point for server and storage abstractions |
| `rustauth-scim` | External ecosystem/design reference; not built or published by this workspace | Reference point for a RustAuth SCIM plugin or adapter |

The workspace contains exactly the `scimera` implementation package and the
`scim-rs` compatibility facade. See the
[adapter and deployment contract](docs/guides/adapter-and-deployment-contract.md)
for the application and operational responsibilities that neither package can
prove.

## What this crate is not

`scimera` does not provide route mounting, request authentication, tenant
isolation, storage, directory lifecycle workflows, async job execution,
JWT/SET signing or verification, provider onboarding, or marketplace/gallery
publication. Those responsibilities belong to the application, adapter, or
deployment that uses the crate, as detailed in the
[adapter and deployment contract](docs/guides/adapter-and-deployment-contract.md).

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

## Acknowledgements

This project may include design references from existing SCIM projects such as
`scim_v2`, `scim-server`, and RustAuth's SCIM implementation.

Any third-party code copied into this repository is documented in
`THIRD_PARTY_NOTICES.md`.

## Status

This crate is early and experimental. Do not treat the API as stable until a
1.0 release.
