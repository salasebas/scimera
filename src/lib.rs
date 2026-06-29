//! Framework-agnostic SCIM 2.0 protocol engine for Rust.
//!
//! ```
//! use scim_rs::v2::{ResourceKind, CORE_USER_SCHEMA};
//!
//! assert_eq!(ResourceKind::User.schema_urn(), CORE_USER_SCHEMA);
//! assert_eq!(ResourceKind::Group.endpoint(), "/Groups");
//! ```

#![forbid(unsafe_code)]

pub mod v2;

pub use v2::{
    ResourceKind, CORE_GROUP_SCHEMA, CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA,
    RESOURCE_TYPE_SCHEMA, SCHEMA_SCHEMA, SERVICE_PROVIDER_CONFIG_SCHEMA,
};
