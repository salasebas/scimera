//! JSON PATCH applier for SCIM PatchOp semantics.

mod filtered;
mod json_value;
mod multi_valued;
mod mutability;
mod schema_lookup;
mod write;

use serde_json::Value;

use crate::v2::{
    error::{OperationContext, OperationPhase},
    PatchOp, PatchOperation, PatchPath, SchemaRegistry, ScimError,
};

use super::error::{
    approved_path_metadata, malformed_target, mutability_failure, operation_context, path_failure,
    required_failure, resource_value_failure, target_absent, wrap_operation,
};

use self::{
    filtered::remove_filtered_path,
    json_value::{shape_mismatch, value_at_steps_mut},
    mutability::removable_attribute,
    schema_lookup::{ensure_schema_applies, resolve_steps},
    write::{protection, StoredItems, Writer},
};

pub(super) fn apply_operations(
    target: &mut Value,
    operations: &[PatchOperation],
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    for (index, operation) in operations.iter().enumerate() {
        let context = operation_context(
            index,
            operation.op,
            OperationPhase::Apply,
            operation.path.as_ref(),
        );
        let result = ensure_resource(target).and_then(|()| match operation.op {
            PatchOp::Add => write(target, operation, StoredItems::Keep, registry, &context),
            PatchOp::Replace => write(target, operation, StoredItems::Discard, registry, &context),
            PatchOp::Remove => remove(target, operation.path.as_ref(), registry, &context),
        });
        if let Err(source) = result {
            return Err(wrap_operation(context, source));
        }
    }

    Ok(())
}

fn ensure_resource(target: &Value) -> Result<(), ScimError> {
    if target.is_object() || target.is_null() {
        return Ok(());
    }
    Err(malformed_target("PATCH target must be an object"))
}

fn write(
    target: &mut Value,
    operation: &PatchOperation,
    stored_items: StoredItems,
    registry: Option<&SchemaRegistry>,
    context: &OperationContext,
) -> Result<(), ScimError> {
    let value = operation
        .value
        .clone()
        .ok_or_else(|| resource_value_failure("Operations.value"))?;
    Writer {
        registry,
        context,
        stored_items,
    }
    .write_operation(target, operation.path.as_ref(), value)
}

fn remove(
    target: &mut Value,
    path: Option<&PatchPath>,
    registry: Option<&SchemaRegistry>,
    context: &OperationContext,
) -> Result<(), ScimError> {
    let path = path.ok_or_else(|| target_absent(context))?;
    if let (Some(registry), true) = (registry, path.base.is_schema_qualified()) {
        if let Some(urn) = path.base.schema_components().first() {
            ensure_schema_applies(target, registry, urn)?;
        }
    }
    let attribute = removable_attribute(target, path, registry)?;
    let steps = resolve_steps(target, registry, path)?;
    if let Some(rule) = steps
        .iter()
        .find_map(|step| step.attribute.and_then(protection))
    {
        return Err(mutability_failure(path.base.as_str(), rule));
    }
    let (last, parents) = steps
        .split_last()
        .ok_or_else(|| path_failure("path cannot be empty"))?;
    let unassigned = if let Some(filter) = &path.filter {
        remove_filtered_path(target, path, &steps, filter, registry, context)?
    } else {
        value_at_steps_mut(target, parents, registry, context)?
            .filter(|parent| !parent.is_null())
            .ok_or_else(|| target_absent(context))?
            .as_object_mut()
            .ok_or_else(|| shape_mismatch(registry, context, "PATCH path parent is not an object"))?
            .remove(&last.name)
            .ok_or_else(|| target_absent(context))?;
        true
    };
    if unassigned && attribute.is_some_and(|attr| attr.required) {
        return Err(required_failure(approved_path_metadata(path)));
    }
    Ok(())
}
