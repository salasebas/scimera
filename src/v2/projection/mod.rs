//! SCIM `attributes` and `excludedAttributes` projection.

pub(crate) mod apply;
pub(crate) mod parser;
#[allow(clippy::module_inception)]
mod projection;

pub use projection::Projection;
