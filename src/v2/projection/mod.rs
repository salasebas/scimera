//! SCIM `attributes` and `excludedAttributes` projection.

pub mod apply;
pub mod error;
pub mod parser;
#[allow(clippy::module_inception)]
pub mod projection;
pub mod tests;

pub use projection::Projection;
