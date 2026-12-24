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
    malformed_target, operation_context, path_failure, resource_value_failure, target_absent,
    wrap_operation,
};

use self::{
    filtered::remove_filtered_path,
    json_value::value_at_components_mut,
    mutability::ensure_removable_path,
    schema_lookup::json_components_for_patch_path,
    write::{StoredItems, Writer},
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
        let result = match operation.op {
            PatchOp::Add => write(target, operation, StoredItems::Keep, registry, &context),
            PatchOp::Replace => write(target, operation, StoredItems::Discard, registry, &context),
            PatchOp::Remove => remove(target, operation.path.as_ref(), registry, &context),
        };
        if let Err(source) = result {
            return Err(wrap_operation(context, source));
        }
    }

    Ok(())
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
    let path = path.ok_or_else(|| resource_value_failure("Operations.path"))?;
    ensure_removable_path(target, path, registry)?;
    remove_path(target, path, registry, context)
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
    let (last, parents) = components
        .split_last()
        .ok_or_else(|| path_failure("path cannot be empty"))?;
    let parent = value_at_components_mut(target, parents)
        .ok_or_else(|| target_absent(context))?
        .as_object_mut()
        .ok_or_else(|| malformed_target("PATCH path parent is not an object"))?;
    if parent.remove(last).is_none() {
        return Err(target_absent(context));
    }
    Ok(())
}
