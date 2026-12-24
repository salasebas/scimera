//! SCIM User resource and complex attributes.

mod address;
mod builder;
mod email;
mod entitlement;
mod im;
mod name;
mod phone_number;
mod photo;
mod role;
#[allow(clippy::module_inception)]
mod user;
pub(crate) mod validation;
mod x509_certificate;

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
pub use validation::{canonical_email_identity, is_usable_email_address, validate_email_values};
pub use x509_certificate::X509Certificate;
