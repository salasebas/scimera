# Comparison

`scim-rs` is a protocol engine. It stays below server frameworks and storage
systems so adapters can use it in Axum, Actix, Rocket, Lambda handlers, custom
services, RustAuth plugins, or test suites.

For the public claim boundary, see [Support Matrix](support-matrix.md).

| Crate | Scope |
|---|---|
| `scim-rs` | Protocol pieces: models, serde, validation, filters, query AST, PATCH application, projection, errors, bulk planning, metadata, ETags, extensions |
| `scim_v2` | SCIM models/utilities/reference implementation |
| `scim-server` | Full server library with server/storage abstractions |
| `rustauth-scim` | RustAuth-specific plugin/adapter, routes, auth, storage mapping |

The 0.2 API intentionally adopts the ergonomic pieces from `scim_v2` that fit a
framework-neutral protocol crate: typed SCIM identifiers, direct typed
EnterpriseUser access, and explicit model JSON helpers. It does not adopt
generic resource ID parameters, storage traits, server routing, or provider
authorization behavior.

See `docs/scim-v2-parity.md` for the audited `scim_v2` 0.4.0 fixture and model
coverage.

`scim-rs` should not grow framework routes, database abstractions, tenant
models, provider-token storage, or RustAuth dependencies.
