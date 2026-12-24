//! Low-level JSON value helpers for PATCH application.

use serde_json::Value;

pub(super) fn value_at_components_mut<'a>(
    value: &'a mut Value,
    components: &[String],
) -> Option<&'a mut Value> {
    let mut current = value;
    for component in components {
        current = current.as_object_mut()?.get_mut(component)?;
    }
    Some(current)
}
