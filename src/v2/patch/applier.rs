//! PATCH applier entrypoint.

use crate::v2::{PatchRequest, ScimError};

/// Applies SCIM PATCH requests to JSON and typed resources.
#[derive(Debug, Clone)]
pub struct PatchApplier {
    limits: crate::v2::ScimLimits,
    registry: Option<crate::v2::SchemaRegistry>,
}

impl PatchApplier {
    /// Creates a schema-aware PATCH applier with the standard SCIM v2 registry.
    #[must_use]
    pub fn new() -> Self {
        Self {
            limits: crate::v2::ScimLimits::default(),
            registry: Some(crate::v2::SchemaRegistry::scim_v2()),
        }
    }

    /// Creates a PATCH applier without schema registry checks.
    ///
    /// Prefer [`PatchApplier::new`] for standard SCIM User and Group resources.
    /// This mode is for callers that intentionally accept partial or
    /// vendor-specific JSON resources and enforce equivalent schema controls
    /// elsewhere.
    #[must_use]
    pub fn schema_free() -> Self {
        Self {
            limits: crate::v2::ScimLimits::default(),
            registry: None,
        }
    }

    /// Sets protocol limits.
    #[must_use]
    pub fn limits(mut self, limits: crate::v2::ScimLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Sets the schema registry used by future schema-aware PATCH checks.
    #[must_use]
    pub fn schema_registry(mut self, registry: crate::v2::SchemaRegistry) -> Self {
        self.registry = Some(registry);
        self
    }

    /// Returns the configured schema registry, if any.
    #[must_use]
    pub fn registry(&self) -> Option<&crate::v2::SchemaRegistry> {
        self.registry.as_ref()
    }

    /// Applies a PATCH request to JSON.
    ///
    /// This direct entry point assumes callers have already performed strict
    /// PatchOp message validation when their boundary requires it. Use
    /// [`Self::apply_validated_json`] to validate and apply in one call.
    pub fn apply_json(
        &self,
        target: &mut serde_json::Value,
        patch: PatchRequest,
    ) -> Result<(), ScimError> {
        let mut patched = target.clone();
        crate::v2::patch::json_applier::apply_json(
            &mut patched,
            patch,
            self.limits,
            self.registry.as_ref(),
        )?;
        if let Some(registry) = &self.registry {
            registry.validate_resource(&patched)?;
        }
        *target = patched;
        Ok(())
    }

    /// Validates and applies a PATCH request to JSON.
    pub fn apply_validated_json(
        &self,
        target: &mut serde_json::Value,
        patch: PatchRequest,
    ) -> Result<(), ScimError> {
        patch.validate_with_limits(self.limits)?;
        self.apply_json(target, patch)
    }

    /// Applies a PATCH request to a typed User.
    ///
    /// This direct entry point assumes callers have already performed strict
    /// PatchOp message validation when their boundary requires it. Use
    /// [`Self::apply_validated_to_user`] to validate and apply in one call.
    pub fn apply_to_user(
        &self,
        user: &mut crate::v2::User,
        patch: PatchRequest,
    ) -> Result<(), ScimError> {
        crate::v2::patch::typed_applier::apply_to_user(self, user, patch)
    }

    /// Validates and applies a PATCH request to a typed User.
    pub fn apply_validated_to_user(
        &self,
        user: &mut crate::v2::User,
        patch: PatchRequest,
    ) -> Result<(), ScimError> {
        patch.validate_with_limits(self.limits)?;
        self.apply_to_user(user, patch)
    }

    /// Applies a PATCH request to a typed Group.
    ///
    /// This direct entry point assumes callers have already performed strict
    /// PatchOp message validation when their boundary requires it. Use
    /// [`Self::apply_validated_to_group`] to validate and apply in one call.
    pub fn apply_to_group(
        &self,
        group: &mut crate::v2::Group,
        patch: PatchRequest,
    ) -> Result<(), ScimError> {
        crate::v2::patch::typed_applier::apply_to_group(self, group, patch)
    }

    /// Validates and applies a PATCH request to a typed Group.
    pub fn apply_validated_to_group(
        &self,
        group: &mut crate::v2::Group,
        patch: PatchRequest,
    ) -> Result<(), ScimError> {
        patch.validate_with_limits(self.limits)?;
        self.apply_to_group(group, patch)
    }
}

impl Default for PatchApplier {
    fn default() -> Self {
        Self::new()
    }
}
