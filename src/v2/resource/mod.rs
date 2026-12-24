//! Common SCIM resource types.

mod any;
mod common;
mod document;
mod external_id;
mod id;
pub(crate) mod json;
mod meta;
pub(crate) mod schemas;
pub(crate) mod typed;

pub use any::AnyResource;
pub use common::{ResourceKind, ScimDateTime};
pub use document::{decode_unvalidated, Document};
pub use external_id::ExternalId;
pub use id::ScimId;
pub use meta::Meta;
pub use typed::Resource;
