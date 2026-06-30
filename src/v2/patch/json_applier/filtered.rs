//! Filtered multi-valued PATCH path helpers.

use serde_json::Value;

use crate::v2::{schema::SchemaAttribute, Filter, PatchPath, SchemaRegistry, ScimError};

use super::{
    json_value::{merge_value_object, value_at_components_mut},
    mutability::{ensure_mutable_attribute_value, ensure_mutable_complex_item},
    primary::{clear_primary_flags, filtered_update_sets_primary_true},
    schema_lookup::{attribute_for_patch_path, attribute_for_scim_path},
    SetMode,
};

pub(super) fn set_filtered_path(
    target: &mut Value,
    path: &PatchPath,
    filter: &Filter,
    value: Value,
    mode: SetMode,
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    let attribute = match registry {
        Some(registry) => Some(attribute_for_scim_path(target, registry, &path.base)?),
        None => None,
    };
    let patch_attribute = match registry {
        Some(registry) => Some(attribute_for_patch_path(target, registry, path)?),
        None => None,
    };
    let should_clear_primary = filtered_update_sets_primary_true(attribute, path, &value, mode);
    let components = path.base.json_components();
    let base = value_at_components_mut(target, &components)
        .ok_or_else(|| ScimError::no_target(format!("no target for path {}", path.base)))?;
    let items = base
        .as_array_mut()
        .ok_or_else(|| ScimError::invalid_path("filtered PATCH path must target an array"))?;

    let mut matched = Vec::new();
    for (index, item) in items.iter().enumerate() {
        if filtered_patch_item_matches(filter, item, attribute)? {
            matched.push(index);
        }
    }

    if matched.is_empty() {
        return Err(ScimError::no_target(format!(
            "no target for path {}",
            path.base
        )));
    }

    if should_clear_primary {
        clear_primary_flags(items);
    }

    if let (Some(attribute), None) = (attribute, &path.sub_attr) {
        for index in &matched {
            ensure_mutable_complex_item(
                attribute,
                path.base.as_str(),
                &value,
                mode.patch_op(),
                Some(&items[*index]),
            )?;
        }
    }
    if let (Some(attribute), Some(sub_attr)) = (patch_attribute, &path.sub_attr) {
        let sub_path = format!("{}.{}", path.base, sub_attr);
        for index in &matched {
            let existing = items[*index]
                .as_object()
                .and_then(|object| object.get(sub_attr));
            ensure_mutable_attribute_value(
                attribute,
                &sub_path,
                &value,
                mode.patch_op(),
                existing,
            )?;
        }
    }

    for index in matched {
        let item = &mut items[index];
        if let Some(sub_attr) = &path.sub_attr {
            let object = item
                .as_object_mut()
                .ok_or_else(|| ScimError::invalid_path("filtered item must be an object"))?;
            object.insert(sub_attr.clone(), value.clone());
        } else if matches!(mode, SetMode::Replace) {
            *item = value.clone();
        } else if item.is_object() && value.is_object() {
            merge_value_object(item, &value)?;
        } else {
            *item = value.clone();
        }
    }
    Ok(())
}

pub(super) fn remove_filtered_path(
    target: &mut Value,
    path: &PatchPath,
    filter: &Filter,
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    let attribute = match registry {
        Some(registry) => Some(attribute_for_scim_path(target, registry, &path.base)?),
        None => None,
    };
    let components = path.base.json_components();
    let base = value_at_components_mut(target, &components)
        .ok_or_else(|| ScimError::no_target(format!("no target for path {}", path.base)))?;
    let items = base
        .as_array_mut()
        .ok_or_else(|| ScimError::invalid_path("filtered PATCH path must target an array"))?;

    let before = items.len();
    if let Some(sub_attr) = &path.sub_attr {
        let mut removed = false;
        for item in items {
            if filtered_patch_item_matches(filter, item, attribute)? {
                if let Some(object) = item.as_object_mut() {
                    removed |= object.remove(sub_attr).is_some();
                }
            }
        }
        if !removed {
            return Err(ScimError::no_target(format!(
                "no target for path {}",
                path.base
            )));
        }
    } else {
        let mut kept = Vec::with_capacity(items.len());
        for item in std::mem::take(items) {
            if filtered_patch_item_matches(filter, &item, attribute)? {
                continue;
            }
            kept.push(item);
        }
        *items = kept;
        if items.len() == before {
            return Err(ScimError::no_target(format!(
                "no target for path {}",
                path.base
            )));
        }
    }
    Ok(())
}

fn filtered_patch_item_matches(
    filter: &Filter,
    item: &Value,
    attribute: Option<&SchemaAttribute>,
) -> Result<bool, ScimError> {
    if let Some(attribute) = attribute {
        return crate::v2::filter::evaluate::evaluate_json_with_relative_attribute(
            filter, item, attribute,
        );
    }
    filter.evaluate_json(item)
}
