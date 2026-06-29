//! SCIM Group resource.

pub mod builder;
#[allow(clippy::module_inception)]
pub mod group;
pub mod member;
pub mod validation;

pub use builder::GroupBuilder;
pub use group::Group;
pub use member::Member;
