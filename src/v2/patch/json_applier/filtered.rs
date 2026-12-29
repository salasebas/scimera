//! Values that a PATCH filter selects.

use serde_json::{json, Value};

use crate::v2::{
    error::OperationContext,
    filter::evaluate::evaluate_item,
    schema::{AttributeType, SchemaAttribute},
    Filter, PatchPath, SchemaRegistry, ScimError,
};

use super::{
    super::error::target_absent,
    json_value::{shape_mismatch, value_at_steps_mut},
    schema_lookup::{ensure_list_location, item_attribute, Step},
};

pub(super) fn remove_filtered_path(
    target: &mut Value,
    path: &PatchPath,
    steps: &[Step<'_>],
    filter: &Filter,
    registry: Option<&SchemaRegistry>,
    context: &OperationContext,
) -> Result<bool, ScimError> {
    let attribute = steps.last().and_then(|step| step.attribute);
    let Some(base) =
        value_at_steps_mut(target, steps, registry, context)?.filter(|base| !base.is_null())
    else {
        let registry = registry.ok_or_else(|| target_absent(context))?;
        ensure_list_location(target, registry, &path.base)?;
        return Ok(false);
    };
    let items = base.as_array_mut().ok_or_else(|| {
        shape_mismatch(
            registry,
            context,
            "filtered PATCH path target must be an array",
        )
    })?;
    let matched = matching_items(items, filter, attribute)?;

    if let Some(sub_attr) = &path.sub_attribute {
        let mut removed = false;
        for item in selected(items, &matched) {
            if let Some(object) = item.as_object_mut() {
                removed |= object.remove(sub_attr).is_some();
            }
        }
        if matched.contains(&true) && !removed {
            return Err(target_absent(context));
        }
        Ok(removed)
    } else {
        let had_items = !items.is_empty();
        remove_selected(items, &matched);
        Ok(had_items && items.is_empty())
    }
}

/// RFC 7644 section 3.5.2.2 lets a filter compare the `value` of any
/// multi-valued attribute. A primitive item is its own `value`.
pub(super) fn matching_items(
    items: &[Value],
    filter: &Filter,
    attribute: Option<&SchemaAttribute>,
) -> Result<Vec<bool>, ScimError> {
    let holds_objects =
        attribute.map(|attribute| attribute.attribute_type == AttributeType::Complex);
    let attribute = attribute.map(item_attribute);
    items
        .iter()
        .map(|item| {
            if holds_objects.unwrap_or(item.is_object()) {
                evaluate_item(filter, item, attribute.as_deref())
            } else {
                evaluate_item(filter, &json!({ "value": item }), attribute.as_deref())
            }
        })
        .collect()
}

pub(super) fn selected<'a>(
    items: &'a mut [Value],
    matched: &'a [bool],
) -> impl Iterator<Item = &'a mut Value> {
    items
        .iter_mut()
        .zip(matched)
        .filter_map(|(item, matched)| matched.then_some(item))
}

pub(super) fn remove_selected(items: &mut Vec<Value>, matched: &[bool]) {
    let mut matched = matched.iter();
    items.retain(|_| matched.next() != Some(&true));
}
