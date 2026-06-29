//! SCIM User resource and complex attributes.

pub mod address;
pub mod builder;
pub mod email;
pub mod entitlement;
pub mod im;
pub mod name;
pub mod phone_number;
pub mod photo;
pub mod role;
#[allow(clippy::module_inception)]
pub mod user;
pub mod validation;
pub mod x509_certificate;

pub use crate::v2::enterprise_user::EnterpriseUser;
pub use address::Address;
pub use builder::UserBuilder;
pub use email::Email;
pub use entitlement::Entitlement;
pub use im::Im;
pub use name::Name;
pub use phone_number::PhoneNumber;
pub use photo::Photo;
pub use role::Role;
pub use user::{GroupMembership, User};
pub use validation::{
    canonical_email_identity, is_usable_email_address, validate_email_identity,
    validate_email_values,
};
pub use x509_certificate::X509Certificate;
