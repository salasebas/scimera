//! Low-level JSON value helpers for PATCH application.

use serde_json::Value;

use crate::v2::{error::OperationContext, ScimError};

use super::super::error::target_absent;

pub(super) fn value_at_components_mut<'a>(
    value: &'a mut Value,
    components: &[String],
    context: &OperationContext,
) -> Result<Option<&'a mut Value>, ScimError> {
    let mut current = value;
    for component in components {
        if current.is_null() {
            return Ok(None);
        }
        let object = current
            .as_object_mut()
            .ok_or_else(|| target_absent(context))?;
        let Some(child) = object.get_mut(component) else {
            return Ok(None);
        };
        current = child;
    }
    Ok(Some(current))
}
