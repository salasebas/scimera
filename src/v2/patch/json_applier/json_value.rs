//! Low-level JSON value helpers for PATCH application.

use serde_json::Value;

use crate::v2::{error::OperationContext, SchemaRegistry, ScimError};

use super::{
    super::error::{malformed_target, target_absent},
    schema_lookup::Step,
};

pub(super) fn value_at_steps_mut<'a>(
    value: &'a mut Value,
    steps: &[Step<'_>],
    registry: Option<&SchemaRegistry>,
    context: &OperationContext,
) -> Result<Option<&'a mut Value>, ScimError> {
    let mut current = value;
    for step in steps {
        if current.is_null() {
            return Ok(None);
        }
        let object = current.as_object_mut().ok_or_else(|| {
            shape_mismatch(registry, context, "PATCH path parent is not an object")
        })?;
        let Some(child) = object.get_mut(&step.name) else {
            return Ok(None);
        };
        current = child;
    }
    Ok(Some(current))
}

/// Without a schema, nothing says that the stored data is wrong, so the path is.
pub(super) fn shape_mismatch(
    registry: Option<&SchemaRegistry>,
    context: &OperationContext,
    diagnostic: &str,
) -> ScimError {
    if registry.is_some() {
        malformed_target(diagnostic)
    } else {
        target_absent(context)
    }
}
