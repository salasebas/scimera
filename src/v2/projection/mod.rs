//! SCIM `attributes` and `excludedAttributes` projection.

pub(crate) mod apply;
pub(crate) mod parser;
#[allow(clippy::module_inception)]
mod projection;
pub(crate) mod selection;

pub use projection::Projection;
