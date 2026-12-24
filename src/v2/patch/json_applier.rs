//! JSON PATCH applier for SCIM PatchOp semantics.

mod filtered;
mod json_value;
mod multi_valued;
mod mutability;
mod schema_lookup;

use serde_json::{Map, Value};

use crate::v2::{
    error::{MutabilityRule, OperationContext, OperationPhase},
    PatchOp, PatchOperation, PatchPath, SchemaRegistry, ScimError, ScimPath, CORE_GROUP_SCHEMA,
};

use super::error::{
    invariant, malformed_target, mutability_failure, operation_context, path_failure,
    resource_value_failure, target_absent, wrap_operation,
};

use self::{
    filtered::{remove_filtered_path, set_filtered_path},
    json_value::{merge_value_object, parent_object_mut},
    multi_valued::{add_values, into_values, ValueIdentity},
    mutability::{
        ensure_mutable_added_value, ensure_mutable_merged_value, ensure_mutable_object_entry,
        ensure_mutable_path, ensure_mutable_replaced_value,
    },
    schema_lookup::{attribute_for_patch_path, json_components_for_patch_path},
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
                    operation.value.clone(),
                    registry,
                    &context,
                ),
                PatchOp::Replace => replace(
                    target,
                    operation.path.as_ref(),
                    operation.value.clone(),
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
    let mode = if matches!(op, PatchOp::Add) {
        SetMode::Add
    } else {
        SetMode::Replace
    };
    if let Some(registry) = registry.filter(|_| key.starts_with("urn:")) {
        if let Value::Object(attributes) = value {
            return set_pathless_extension_attributes(
                target, key, attributes, mode, registry, context,
            );
        }
        target
            .as_object_mut()
            .ok_or_else(|| malformed_target("PATCH target must be a JSON object"))?
            .insert(key.to_owned(), value);
        return Ok(());
    }

    let path = PatchPath {
        base: ScimPath::parse(key)?,
        filter: None,
        sub_attribute: None,
    };
    set_path(target, &path, value, mode, registry, context)
}

fn set_pathless_extension_attributes(
    target: &mut Value,
    urn: &str,
    attributes: Map<String, Value>,
    mode: SetMode,
    registry: &SchemaRegistry,
    context: &OperationContext,
) -> Result<(), ScimError> {
    ensure_extension_schema_urn(target, urn, Some(registry))?;
    for (attribute_name, attribute_value) in attributes {
        let path = PatchPath {
            base: ScimPath::parse(&format!("{urn}:{attribute_name}"))?,
            filter: None,
            sub_attribute: None,
        };
        set_path(
            target,
            &path,
            attribute_value,
            mode,
            Some(registry),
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

fn add_schemas(
    target: &mut Value,
    value: Value,
    registry: &SchemaRegistry,
) -> Result<(), ScimError> {
    let declared = target
        .get_mut("schemas")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| malformed_target("schema-aware PATCH requires resource schemas"))?;
    for schema in into_values(value) {
        if declared.contains(&schema) {
            continue;
        }
        let applies = schema.as_str().is_some_and(|extension| {
            declared
                .iter()
                .filter_map(Value::as_str)
                .any(|resource| registry.resource_type_allows_extension(resource, extension))
        });
        if !applies {
            return Err(resource_value_failure("schemas"));
        }
        declared.push(schema);
    }
    Ok(())
}

fn set_path(
    target: &mut Value,
    path: &PatchPath,
    value: Value,
    mode: SetMode,
    registry: Option<&SchemaRegistry>,
    context: &OperationContext,
) -> Result<(), ScimError> {
    let components = json_components_for_patch_path(target, registry, path)?;
    if registry.is_none() && components[0].starts_with("urn:") {
        return Err(path_failure(
            "schema-free PATCH cannot write extension attributes",
        ));
    }
    if let Some(filter) = &path.filter {
        return set_filtered_path(target, path, filter, value, mode, registry, context);
    }
    if let Some(registry) = registry.filter(|_| components == ["schemas"]) {
        return match mode {
            SetMode::Add => add_schemas(target, value, registry),
            SetMode::Replace => Err(mutability_failure("schemas", MutabilityRule::ReadOnly)),
        };
    }

    let attribute = match registry {
        Some(registry) => Some(attribute_for_patch_path(target, registry, path)?),
        None => None,
    };
    let multi_valued =
        attribute.map_or_else(|| value.is_array(), |attribute| attribute.multi_valued);
    let identity = if components == ["members"] && is_group(target) {
        ValueIdentity::GroupMember(attribute)
    } else {
        ValueIdentity::Content(attribute)
    };
    let (parent, last) = parent_object_mut(target, &components, true, Some(context))?;
    let existing = parent.get(&last).filter(|existing| !existing.is_null());
    match set_action(mode, existing, multi_valued, value.is_object()) {
        SetAction::AppendArray => {
            ensure_mutable_added_value(attribute, &value, path.base.as_str())?;
            let Some(Value::Array(values)) = parent.get_mut(&last) else {
                return Err(invariant("PATCH append target changed unexpectedly"));
            };
            add_values(values, into_values(value), identity, path.base.as_str())?;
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
        SetAction::InsertArray => {
            ensure_mutable_added_value(attribute, &value, path.base.as_str())?;
            let mut values = Vec::new();
            add_values(
                &mut values,
                into_values(value),
                identity,
                path.base.as_str(),
            )?;
            parent.insert(last, Value::Array(values));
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

/// Schema-free resources without `schemas` count as groups by their `members`.
fn is_group(target: &Value) -> bool {
    target
        .get("schemas")
        .and_then(Value::as_array)
        .is_none_or(|schemas| schemas.iter().any(|schema| schema == CORE_GROUP_SCHEMA))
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
    InsertArray,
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
        (SetMode::Add, None) if multi_valued => SetAction::InsertArray,
        (SetMode::Add | SetMode::Replace, Some(_) | None) => SetAction::InsertValue,
    }
}
