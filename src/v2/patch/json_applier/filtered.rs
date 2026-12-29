//! Filtered multi-valued PATCH removal.

use serde_json::Value;

use crate::v2::{
    error::OperationContext, filter::evaluate::evaluate_item, Filter, PatchPath, SchemaRegistry,
    ScimError,
};

use super::{
    super::error::{malformed_target, target_absent},
    json_value::value_at_components_mut,
    schema_lookup::{
        attribute_for_scim_path, ensure_list_location, json_components_for_patch_path,
    },
};

pub(super) fn remove_filtered_path(
    target: &mut Value,
    path: &PatchPath,
    filter: &Filter,
    registry: Option<&SchemaRegistry>,
    context: &OperationContext,
) -> Result<bool, ScimError> {
    let attribute = match registry {
        Some(registry) => Some(attribute_for_scim_path(target, registry, &path.base)?),
        None => None,
    };
    let components = json_components_for_patch_path(target, registry, path)?;
    let Some(base) =
        value_at_components_mut(target, &components, context)?.filter(|base| !base.is_null())
    else {
        let registry = registry.ok_or_else(|| target_absent(context))?;
        ensure_list_location(target, registry, &path.base)?;
        return Ok(false);
    };
    let items = base
        .as_array_mut()
        .ok_or_else(|| malformed_target("filtered PATCH path target must be an array"))?;

    if let Some(sub_attr) = &path.sub_attribute {
        let mut matched = false;
        let mut removed = false;
        for item in items {
            if evaluate_item(filter, item, &path.base, attribute)? {
                matched = true;
                if let Some(object) = item.as_object_mut() {
                    removed |= object.remove(sub_attr).is_some();
                }
            }
        }
        if matched && !removed {
            return Err(target_absent(context));
        }
        Ok(removed)
    } else {
        let had_items = !items.is_empty();
        let mut kept = Vec::with_capacity(items.len());
        for item in std::mem::take(items) {
            if evaluate_item(filter, &item, &path.base, attribute)? {
                continue;
            }
            kept.push(item);
        }
        *items = kept;
        Ok(had_items && items.is_empty())
    }
}
