//! Compatibility facade for the [`scimera`](https://docs.rs/scimera) SCIM 2.0
//! protocol engine.
//!
//! This crate preserves the historical package and Rust import names while
//! reexporting the canonical API without wrapping its types. New applications
//! should depend on `scimera` directly.
//!
//! The historical `serde` feature is preserved and enabled by default. It is a
//! no-op because `scimera` always exposes serde support.
//!
//! ```
//! use scim_rs::v2::{ResourceKind, CORE_USER_SCHEMA};
//!
//! assert_eq!(ResourceKind::User.schema_urn(), CORE_USER_SCHEMA);
//! ```

#![forbid(unsafe_code)]

#[doc(inline)]
pub use scimera::*;
