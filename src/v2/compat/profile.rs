//! Compatibility profile types.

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

/// SCIM engine configuration.
#[derive(Debug, Clone, Eq, PartialEq, Default)]
pub struct ScimConfig {
    profile: CompatibilityProfile,
    limits: crate::v2::ScimLimits,
}

impl ScimConfig {
    /// Creates a config with strict defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the compatibility profile.
    #[must_use]
    pub fn profile(mut self, profile: CompatibilityProfile) -> Self {
        self.profile = profile;
        self
    }

    /// Returns the compatibility profile.
    #[must_use]
    pub fn compatibility_profile(&self) -> &CompatibilityProfile {
        &self.profile
    }

    /// Sets protocol limits.
    #[must_use]
    pub fn limits(mut self, limits: crate::v2::ScimLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Returns protocol limits.
    #[must_use]
    pub const fn scim_limits(&self) -> crate::v2::ScimLimits {
        self.limits
    }

    /// Normalizes a resource JSON value according to the configured profile.
    pub fn normalize_resource(&self, value: &mut serde_json::Value) {
        crate::v2::compat::normalize_resource_for_profile(value, &self.profile);
    }
}
