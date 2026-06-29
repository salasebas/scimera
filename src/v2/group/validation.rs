//! Group validation helpers.

use crate::v2::{Group, ScimError};

/// Performs lightweight Group validation.
pub fn validate_group(group: &Group, require_display_name: bool) -> Result<(), ScimError> {
    if require_display_name && group.display_name.as_deref().map_or(true, str::is_empty) {
        return Err(ScimError::invalid_value("Group.displayName is required"));
    }
    Ok(())
}
