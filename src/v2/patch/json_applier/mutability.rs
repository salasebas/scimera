//! Mutability enforcement helpers for schema-aware PATCH operations.

use serde_json::Value;

use crate::v2::{
    schema::{AttributeType, Mutability, SchemaAttribute},
    PatchOp, PatchPath, SchemaRegistry, ScimError, ScimPath,
};

use super::schema_lookup::{
    attribute_for_patch_path, attribute_for_scim_path, values_at_patch_path, values_at_scim_path,
};

pub(super) fn ensure_mutable_path(
    target: &Value,
    path: &PatchPath,
    op: PatchOp,
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    if let Some(first) = protected_path_component(&path.base) {
        return Err(ScimError::mutability(format!(
            "{first} cannot be mutated by PATCH"
        )));
    }
    if let Some(registry) = registry {
        let attribute = attribute_for_patch_path(target, registry, path)?;
        match attribute.mutability {
            Mutability::ReadOnly => {
                return Err(ScimError::mutability(format!(
                    "{} is readOnly and cannot be mutated by PATCH",
                    path.base
                )));
            }
            Mutability::Immutable
                if !matches!(op, PatchOp::Add)
                    || values_at_patch_path(target, Some(registry), path)?.is_some() =>
            {
                return Err(ScimError::mutability(format!(
                    "{} is immutable and cannot be modified by PATCH",
                    path.base
                )));
            }
            Mutability::ReadWrite | Mutability::WriteOnly | Mutability::Immutable => {}
        }
    }
    Ok(())
}

pub(super) fn ensure_mutable_object_entry(
    target: &Value,
    key: &str,
    value: &Value,
    op: PatchOp,
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    if is_protected_component(key) {
        return Err(ScimError::mutability(format!(
            "{key} cannot be mutated by PATCH"
        )));
    }

    let Some(registry) = registry else {
        return Ok(());
    };

    if key.starts_with("urn:") {
        let Some(object) = value.as_object() else {
            return Ok(());
        };
        for attribute_name in object.keys() {
            let path = ScimPath::parse(&format!("{key}:{attribute_name}"))?;
            let attribute = attribute_for_scim_path(target, registry, &path)?;
            let exists = values_at_scim_path(target, Some(registry), &path)?.is_some();
            enforce_attribute_mutability(attribute, path.as_str(), op, exists)?;
        }
        return Ok(());
    }

    let path = ScimPath::parse(key)?;
    let attribute = attribute_for_scim_path(target, registry, &path)?;
    enforce_attribute_mutability(attribute, key, op, target.get(key).is_some())?;
    Ok(())
}

fn protected_path_component(path: &ScimPath) -> Option<String> {
    path.json_components()
        .into_iter()
        .next()
        .filter(|component| is_protected_component(component))
}

fn is_protected_component(component: &str) -> bool {
    matches!(
        component.to_ascii_lowercase().as_str(),
        "id" | "meta" | "schemas" | "groups"
    )
}

pub(super) fn ensure_mutable_added_value(
    attribute: Option<&SchemaAttribute>,
    value: &Value,
    path: &str,
) -> Result<(), ScimError> {
    let Some(attribute) = attribute else {
        return Ok(());
    };
    ensure_complex_value_mutability(attribute, value, ComplexWrite::Create, path)
}

pub(super) fn ensure_mutable_merged_value(
    attribute: Option<&SchemaAttribute>,
    existing: &Value,
    value: &Value,
    path: &str,
) -> Result<(), ScimError> {
    let Some(attribute) = attribute else {
        return Ok(());
    };
    ensure_complex_value_mutability(attribute, value, ComplexWrite::Merge { existing }, path)
}

pub(super) fn ensure_mutable_replaced_value(
    attribute: Option<&SchemaAttribute>,
    existing: Option<&Value>,
    value: &Value,
    path: &str,
) -> Result<(), ScimError> {
    let Some(attribute) = attribute else {
        return Ok(());
    };
    ensure_complex_value_mutability(attribute, value, ComplexWrite::Replace { existing }, path)
}

fn enforce_attribute_mutability(
    attribute: &SchemaAttribute,
    path: &str,
    op: PatchOp,
    exists: bool,
) -> Result<(), ScimError> {
    match attribute.mutability {
        Mutability::ReadOnly => Err(ScimError::mutability(format!(
            "{path} is readOnly and cannot be mutated by PATCH"
        ))),
        Mutability::Immutable if !matches!(op, PatchOp::Add) || exists => {
            Err(ScimError::mutability(format!(
                "{path} is immutable and cannot be modified by PATCH"
            )))
        }
        Mutability::ReadWrite | Mutability::WriteOnly | Mutability::Immutable => Ok(()),
    }
}

#[derive(Clone, Copy)]
enum ComplexWrite<'a> {
    Create,
    Merge { existing: &'a Value },
    Replace { existing: Option<&'a Value> },
}

fn ensure_complex_value_mutability(
    attribute: &SchemaAttribute,
    value: &Value,
    mode: ComplexWrite<'_>,
    path: &str,
) -> Result<(), ScimError> {
    if attribute.attribute_type != AttributeType::Complex {
        return Ok(());
    }

    if attribute.multi_valued {
        return ensure_multi_valued_complex_mutability(attribute, value, mode, path);
    }

    ensure_single_complex_mutability(attribute, value, mode, path)
}

fn ensure_multi_valued_complex_mutability(
    attribute: &SchemaAttribute,
    value: &Value,
    mode: ComplexWrite<'_>,
    path: &str,
) -> Result<(), ScimError> {
    match mode {
        ComplexWrite::Create => {
            if let Some(values) = value.as_array() {
                for item in values {
                    ensure_single_complex_mutability(attribute, item, ComplexWrite::Create, path)?;
                }
            } else {
                ensure_single_complex_mutability(attribute, value, ComplexWrite::Create, path)?;
            }
        }
        ComplexWrite::Merge { existing } => {
            if existing.is_array() {
                ensure_multi_valued_complex_mutability(
                    attribute,
                    value,
                    ComplexWrite::Replace {
                        existing: Some(existing),
                    },
                    path,
                )?;
            } else {
                ensure_single_complex_mutability(attribute, value, mode, path)?;
            }
        }
        ComplexWrite::Replace { existing } => {
            let existing_values = existing.and_then(Value::as_array);
            if let Some(values) = value.as_array() {
                for (index, item) in values.iter().enumerate() {
                    ensure_single_complex_mutability(
                        attribute,
                        item,
                        ComplexWrite::Replace {
                            existing: existing_values.and_then(|values| values.get(index)),
                        },
                        path,
                    )?;
                }
                if let Some(existing_values) = existing_values {
                    for item in existing_values.iter().skip(values.len()) {
                        ensure_protected_descendants_preserved(attribute, Some(item), path)?;
                    }
                }
            } else {
                ensure_single_complex_mutability(
                    attribute,
                    value,
                    ComplexWrite::Replace {
                        existing: existing_values
                            .and_then(|values| values.first())
                            .or(existing),
                    },
                    path,
                )?;
                if let Some(existing_values) = existing_values {
                    for item in existing_values.iter().skip(1) {
                        ensure_protected_descendants_preserved(attribute, Some(item), path)?;
                    }
                }
            }
        }
    }
    Ok(())
}

fn ensure_single_complex_mutability(
    attribute: &SchemaAttribute,
    value: &Value,
    mode: ComplexWrite<'_>,
    path: &str,
) -> Result<(), ScimError> {
    let Some(object) = value.as_object() else {
        if let ComplexWrite::Replace { existing } = mode {
            ensure_protected_descendants_preserved(attribute, existing, path)?;
        }
        return Ok(());
    };

    let existing_object = match mode {
        ComplexWrite::Create => None,
        ComplexWrite::Merge { existing }
        | ComplexWrite::Replace {
            existing: Some(existing),
        } => existing.as_object(),
        ComplexWrite::Replace { existing: None } => None,
    };

    for sub_attribute in &attribute.sub_attributes {
        let sub_path = format!("{path}.{}", sub_attribute.name);
        let existing = existing_object
            .and_then(|object| object.get(&sub_attribute.name))
            .filter(|value| !value.is_null());

        if let Some(value) = object.get(&sub_attribute.name) {
            ensure_present_sub_attribute_mutability(
                sub_attribute,
                value,
                existing,
                mode,
                &sub_path,
            )?;
        } else if matches!(mode, ComplexWrite::Replace { .. }) {
            ensure_protected_descendants_preserved(sub_attribute, existing, &sub_path)?;
        }
    }

    Ok(())
}

fn ensure_present_sub_attribute_mutability(
    attribute: &SchemaAttribute,
    value: &Value,
    existing: Option<&Value>,
    mode: ComplexWrite<'_>,
    path: &str,
) -> Result<(), ScimError> {
    match attribute.mutability {
        Mutability::ReadOnly => {
            return Err(ScimError::mutability(format!(
                "{path} is readOnly and cannot be mutated by PATCH"
            )));
        }
        Mutability::Immutable => match mode {
            ComplexWrite::Create => {}
            ComplexWrite::Merge { .. } if existing.is_none() => {}
            ComplexWrite::Merge { .. } | ComplexWrite::Replace { .. } => {
                return Err(ScimError::mutability(format!(
                    "{path} is immutable and cannot be modified by PATCH"
                )));
            }
        },
        Mutability::ReadWrite | Mutability::WriteOnly => {}
    }

    if attribute.attribute_type == AttributeType::Complex {
        let child_mode = match mode {
            ComplexWrite::Create => ComplexWrite::Create,
            ComplexWrite::Merge { .. } => {
                if existing.is_some() {
                    ComplexWrite::Replace { existing }
                } else {
                    ComplexWrite::Create
                }
            }
            ComplexWrite::Replace { .. } => ComplexWrite::Replace { existing },
        };
        ensure_complex_value_mutability(attribute, value, child_mode, path)?;
    }

    Ok(())
}

fn ensure_protected_descendants_preserved(
    attribute: &SchemaAttribute,
    existing: Option<&Value>,
    path: &str,
) -> Result<(), ScimError> {
    let Some(existing) = existing.filter(|value| !value.is_null()) else {
        return Ok(());
    };

    match attribute.mutability {
        Mutability::ReadOnly => {
            return Err(ScimError::mutability(format!(
                "{path} is readOnly and cannot be removed by PATCH"
            )));
        }
        Mutability::Immutable => {
            return Err(ScimError::mutability(format!(
                "{path} is immutable and cannot be removed by PATCH"
            )));
        }
        Mutability::ReadWrite | Mutability::WriteOnly => {}
    }

    if attribute.attribute_type != AttributeType::Complex {
        return Ok(());
    }

    if attribute.multi_valued {
        if let Some(values) = existing.as_array() {
            for item in values {
                ensure_protected_complex_item_descendants_preserved(attribute, item, path)?;
            }
        } else {
            ensure_protected_complex_item_descendants_preserved(attribute, existing, path)?;
        }
        return Ok(());
    }

    ensure_protected_complex_item_descendants_preserved(attribute, existing, path)
}

fn ensure_protected_complex_item_descendants_preserved(
    attribute: &SchemaAttribute,
    existing: &Value,
    path: &str,
) -> Result<(), ScimError> {
    let Some(object) = existing.as_object() else {
        return Ok(());
    };

    for sub_attribute in &attribute.sub_attributes {
        let sub_path = format!("{path}.{}", sub_attribute.name);
        let existing = object
            .get(&sub_attribute.name)
            .filter(|value| !value.is_null());
        ensure_protected_descendants_preserved(sub_attribute, existing, &sub_path)?;
    }

    Ok(())
}
