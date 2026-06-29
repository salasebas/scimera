//! Standard EnterpriseUser extension.

#[allow(clippy::module_inception)]
pub mod enterprise_user;
pub mod manager;
pub mod validation;

pub use enterprise_user::{EnterpriseUser, EnterpriseUserBuilder};
pub use manager::Manager;
