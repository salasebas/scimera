//! Low-level JSON value helpers for PATCH application.

use serde_json::{Map, Value};

use crate::v2::ScimError;

pub(super) fn value_as_array(value: Value) -> Value {
    match value {
        Value::Array(_) => value,
        value => Value::Array(vec![value]),
    }
}

pub(super) fn parent_object_mut<'a>(
    value: &'a mut Value,
    components: &[String],
    create: bool,
) -> Result<(&'a mut Map<String, Value>, String), ScimError> {
    if components.is_empty() {
        return Err(ScimError::invalid_path("path cannot be empty"));
    }

    let (parents, last) = components.split_at(components.len() - 1);
    let mut current = value;
    for component in parents {
        if create {
            ensure_object(current)?;
            let object = current
                .as_object_mut()
                .ok_or_else(|| ScimError::invalid_path("path parent is not an object"))?;
            current = object
                .entry(component.clone())
                .or_insert_with(|| Value::Object(Map::new()));
        } else {
            current = current
                .as_object_mut()
                .and_then(|object| object.get_mut(component))
                .ok_or_else(|| ScimError::no_target(format!("no target for path {component}")))?;
        }
    }

    let object = current
        .as_object_mut()
        .ok_or_else(|| ScimError::invalid_path("path parent is not an object"))?;
    Ok((object, last[0].clone()))
}

pub(super) fn value_at_components_mut<'a>(
    value: &'a mut Value,
    components: &[String],
) -> Option<&'a mut Value> {
    if components.is_empty() {
        return Some(value);
    }
    let mut current = value;
    for component in components {
        current = current.as_object_mut()?.get_mut(component)?;
    }
    Some(current)
}

pub(super) fn value_at_components<'a>(
    value: &'a Value,
    components: &[String],
) -> Option<&'a Value> {
    if components.is_empty() {
        return Some(value);
    }
    let mut current = value;
    for component in components {
        current = current.as_object()?.get(component)?;
    }
    Some(current)
}

pub(super) fn merge_value_object(target: &mut Value, value: &Value) -> Result<(), ScimError> {
    let target = target
        .as_object_mut()
        .ok_or_else(|| ScimError::invalid_value("target value is not an object"))?;
    let value = value
        .as_object()
        .ok_or_else(|| ScimError::invalid_value("PATCH value is not an object"))?;
    for (key, value) in value {
        target.insert(key.clone(), value.clone());
    }
    Ok(())
}

fn ensure_object(value: &mut Value) -> Result<(), ScimError> {
    if value.is_null() {
        *value = Value::Object(Map::new());
    }
    if value.is_object() {
        Ok(())
    } else {
        Err(ScimError::invalid_path("path parent is not an object"))
    }
}
