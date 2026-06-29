//! JSON PATCH applier for SCIM PatchOp semantics.

use serde_json::{Map, Value};

use crate::v2::{
    schema::{AttributeType, Mutability, SchemaAttribute},
    Filter, PatchOp, PatchPath, PatchRequest, SchemaRegistry, ScimError, ScimLimits, ScimPath,
};

/// Applies a PATCH request to JSON.
pub fn apply_json(
    target: &mut Value,
    patch: PatchRequest,
    limits: ScimLimits,
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    if patch.operations.len() > limits.max_patch_operations {
        return Err(ScimError::too_many("PATCH operation limit exceeded"));
    }

    for operation in patch.operations {
        if let Some(path) = &operation.path {
            ensure_mutable_path(target, path, operation.op, registry)?;
        }

        match operation.op {
            PatchOp::Add => add(target, operation.path.as_ref(), operation.value, registry)?,
            PatchOp::Replace => {
                replace(target, operation.path.as_ref(), operation.value, registry)?
            }
            PatchOp::Remove => remove(target, operation.path.as_ref(), registry)?,
        }
    }

    Ok(())
}

fn ensure_mutable_path(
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

fn add(
    target: &mut Value,
    path: Option<&PatchPath>,
    value: Option<Value>,
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    let value = value.ok_or_else(|| ScimError::invalid_value("add requires value"))?;
    match path {
        Some(path) => set_path(target, path, value, SetMode::Add, registry),
        None => merge_object(target, value, PatchOp::Add, registry),
    }
}

fn replace(
    target: &mut Value,
    path: Option<&PatchPath>,
    value: Option<Value>,
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    let value = value.ok_or_else(|| ScimError::invalid_value("replace requires value"))?;
    match path {
        Some(path) => set_path(target, path, value, SetMode::Replace, registry),
        None => merge_object(target, value, PatchOp::Replace, registry),
    }
}

fn remove(
    target: &mut Value,
    path: Option<&PatchPath>,
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    let path = path.ok_or_else(|| ScimError::invalid_path("remove requires path"))?;
    remove_path(target, path, registry)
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
) -> Result<(), ScimError> {
    for (key, value) in value.as_object().ok_or_else(|| {
        ScimError::invalid_value("PATCH value must be an object when path is omitted")
    })? {
        ensure_mutable_object_entry(target, key, value, op, registry)?;
    }

    let value = value.as_object().ok_or_else(|| {
        ScimError::invalid_value("PATCH value must be an object when path is omitted")
    })?;

    for (key, value) in value {
        apply_pathless_object_entry(target, key, value.clone(), op, registry)?;
    }
    Ok(())
}

fn apply_pathless_object_entry(
    target: &mut Value,
    key: &str,
    value: Value,
    op: PatchOp,
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    if matches!(op, PatchOp::Add) && !key.starts_with("urn:") {
        let path = PatchPath {
            base: ScimPath::parse(key)?,
            filter: None,
            sub_attr: None,
        };
        return set_path(target, &path, value, SetMode::Add, registry);
    }

    if key.starts_with("urn:") {
        if matches!(op, PatchOp::Add | PatchOp::Replace) && registry.is_some() && value.is_object()
        {
            let mode = if matches!(op, PatchOp::Add) {
                SetMode::Add
            } else {
                SetMode::Replace
            };
            return set_pathless_extension_attributes(target, key, value, mode, registry);
        }
        if matches!(op, PatchOp::Add) {
            return merge_top_level_object_entry(target, key, value);
        }
    }

    let target = target
        .as_object_mut()
        .ok_or_else(|| ScimError::invalid_value("PATCH target must be a JSON object"))?;
    target.insert(key.to_owned(), value);
    Ok(())
}

fn set_pathless_extension_attributes(
    target: &mut Value,
    urn: &str,
    value: Value,
    mode: SetMode,
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    let (Some(_), Some(object)) = (registry, value.as_object()) else {
        return merge_top_level_object_entry(target, urn, value);
    };

    for (attribute_name, attribute_value) in object {
        let path = PatchPath {
            base: ScimPath::parse(&format!("{urn}:{attribute_name}"))?,
            filter: None,
            sub_attr: None,
        };
        set_path(target, &path, attribute_value.clone(), mode, registry)?;
    }
    Ok(())
}

fn merge_top_level_object_entry(
    target: &mut Value,
    key: &str,
    value: Value,
) -> Result<(), ScimError> {
    let target = target
        .as_object_mut()
        .ok_or_else(|| ScimError::invalid_value("PATCH target must be a JSON object"))?;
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

fn ensure_mutable_object_entry(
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

fn set_path(
    target: &mut Value,
    path: &PatchPath,
    value: Value,
    mode: SetMode,
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    if let Some(filter) = &path.filter {
        return set_filtered_path(target, path, filter, value, mode, registry);
    }

    let components = path.base.json_components();
    let attribute = match registry {
        Some(registry) => Some(attribute_for_patch_path(target, registry, path)?),
        None => None,
    };
    let multi_valued = attribute.is_some_and(|attribute| attribute.multi_valued);
    let normalizes_primary = attribute.is_some_and(supports_primary_normalization);
    let (parent, last) = parent_object_mut(target, &components, true)?;
    match (mode, parent.get_mut(&last)) {
        (SetMode::Add, Some(Value::Array(values))) => {
            if normalizes_primary && incoming_primary_count(&value) == 1 {
                clear_primary_flags(values);
            }
            if let Value::Array(new_values) = value {
                values.extend(new_values);
            } else {
                values.push(value);
            }
        }
        (SetMode::Add, Some(existing)) if existing.is_object() && value.is_object() => {
            merge_value_object(existing, &value)?;
        }
        (SetMode::Add, None) if multi_valued => {
            parent.insert(last, value_as_array(value));
        }
        _ => {
            parent.insert(last, value);
        }
    }
    Ok(())
}

fn attribute_for_patch_path<'a>(
    target: &Value,
    registry: &'a SchemaRegistry,
    path: &PatchPath,
) -> Result<&'a SchemaAttribute, ScimError> {
    let attribute = attribute_for_scim_path(target, registry, &path.base)?;
    if let Some(filter) = &path.filter {
        ensure_filterable_patch_attribute(attribute, &path.base)?;
        ensure_patch_filter_known_attributes(attribute, filter)?;
    }
    if let Some(sub_attr) = &path.sub_attr {
        return sub_attribute_for_path(attribute, sub_attr).ok_or_else(|| {
            ScimError::invalid_path(format!(
                "unknown PATCH sub-attribute {}.{}",
                path.base, sub_attr
            ))
        });
    }
    Ok(attribute)
}

fn attribute_for_scim_path<'a>(
    target: &Value,
    registry: &'a SchemaRegistry,
    path: &ScimPath,
) -> Result<&'a SchemaAttribute, ScimError> {
    let schemas = resource_schemas_for_patch(target, registry)?;
    registry
        .attribute_for_path(&schemas, path)
        .ok_or_else(|| ScimError::invalid_path(format!("unknown PATCH path: {path}")))
}

fn resource_schemas_for_patch(
    target: &Value,
    registry: &SchemaRegistry,
) -> Result<Vec<String>, ScimError> {
    let schemas = target
        .get("schemas")
        .and_then(Value::as_array)
        .ok_or_else(|| ScimError::invalid_path("schema-aware PATCH requires resource schemas"))?;
    let schemas = schemas
        .iter()
        .map(|schema| {
            schema.as_str().map(ToOwned::to_owned).ok_or_else(|| {
                ScimError::invalid_path("schemas entries must be strings for schema-aware PATCH")
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(schema) = registry.unknown_schema_id(&schemas) {
        return Err(ScimError::invalid_value(format!(
            "unknown schema in resource schemas: {schema}"
        )));
    }
    Ok(schemas)
}

fn values_at_patch_path<'a>(target: &'a Value, path: &PatchPath) -> Option<&'a Value> {
    let mut current = target;
    for component in path.base.json_components() {
        current = current.as_object()?.get(&component)?;
    }
    Some(current)
}

fn sub_attribute_for_path<'a>(
    attribute: &'a SchemaAttribute,
    sub_attr: &str,
) -> Option<&'a SchemaAttribute> {
    let mut current = attribute;
    for component in sub_attr.split('.') {
        current = current
            .sub_attributes
            .iter()
            .find(|candidate| candidate.name == component)?;
    }
    Some(current)
}

fn ensure_filterable_patch_attribute(
    attribute: &SchemaAttribute,
    path: &ScimPath,
) -> Result<(), ScimError> {
    if attribute.multi_valued && attribute.attribute_type == AttributeType::Complex {
        return Ok(());
    }
    Err(ScimError::invalid_path(format!(
        "filtered PATCH path requires a multi-valued complex attribute: {path}"
    )))
}

fn ensure_patch_filter_known_attributes(
    attribute: &SchemaAttribute,
    filter: &Filter,
) -> Result<(), ScimError> {
    match filter {
        Filter::Compare { path, .. } | Filter::Present { path } => {
            ensure_relative_patch_filter_path(attribute, path).map(|_| ())
        }
        Filter::And(left, right) | Filter::Or(left, right) => {
            ensure_patch_filter_known_attributes(attribute, left)?;
            ensure_patch_filter_known_attributes(attribute, right)
        }
        Filter::Not(inner) => ensure_patch_filter_known_attributes(attribute, inner),
        Filter::ValuePath {
            path,
            filter,
            sub_attr,
        } => {
            let nested = ensure_relative_patch_filter_path(attribute, path)?;
            ensure_filterable_patch_attribute(nested, path)?;
            ensure_patch_filter_known_attributes(nested, filter)?;
            if let Some(sub_attr) = sub_attr {
                sub_attribute_for_path(nested, sub_attr)
                    .map(|_| ())
                    .ok_or_else(|| {
                        ScimError::invalid_filter(format!(
                            "unknown PATCH filter sub-attribute {}.{}",
                            path, sub_attr
                        ))
                    })?;
            }
            Ok(())
        }
    }
}

fn ensure_relative_patch_filter_path<'a>(
    attribute: &'a SchemaAttribute,
    path: &ScimPath,
) -> Result<&'a SchemaAttribute, ScimError> {
    if path
        .json_components()
        .first()
        .is_some_and(|component| component.starts_with("urn:"))
    {
        return Err(ScimError::invalid_filter(format!(
            "PATCH value filter cannot reference extension path: {path}"
        )));
    }
    sub_attribute_for_path(attribute, path.as_str())
        .ok_or_else(|| ScimError::invalid_filter(format!("unknown PATCH filter attribute: {path}")))
}

fn value_as_array(value: Value) -> Value {
    match value {
        Value::Array(_) => value,
        value => Value::Array(vec![value]),
    }
}

fn set_filtered_path(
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

fn filtered_update_sets_primary_true(
    attribute: Option<&SchemaAttribute>,
    path: &PatchPath,
    value: &Value,
    mode: SetMode,
) -> bool {
    attribute.is_some_and(supports_primary_normalization)
        && match path.sub_attr.as_deref() {
            Some("primary") => value.as_bool() == Some(true),
            Some(_) => false,
            None if matches!(mode, SetMode::Add | SetMode::Replace) => {
                object_has_primary_true(value)
            }
            None => false,
        }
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

fn supports_primary_normalization(attribute: &SchemaAttribute) -> bool {
    attribute.multi_valued
        && attribute
            .sub_attributes
            .iter()
            .any(|sub_attribute| sub_attribute.name == "primary")
}

fn incoming_primary_count(value: &Value) -> usize {
    match value {
        Value::Array(values) => values
            .iter()
            .filter(|value| object_has_primary_true(value))
            .count(),
        value if object_has_primary_true(value) => 1,
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Object(_) => 0,
    }
}

fn object_has_primary_true(value: &Value) -> bool {
    value.get("primary").and_then(Value::as_bool) == Some(true)
}

fn clear_primary_flags(values: &mut [Value]) {
    for value in values {
        if object_has_primary_true(value) {
            if let Some(object) = value.as_object_mut() {
                object.insert("primary".to_owned(), Value::Bool(false));
            }
        }
    }
}

fn remove_path(
    target: &mut Value,
    path: &PatchPath,
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    if let Some(filter) = &path.filter {
        return remove_filtered_path(target, path, filter, registry);
    }

    let components = path.base.json_components();
    let (parent, last) = parent_object_mut(target, &components, false)?;
    if parent.remove(&last).is_none() {
        return Err(ScimError::no_target(format!(
            "no target for path {}",
            path.base
        )));
    }
    Ok(())
}

fn remove_filtered_path(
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

fn parent_object_mut<'a>(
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

fn value_at_components_mut<'a>(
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

fn merge_value_object(target: &mut Value, value: &Value) -> Result<(), ScimError> {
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
