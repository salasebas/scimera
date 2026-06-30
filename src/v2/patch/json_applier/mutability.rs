//! Mutability enforcement helpers for schema-aware PATCH operations.

use serde_json::Value;

use crate::v2::{
    schema::{AttributeType, Mutability, SchemaAttribute},
    PatchOp, PatchPath, SchemaRegistry, ScimError, ScimPath,
};

use super::schema_lookup::{
    attribute_for_patch_path, attribute_for_scim_path, values_at_patch_path,
};

pub(super) fn ensure_mutable_path(
    target: &Value,
    path: &PatchPath,
    op: PatchOp,
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    let first = path
        .base
        .as_str()
        .split('.')
        .next()
        .unwrap_or_else(|| path.base.as_str())
        .trim();
    if matches!(first, "id" | "meta" | "schemas" | "groups") {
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
                if !matches!(op, PatchOp::Add) || values_at_patch_path(target, path).is_some() =>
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
    if matches!(key, "id" | "meta" | "schemas" | "groups") {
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
            let exists = target
                .get(key)
                .and_then(Value::as_object)
                .is_some_and(|extension| extension.contains_key(attribute_name));
            enforce_attribute_mutability(attribute, path.as_str(), op, exists)?;
        }
        return Ok(());
    }

    let path = ScimPath::parse(key)?;
    let attribute = attribute_for_scim_path(target, registry, &path)?;
    enforce_attribute_mutability(attribute, key, op, target.get(key).is_some())?;
    Ok(())
}

pub(super) fn ensure_mutable_attribute_value(
    attribute: &SchemaAttribute,
    path: &str,
    value: &Value,
    op: PatchOp,
    existing: Option<&Value>,
) -> Result<(), ScimError> {
    if attribute.attribute_type != AttributeType::Complex {
        return Ok(());
    }

    if attribute.multi_valued {
        if let Some(values) = value.as_array() {
            let existing_values = existing.and_then(Value::as_array);
            for (index, item) in values.iter().enumerate() {
                ensure_mutable_complex_item(
                    attribute,
                    path,
                    item,
                    op,
                    existing_values.and_then(|values| values.get(index)),
                )?;
            }
            return Ok(());
        }
    }

    ensure_mutable_complex_item(attribute, path, value, op, existing)
}

pub(super) fn ensure_mutable_complex_item(
    attribute: &SchemaAttribute,
    path: &str,
    value: &Value,
    op: PatchOp,
    existing: Option<&Value>,
) -> Result<(), ScimError> {
    let Some(object) = value.as_object() else {
        return Ok(());
    };

    for (key, value) in object {
        let Some(sub_attribute) = attribute
            .sub_attributes
            .iter()
            .find(|candidate| candidate.name == *key)
        else {
            continue;
        };
        let sub_path = format!("{path}.{key}");
        let existing = existing
            .and_then(Value::as_object)
            .and_then(|object| object.get(key));
        enforce_attribute_mutability(sub_attribute, &sub_path, op, existing.is_some())?;
        ensure_mutable_attribute_value(sub_attribute, &sub_path, value, op, existing)?;
    }

    Ok(())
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
