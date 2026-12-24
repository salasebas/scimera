//! EnterpriseUser validation helpers.

use crate::v2::{error::AttributeError, ScimError};

/// Validates EnterpriseUser extension data.
pub(crate) fn validate_enterprise_user(value: &crate::v2::EnterpriseUser) -> Result<(), ScimError> {
    if value
        .manager
        .as_ref()
        .and_then(|manager| manager.value.as_deref())
        .is_some_and(str::is_empty)
    {
        return Err(crate::v2::error::SchemaError::from(AttributeError::Policy {
            path: "EnterpriseUser.manager.value".to_owned(),
            rule: "nonEmpty".to_owned(),
        })
        .into());
    }
    Ok(())
}
