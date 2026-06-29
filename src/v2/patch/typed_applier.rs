//! Typed PATCH application by round-tripping through JSON.

use crate::v2::{Group, PatchApplier, PatchRequest, ScimError, User};

/// Applies a patch to a typed User.
pub fn apply_to_user(
    applier: &PatchApplier,
    user: &mut User,
    patch: PatchRequest,
) -> Result<(), ScimError> {
    let mut value = serde_json::to_value(&*user)
        .map_err(|error| ScimError::internal(format!("failed to serialize user: {error}")))?;
    applier.apply_json(&mut value, patch)?;
    *user = serde_json::from_value(value)
        .map_err(|error| ScimError::invalid_value(format!("patched user is invalid: {error}")))?;
    Ok(())
}

/// Applies a patch to a typed Group.
pub fn apply_to_group(
    applier: &PatchApplier,
    group: &mut Group,
    patch: PatchRequest,
) -> Result<(), ScimError> {
    let mut value = serde_json::to_value(&*group)
        .map_err(|error| ScimError::internal(format!("failed to serialize group: {error}")))?;
    applier.apply_json(&mut value, patch)?;
    *group = serde_json::from_value(value)
        .map_err(|error| ScimError::invalid_value(format!("patched group is invalid: {error}")))?;
    Ok(())
}
