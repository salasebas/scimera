//! Standard EnterpriseUser extension.

#[allow(clippy::module_inception)]
mod enterprise_user;
mod manager;
pub(crate) mod validation;

pub use enterprise_user::{EnterpriseUser, EnterpriseUserBuilder};
pub use manager::Manager;
