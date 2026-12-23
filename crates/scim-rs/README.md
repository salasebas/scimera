# scim-rs compatibility facade

This package preserves the `scim-rs` package name and `scim_rs` Rust import for
existing applications. It reexports the public API and forwards every feature
to the `scimera` protocol engine.

The historical `serde` feature is preserved and enabled by default. It is a
no-op because `scimera` always exposes serde support.

New applications should depend on and import `scimera` directly.

```toml
[dependencies]
scim-rs = "0.2"
```

```rust
use scim_rs::v2::{ResourceKind, CORE_USER_SCHEMA};

assert_eq!(ResourceKind::User.schema_urn(), CORE_USER_SCHEMA);
```

## License

[MPL-2.0](LICENSE) covers this version. The [MIT notice](LICENSE-MIT)
remains with code previously distributed under MIT.
