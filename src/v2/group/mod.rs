//! SCIM Group resource.

mod builder;
#[allow(clippy::module_inception)]
mod group;
mod member;
pub(crate) mod validation;

pub use builder::GroupBuilder;
pub use group::Group;
pub use member::Member;
