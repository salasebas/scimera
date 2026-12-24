//! Primary flag normalization helpers for multi-valued PATCH attributes.

use serde_json::Value;

use crate::v2::{schema::SchemaAttribute, PatchPath};

use super::SetMode;

pub(super) fn filtered_update_sets_primary_true(
    attribute: Option<&SchemaAttribute>,
    path: &PatchPath,
    value: &Value,
    mode: SetMode,
) -> bool {
    attribute.is_some_and(supports_primary_normalization)
        && match path.sub_attribute.as_deref() {
            Some("primary") => value.as_bool() == Some(true),
            Some(_) => false,
            None if matches!(mode, SetMode::Add | SetMode::Replace) => {
                object_has_primary_true(value)
            }
            None => false,
        }
}

pub(super) fn supports_primary_normalization(attribute: &SchemaAttribute) -> bool {
    attribute.multi_valued
        && attribute
            .sub_attributes
            .iter()
            .any(|sub_attribute| sub_attribute.name == "primary")
}

pub(super) fn incoming_primary_count(value: &Value) -> usize {
    match value {
        Value::Array(values) => values
            .iter()
            .filter(|value| object_has_primary_true(value))
            .count(),
        value if object_has_primary_true(value) => 1,
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Object(_) => 0,
    }
}

pub(super) fn clear_primary_flags(values: &mut [Value]) {
    for value in values {
        if object_has_primary_true(value) {
            if let Some(object) = value.as_object_mut() {
                object.insert("primary".to_owned(), Value::Bool(false));
            }
        }
    }
}

fn object_has_primary_true(value: &Value) -> bool {
    value.get("primary").and_then(Value::as_bool) == Some(true)
}
