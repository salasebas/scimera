//! Typed PATCH application by round-tripping through JSON.

use crate::v2::{
    error::{JsonError, PatchError, ResourceError},
    Group, PatchApplier, PatchRequest, ScimError, User,
};

/// Applies a patch to a typed User.
pub fn apply_to_user(
    applier: &PatchApplier,
    user: &mut User,
    patch: PatchRequest,
) -> Result<(), ScimError> {
    let mut value = serde_json::to_value(&*user).map_err(|source| {
        ScimError::from(PatchError::TypedEncode {
            source: Box::new(
                JsonError::Encode {
                    target: "User".to_owned(),
                    source: source.into(),
                }
                .into(),
            ),
        })
    })?;
    applier.apply_json(&mut value, patch)?;
    *user = serde_json::from_value(value).map_err(|source| {
        ScimError::from(PatchError::ResultValidation {
            source: Box::new(
                ResourceError::Decode {
                    target: "User".to_owned(),
                    source: source.into(),
                }
                .into(),
            ),
        })
    })?;
    Ok(())
}

/// Applies a patch to a typed Group.
pub fn apply_to_group(
    applier: &PatchApplier,
    group: &mut Group,
    patch: PatchRequest,
) -> Result<(), ScimError> {
    let mut value = serde_json::to_value(&*group).map_err(|source| {
        ScimError::from(PatchError::TypedEncode {
            source: Box::new(
                JsonError::Encode {
                    target: "Group".to_owned(),
                    source: source.into(),
                }
                .into(),
            ),
        })
    })?;
    applier.apply_json(&mut value, patch)?;
    *group = serde_json::from_value(value).map_err(|source| {
        ScimError::from(PatchError::ResultValidation {
            source: Box::new(
                ResourceError::Decode {
                    target: "Group".to_owned(),
                    source: source.into(),
                }
                .into(),
            ),
        })
    })?;
    Ok(())
}
