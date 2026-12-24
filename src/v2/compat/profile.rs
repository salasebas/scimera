//! Compatibility profile types.

use serde_json::Value;

use super::{entra, google, normalization::normalize_null_multi_valued_attributes, okta, onelogin};

/// Compatibility profile for provider-specific tolerance.
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub enum CompatibilityProfile {
    /// Strict RFC behavior.
    #[default]
    StrictRfc,
    /// Okta compatibility.
    Okta,
    /// Microsoft Entra compatibility.
    MicrosoftEntra,
    /// Google Workspace compatibility.
    GoogleWorkspace,
    /// OneLogin compatibility.
    OneLogin,
    /// Named custom profile.
    Custom(String),
}

impl CompatibilityProfile {
    /// Rewrites known deviations of this provider in a resource.
    ///
    /// Call this on the decoded body before
    /// [`Scim::validate`](crate::v2::Scim::validate).
    /// [`Self::StrictRfc`] changes nothing.
    pub fn normalize(&self, resource: &mut Value) {
        match self {
            Self::StrictRfc => {}
            Self::Okta => okta::normalize(resource),
            Self::MicrosoftEntra => entra::normalize(resource),
            Self::GoogleWorkspace => google::normalize(resource),
            Self::OneLogin => onelogin::normalize(resource),
            Self::Custom(_) => normalize_null_multi_valued_attributes(resource),
        }
    }
}
