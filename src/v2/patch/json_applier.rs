//! JSON PATCH applier for SCIM PatchOp semantics.

mod filtered;
mod json_value;
mod mutability;
mod primary;
mod schema_lookup;

use serde_json::Value;

use crate::v2::{
    error::{OperationContext, OperationPhase, PatchError},
    PatchOp, PatchPath, PatchRequest, SchemaRegistry, ScimError, ScimLimits, ScimPath,
};

use super::error::{
    invariant, malformed_target, operation_context, resource_value_failure, target_absent,
    wrap_operation,
};

use self::{
    filtered::{remove_filtered_path, set_filtered_path},
    json_value::{merge_value_object, parent_object_mut, value_as_array},
    mutability::{
        ensure_mutable_added_value, ensure_mutable_merged_value, ensure_mutable_object_entry,
        ensure_mutable_path, ensure_mutable_replaced_value,
    },
    primary::{clear_primary_flags, incoming_primary_count, supports_primary_normalization},
    schema_lookup::{attribute_for_patch_path, json_components_for_patch_path},
};

/// Applies a PATCH request to JSON atomically.
///
/// When a schema registry is supplied, the patched resource is validated before
/// it is committed back to the target.
pub fn apply_json(
    target: &mut Value,
    patch: PatchRequest,
    limits: ScimLimits,
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    let mut patched = target.clone();
    apply_json_operations(&mut patched, patch, limits, registry)?;
    if let Some(registry) = registry {
        registry
            .validate_resource(&patched)
            .map_err(|source| PatchError::ResultValidation {
                source: Box::new(source),
            })?;
    }
    *target = patched;
    Ok(())
}

fn apply_json_operations(
    target: &mut Value,
    patch: PatchRequest,
    limits: ScimLimits,
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    if patch.operations.len() > limits.max_patch_operations {
        return Err(PatchError::LimitExceeded {
            actual: patch.operations.len(),
            maximum: limits.max_patch_operations,
        }
        .into());
    }

    for (index, operation) in patch.operations.into_iter().enumerate() {
        let context = operation_context(
            index,
            operation.op,
            OperationPhase::Apply,
            operation.path.as_ref(),
        );
        let result = (|| {
            if let Some(path) = &operation.path {
                ensure_mutable_path(target, path, operation.op, registry)?;
                if matches!(operation.op, PatchOp::Add | PatchOp::Replace) {
                    ensure_extension_schema_for_patch_path(target, path, registry)?;
                }
            }

            match operation.op {
                PatchOp::Add => add(
                    target,
                    operation.path.as_ref(),
                    operation.value,
                    registry,
                    &context,
                ),
                PatchOp::Replace => replace(
                    target,
                    operation.path.as_ref(),
                    operation.value,
                    registry,
                    &context,
                ),
                PatchOp::Remove => remove(target, operation.path.as_ref(), registry, &context),
            }
        })();
        if let Err(source) = result {
            return Err(wrap_operation(context, source));
        }
    }

    Ok(())
}

fn add(
    target: &mut Value,
    path: Option<&PatchPath>,
    value: Option<Value>,
    registry: Option<&SchemaRegistry>,
    context: &OperationContext,
) -> Result<(), ScimError> {
    let value = value.ok_or_else(|| resource_value_failure("Operations.value"))?;
    match path {
        Some(path) => set_path(target, path, value, SetMode::Add, registry, context),
        None => merge_object(target, value, PatchOp::Add, registry, context),
    }
}

fn replace(
    target: &mut Value,
    path: Option<&PatchPath>,
    value: Option<Value>,
    registry: Option<&SchemaRegistry>,
    context: &OperationContext,
) -> Result<(), ScimError> {
    let value = value.ok_or_else(|| resource_value_failure("Operations.value"))?;
    match path {
        Some(path) => set_path(target, path, value, SetMode::Replace, registry, context),
        None => merge_object(target, value, PatchOp::Replace, registry, context),
    }
}

fn remove(
    target: &mut Value,
    path: Option<&PatchPath>,
    registry: Option<&SchemaRegistry>,
    context: &OperationContext,
) -> Result<(), ScimError> {
    let path = path.ok_or_else(|| resource_value_failure("Operations.path"))?;
    remove_path(target, path, registry, context)
}

#[derive(Debug, Clone, Copy)]
enum SetMode {
    Add,
    Replace,
}

fn merge_object(
    target: &mut Value,
    value: Value,
    op: PatchOp,
    registry: Option<&SchemaRegistry>,
    context: &OperationContext,
) -> Result<(), ScimError> {
    for (key, value) in value
        .as_object()
        .ok_or_else(|| resource_value_failure("Operations.value"))?
    {
        ensure_mutable_object_entry(target, key, value, op, registry)?;
    }

    let value = value
        .as_object()
        .ok_or_else(|| resource_value_failure("Operations.value"))?;

    for (key, value) in value {
        apply_pathless_object_entry(target, key, value.clone(), op, registry, context)?;
    }
    Ok(())
}

fn apply_pathless_object_entry(
    target: &mut Value,
    key: &str,
    value: Value,
    op: PatchOp,
    registry: Option<&SchemaRegistry>,
    context: &OperationContext,
) -> Result<(), ScimError> {
    if !key.starts_with("urn:") && (matches!(op, PatchOp::Add) || registry.is_some()) {
        let path = PatchPath {
            base: ScimPath::parse(key)?,
            filter: None,
            sub_attr: None,
        };
        let mode = if matches!(op, PatchOp::Add) {
            SetMode::Add
        } else {
            SetMode::Replace
        };
        return set_path(target, &path, value, mode, registry, context);
    }

    if key.starts_with("urn:") {
        if matches!(op, PatchOp::Add | PatchOp::Replace) && registry.is_some() && value.is_object()
        {
            let mode = if matches!(op, PatchOp::Add) {
                SetMode::Add
            } else {
                SetMode::Replace
            };
            return set_pathless_extension_attributes(target, key, value, mode, registry, context);
        }
        if matches!(op, PatchOp::Add) {
            return merge_top_level_object_entry(target, key, value);
        }
    }

    let target = target
        .as_object_mut()
        .ok_or_else(|| malformed_target("PATCH target must be a JSON object"))?;
    target.insert(key.to_owned(), value);
    Ok(())
}

fn set_pathless_extension_attributes(
    target: &mut Value,
    urn: &str,
    value: Value,
    mode: SetMode,
    registry: Option<&SchemaRegistry>,
    context: &OperationContext,
) -> Result<(), ScimError> {
    let (Some(_), Some(object)) = (registry, value.as_object()) else {
        return merge_top_level_object_entry(target, urn, value);
    };

    ensure_extension_schema_urn(target, urn, registry)?;
    for (attribute_name, attribute_value) in object {
        let path = PatchPath {
            base: ScimPath::parse(&format!("{urn}:{attribute_name}"))?,
            filter: None,
            sub_attr: None,
        };
        set_path(
            target,
            &path,
            attribute_value.clone(),
            mode,
            registry,
            context,
        )?;
    }
    Ok(())
}

fn ensure_extension_schema_for_patch_path(
    target: &mut Value,
    path: &PatchPath,
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    let Some(schema) = schema_urn_for_path(&path.base) else {
        return Ok(());
    };
    ensure_extension_schema_urn(target, &schema, registry)
}

fn ensure_extension_schema_urn(
    target: &mut Value,
    urn: &str,
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    let Some(registry) = registry else {
        return Ok(());
    };
    if registry.is_top_level_resource_schema(urn) || !registry.contains(urn) {
        return Ok(());
    }

    let schemas = target
        .get_mut("schemas")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| malformed_target("schema-aware PATCH requires resource schemas"))?;
    for schema in schemas.iter() {
        let Some(value) = schema.as_str() else {
            return Err(malformed_target(
                "schemas entries must be strings for schema-aware PATCH",
            ));
        };
        if value == urn {
            return Ok(());
        }
    }
    schemas.push(Value::String(urn.to_owned()));
    Ok(())
}

fn schema_urn_for_path(path: &ScimPath) -> Option<String> {
    path.schema_components()
        .into_iter()
        .next()
        .filter(|component| component.starts_with("urn:"))
}

fn merge_top_level_object_entry(
    target: &mut Value,
    key: &str,
    value: Value,
) -> Result<(), ScimError> {
    let target = target
        .as_object_mut()
        .ok_or_else(|| malformed_target("PATCH target must be a JSON object"))?;
    match target.get_mut(key) {
        Some(existing) if existing.is_object() && value.is_object() => {
            merge_value_object(existing, &value)
        }
        Some(_) | None => {
            target.insert(key.to_owned(), value);
            Ok(())
        }
    }
}

fn set_path(
    target: &mut Value,
    path: &PatchPath,
    value: Value,
    mode: SetMode,
    registry: Option<&SchemaRegistry>,
    context: &OperationContext,
) -> Result<(), ScimError> {
    if let Some(filter) = &path.filter {
        return set_filtered_path(target, path, filter, value, mode, registry, context);
    }

    let components = json_components_for_patch_path(target, registry, path)?;
    let attribute = match registry {
        Some(registry) => Some(attribute_for_patch_path(target, registry, path)?),
        None => None,
    };
    let multi_valued = attribute.is_some_and(|attribute| attribute.multi_valued);
    let normalizes_primary = attribute.is_some_and(supports_primary_normalization);
    let (parent, last) = parent_object_mut(target, &components, true, Some(context))?;
    match set_action(mode, parent.get(&last), multi_valued, value.is_object()) {
        SetAction::AppendArray => {
            ensure_mutable_added_value(attribute, &value, path.base.as_str())?;
            let Some(Value::Array(values)) = parent.get_mut(&last) else {
                return Err(invariant("PATCH append target changed unexpectedly"));
            };
            if normalizes_primary && incoming_primary_count(&value) == 1 {
                clear_primary_flags(values);
            }
            if let Value::Array(new_values) = value {
                values.extend(new_values);
            } else {
                values.push(value);
            }
        }
        SetAction::MergeObject => {
            let Some(existing) = parent.get(&last) else {
                return Err(invariant("PATCH merge target changed unexpectedly"));
            };
            ensure_mutable_merged_value(attribute, existing, &value, path.base.as_str())?;
            let Some(existing) = parent.get_mut(&last) else {
                return Err(invariant("PATCH merge target changed unexpectedly"));
            };
            merge_value_object(existing, &value)?;
        }
        SetAction::InsertWrappedArray => {
            ensure_mutable_added_value(attribute, &value, path.base.as_str())?;
            parent.insert(last, value_as_array(value));
        }
        SetAction::InsertValue => {
            ensure_mutable_replaced_value(
                attribute,
                parent.get(&last),
                &value,
                path.base.as_str(),
            )?;
            parent.insert(last, value);
        }
    }
    Ok(())
}

fn remove_path(
    target: &mut Value,
    path: &PatchPath,
    registry: Option<&SchemaRegistry>,
    context: &OperationContext,
) -> Result<(), ScimError> {
    if let Some(filter) = &path.filter {
        return remove_filtered_path(target, path, filter, registry, context);
    }

    let components = json_components_for_patch_path(target, registry, path)?;
    let (parent, last) = parent_object_mut(target, &components, false, Some(context))?;
    if parent.remove(&last).is_none() {
        return Err(target_absent(context));
    }
    Ok(())
}

#[derive(Debug, Clone, Copy)]
enum SetAction {
    AppendArray,
    MergeObject,
    InsertWrappedArray,
    InsertValue,
}

fn set_action(
    mode: SetMode,
    existing: Option<&Value>,
    multi_valued: bool,
    incoming_is_object: bool,
) -> SetAction {
    match (mode, existing) {
        (SetMode::Add, Some(Value::Array(_))) => SetAction::AppendArray,
        (SetMode::Add, Some(existing)) if existing.is_object() && incoming_is_object => {
            SetAction::MergeObject
        }
        (SetMode::Add, None) if multi_valued => SetAction::InsertWrappedArray,
        (SetMode::Add | SetMode::Replace, Some(_) | None) => SetAction::InsertValue,
    }
}
