//! SCIM `attributes` and `excludedAttributes` projection.

pub mod apply;
pub mod error;
pub(crate) mod parser;
#[allow(clippy::module_inception)]
pub mod projection;
#[cfg(test)]
mod tests;

pub use projection::Projection;
