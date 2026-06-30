//! Common SCIM resource types.

pub mod any;
pub mod common;
pub mod external_id;
pub mod id;
pub(crate) mod json;
pub mod meta;
pub mod schemas;

pub use any::AnyResource;
pub use common::{ResourceKind, ResourceTypeName, ScimDateTime};
pub use external_id::ExternalId;
pub use id::ScimId;
pub use meta::Meta;
pub use schemas::SchemaUrn;
