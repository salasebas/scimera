//! Vendor compatibility profile configuration.

pub mod entra;
pub mod google;
pub mod normalization;
pub mod okta;
pub mod onelogin;
pub mod profile;

pub use normalization::normalize_resource_for_profile;
pub use profile::{CompatibilityProfile, ScimConfig};
