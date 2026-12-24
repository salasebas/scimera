//! Group validation helpers.

use crate::v2::{error::AttributeError, Group, ScimError};

/// Performs lightweight Group validation.
pub(crate) fn validate_group(group: &Group, require_display_name: bool) -> Result<(), ScimError> {
    if require_display_name && group.display_name.as_deref().is_none_or(str::is_empty) {
        return Err(
            crate::v2::error::SchemaError::from(AttributeError::MissingRequired {
                path: "Group.displayName".to_owned(),
            })
            .into(),
        );
    }
    Ok(())
}
