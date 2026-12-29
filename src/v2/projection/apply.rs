//! Projection application.

use serde_json::{Map, Value};

use super::selection::{is_structural, Selection};
use crate::v2::{
    error::{JsonValueKind, PathBoundary, ProjectionError, ProjectionSelector},
    schema::{
        protected::{is_password, protected_values},
        AttributeType, Returned, SchemaAttribute,
    },
    Projection, SchemaRegistry, ScimError, ScimPath,
};

/// Applies projection to JSON.
pub fn apply_json(projection: &Projection, value: &Value) -> Result<Value, ScimError> {
    ensure_resource_object(value)?;
    let locations = |paths: &[String]| {
        paths
            .iter()
            .map(|path| Ok(parse_projection_path(path)?.json_components()))
            .collect::<Result<Vec<_>, ScimError>>()
    };
    let attributes = locations(projection.attributes())?;
    let mut projected = if attributes.is_empty() {
        value.clone()
    } else {
        include_only(value, attributes.iter().map(Vec::as_slice))?
    };

    remove_password(&mut projected);
    for location in locations(projection.excluded_attributes())? {
        if !is_structural(&location) {
            remove_components(&mut projected, &location);
        }
    }
    Ok(projected)
}

/// Applies projection to JSON using schema `returned` and `mutability` metadata.
pub fn apply_json_with_registry(
    projection: &Projection,
    value: &Value,
    registry: &SchemaRegistry,
) -> Result<Value, ScimError> {
    select(&resolve(projection, value, registry)?, value)
}

pub(crate) fn resolve<'a>(
    projection: &Projection,
    value: &Value,
    registry: &'a SchemaRegistry,
) -> Result<Selection<'a>, ScimError> {
    ensure_resource_object(value)?;
    let schemas = resource_schemas(value, registry)?;
    Selection::resolve(projection, schemas, registry)
}

pub(super) fn select(selection: &Selection<'_>, value: &Value) -> Result<Value, ScimError> {
    let value = without_protected_values(value, &selection.schemas, selection.registry);
    let mut projected = match selection.included() {
        Some(locations) => include_only(&value, locations)?,
        None => value.clone(),
    };

    restore_always_returned(&mut projected, &value, selection)?;
    for exclusion in &selection.excluded {
        remove_components(&mut projected, &exclusion.location);
        let path = match exclusion.location.split_first() {
            Some((schema, names)) if selection.registry.contains(schema) => {
                format!("{schema}:{}", names.join("."))
            }
            _ => exclusion.location.join("."),
        };
        restore_always_attribute(&mut projected, &value, &path, exclusion.attribute)?;
    }
    prune_returned_metadata(&mut projected, selection)?;
    Ok(projected)
}

fn without_protected_values(value: &Value, schemas: &[String], registry: &SchemaRegistry) -> Value {
    let mut allowed = value.clone();
    let protected = value
        .as_object()
        .map(|resource| protected_values(resource, schemas, registry))
        .unwrap_or_default();
    for entry in protected {
        if let Some(Value::Object(parent)) = allowed.pointer_mut(&entry.parent_pointer) {
            parent.remove(entry.key);
        }
    }
    remove_password(&mut allowed);
    allowed
}

fn remove_password(value: &mut Value) {
    if let Some(object) = value.as_object_mut() {
        object.retain(|key, _| !is_password(key));
    }
}

fn ensure_resource_object(value: &Value) -> Result<(), ScimError> {
    if value.is_object() {
        return Ok(());
    }
    Err(ProjectionError::InvalidResourceType {
        actual: JsonValueKind::of(value),
    }
    .into())
}

fn include_only<'a>(
    value: &Value,
    locations: impl IntoIterator<Item = &'a [String]>,
) -> Result<Value, ScimError> {
    let mut output = Value::Object(Map::new());
    for always in ["schemas", "id"] {
        if let Some(source) = value.get(always) {
            set_components(&mut output, &[always.to_owned()], source.clone())?;
        }
    }
    for location in locations {
        include_projected_components(&mut output, value, location)?;
    }
    Ok(output)
}

fn include_projected_components(
    output: &mut Value,
    source: &Value,
    components: &[String],
) -> Result<(), ScimError> {
    let Some((first, rest)) = components.split_first() else {
        return Ok(());
    };
    let Some(source) = source.as_object().and_then(|object| object.get(first)) else {
        return Ok(());
    };
    let Some(projected) = project_value(source, rest) else {
        return Ok(());
    };
    let actual = JsonValueKind::of(output);
    let output = output
        .as_object_mut()
        .ok_or_else(|| ScimError::from(ProjectionError::InvalidResourceType { actual }))?;
    match output.get_mut(first) {
        Some(existing) => merge_projected_value(existing, projected),
        None => {
            output.insert(first.clone(), projected);
        }
    }
    Ok(())
}

fn project_value(source: &Value, components: &[String]) -> Option<Value> {
    let Some((first, rest)) = components.split_first() else {
        return Some(source.clone());
    };
    match source {
        Value::Object(object) => {
            let child = object.get(first)?;
            let projected = project_value(child, rest)?;
            Some(Value::Object(Map::from_iter([(first.clone(), projected)])))
        }
        Value::Array(values) => Some(Value::Array(
            values
                .iter()
                .map(|value| project_value(value, components).unwrap_or_else(empty_object))
                .collect(),
        )),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => None,
    }
}

fn empty_object() -> Value {
    Value::Object(Map::new())
}

fn merge_projected_value(target: &mut Value, source: Value) {
    match (target, source) {
        (Value::Object(target), Value::Object(source)) => {
            for (key, source_value) in source {
                match target.get_mut(&key) {
                    Some(target_value) => merge_projected_value(target_value, source_value),
                    None => {
                        target.insert(key, source_value);
                    }
                }
            }
        }
        (Value::Array(target), Value::Array(source)) => {
            for (index, source_value) in source.into_iter().enumerate() {
                if let Some(target_value) = target.get_mut(index) {
                    merge_projected_value(target_value, source_value);
                } else {
                    target.push(source_value);
                }
            }
        }
        (target, source) => {
            *target = source;
        }
    }
}

pub(super) fn set_components(
    value: &mut Value,
    components: &[String],
    source: Value,
) -> Result<(), ScimError> {
    if components.is_empty() {
        *value = source;
        return Ok(());
    }
    let mut current = value;
    for component in &components[..components.len() - 1] {
        if current.is_null() {
            *current = Value::Object(Map::new());
        }
        let actual = JsonValueKind::of(current);
        let object = current
            .as_object_mut()
            .ok_or_else(|| ScimError::from(ProjectionError::InvalidResourceType { actual }))?;
        current = object
            .entry(component.clone())
            .or_insert_with(|| Value::Object(Map::new()));
    }
    let actual = JsonValueKind::of(current);
    let object = current
        .as_object_mut()
        .ok_or_else(|| ScimError::from(ProjectionError::InvalidResourceType { actual }))?;
    object.insert(components[components.len() - 1].clone(), source);
    Ok(())
}

fn remove_components(value: &mut Value, components: &[String]) {
    match value {
        Value::Object(object) if components.len() == 1 => {
            object.remove(&components[0]);
        }
        Value::Object(object) => {
            if let Some(next) = object.get_mut(&components[0]) {
                remove_components(next, &components[1..]);
                if next.as_object().is_some_and(Map::is_empty) {
                    object.remove(&components[0]);
                }
            }
        }
        Value::Array(values) => {
            for value in values {
                remove_components(value, components);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

fn resource_schemas(value: &Value, registry: &SchemaRegistry) -> Result<Vec<String>, ScimError> {
    let schemas = value
        .get("schemas")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            ScimError::from(ProjectionError::ResourceFault {
                diagnostic: "registry-aware projection requires resource schemas".to_owned(),
            })
        })?;
    let schemas = schemas
        .iter()
        .map(|schema| {
            schema.as_str().map(ToOwned::to_owned).ok_or_else(|| {
                ScimError::from(ProjectionError::ResourceFault {
                    diagnostic: "resource schemas entry is not a string".to_owned(),
                })
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(schema) = registry.unknown_schema_id(&schemas) {
        return Err(ProjectionError::RegistryFault {
            diagnostic: format!("resource references unknown schema {schema}"),
        }
        .into());
    }
    reject_inactive_extension_objects(value, &schemas)?;
    Ok(schemas)
}

fn reject_inactive_extension_objects(value: &Value, schemas: &[String]) -> Result<(), ScimError> {
    let Some(object) = value.as_object() else {
        return Ok(());
    };
    for urn in object.keys().filter(|key| key.starts_with("urn:")) {
        if !schemas.iter().any(|schema| schema == urn) {
            return Err(ProjectionError::ResourceFault {
                diagnostic: format!("extension data is inactive for schema {urn}"),
            }
            .into());
        }
    }
    Ok(())
}

fn prune_returned_metadata(value: &mut Value, selection: &Selection<'_>) -> Result<(), ScimError> {
    let Some(object) = value.as_object_mut() else {
        return Ok(());
    };
    let keys = object.keys().cloned().collect::<Vec<_>>();
    for key in keys {
        if key == "schemas" {
            continue;
        }
        if key.starts_with("urn:") {
            prune_extension_object(object, &key, selection)?;
            continue;
        }

        let path = parse_projection_path(&key)?;
        if let Some(attribute) = selection
            .registry
            .attribute_for_path(&selection.schemas, &path)
        {
            if prune_attribute_value(object.get_mut(&key), attribute, &key, selection)? {
                object.remove(&key);
                continue;
            }
        }
    }
    Ok(())
}

fn prune_extension_object(
    object: &mut Map<String, Value>,
    urn: &str,
    selection: &Selection<'_>,
) -> Result<(), ScimError> {
    let Some(extension) = object.get_mut(urn).and_then(Value::as_object_mut) else {
        return Ok(());
    };
    let keys = extension.keys().cloned().collect::<Vec<_>>();
    for key in keys {
        let path = format!("{urn}:{key}");
        let parsed = parse_projection_path(&path)?;
        if let Some(attribute) = selection
            .registry
            .attribute_for_path(&selection.schemas, &parsed)
        {
            if prune_attribute_value(extension.get_mut(&key), attribute, &path, selection)? {
                extension.remove(&key);
                continue;
            }
        }
    }
    if extension.is_empty() {
        object.remove(urn);
    }
    Ok(())
}

fn prune_nested_attribute(
    value: &mut Value,
    attribute: &SchemaAttribute,
    path: &str,
    selection: &Selection<'_>,
) -> Result<(), ScimError> {
    if attribute.attribute_type != AttributeType::Complex || attribute.sub_attributes.is_empty() {
        return Ok(());
    }

    match value {
        Value::Object(object) => prune_complex_object(object, attribute, path, selection),
        Value::Array(values) => {
            for value in values {
                if let Value::Object(object) = value {
                    prune_complex_object(object, attribute, path, selection)?;
                }
            }
            Ok(())
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Ok(()),
    }
}

fn prune_complex_object(
    object: &mut Map<String, Value>,
    attribute: &SchemaAttribute,
    path: &str,
    selection: &Selection<'_>,
) -> Result<(), ScimError> {
    let keys = object.keys().cloned().collect::<Vec<_>>();
    for key in keys {
        let Some(sub_attribute) = attribute
            .sub_attributes
            .iter()
            .find(|candidate| candidate.name == key)
        else {
            continue;
        };
        let child_path = format!("{path}.{key}");
        if prune_attribute_value(object.get_mut(&key), sub_attribute, &child_path, selection)? {
            object.remove(&key);
        }
    }
    Ok(())
}

fn prune_attribute_value(
    value: Option<&mut Value>,
    attribute: &SchemaAttribute,
    path: &str,
    selection: &Selection<'_>,
) -> Result<bool, ScimError> {
    let Some(value) = value else {
        return Ok(false);
    };
    if attribute.returned == Returned::Request && !is_explicitly_requested(selection, path)? {
        if has_returned_always_descendant(attribute) {
            prune_to_returned_always_descendants(value, attribute, path, selection)?;
            return Ok(is_empty_container(value));
        }
        return Ok(true);
    }
    if should_remove_attribute(attribute, path, selection)? {
        return Ok(true);
    }
    prune_nested_attribute(value, attribute, path, selection)?;
    Ok(is_empty_container(value))
}

fn should_remove_attribute(
    attribute: &SchemaAttribute,
    path: &str,
    selection: &Selection<'_>,
) -> Result<bool, ScimError> {
    match attribute.returned {
        Returned::Never => Ok(true),
        Returned::Request => Ok(!is_explicitly_requested(selection, path)?),
        Returned::Always | Returned::Default => Ok(false),
    }
}

fn has_returned_always_descendant(attribute: &SchemaAttribute) -> bool {
    attribute.sub_attributes.iter().any(|sub_attribute| {
        sub_attribute.returned == Returned::Always || has_returned_always_descendant(sub_attribute)
    })
}

fn prune_to_returned_always_descendants(
    value: &mut Value,
    attribute: &SchemaAttribute,
    path: &str,
    selection: &Selection<'_>,
) -> Result<(), ScimError> {
    if attribute.attribute_type != AttributeType::Complex || attribute.sub_attributes.is_empty() {
        return Ok(());
    }

    match value {
        Value::Object(object) => {
            prune_object_to_returned_always_descendants(object, attribute, path, selection)
        }
        Value::Array(values) => {
            for value in values {
                if let Value::Object(object) = value {
                    prune_object_to_returned_always_descendants(
                        object, attribute, path, selection,
                    )?;
                }
            }
            Ok(())
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Ok(()),
    }
}

fn prune_object_to_returned_always_descendants(
    object: &mut Map<String, Value>,
    attribute: &SchemaAttribute,
    path: &str,
    selection: &Selection<'_>,
) -> Result<(), ScimError> {
    let keys = object.keys().cloned().collect::<Vec<_>>();
    for key in keys {
        let Some(sub_attribute) = attribute
            .sub_attributes
            .iter()
            .find(|candidate| candidate.name == key)
        else {
            object.remove(&key);
            continue;
        };
        let child_path = format!("{path}.{key}");
        if sub_attribute.returned == Returned::Always {
            if let Some(value) = object.get_mut(&key) {
                prune_nested_attribute(value, sub_attribute, &child_path, selection)?;
                if is_empty_container(value) {
                    object.remove(&key);
                }
            }
            continue;
        }
        if has_returned_always_descendant(sub_attribute) {
            if let Some(value) = object.get_mut(&key) {
                prune_to_returned_always_descendants(value, sub_attribute, &child_path, selection)?;
                if is_empty_container(value) {
                    object.remove(&key);
                }
            }
        } else {
            object.remove(&key);
        }
    }
    Ok(())
}

fn restore_always_returned(
    target: &mut Value,
    source: &Value,
    selection: &Selection<'_>,
) -> Result<(), ScimError> {
    if let Some(schemas_value) = source.get("schemas") {
        set_components(target, &["schemas".to_owned()], schemas_value.clone())?;
    }
    for schema_id in &selection.schemas {
        let Some(schema) = selection.registry.get(schema_id) else {
            continue;
        };
        let is_extension = !selection.registry.is_top_level_resource_schema(schema_id);
        for attribute in &schema.attributes {
            let path = if is_extension {
                format!("{schema_id}:{}", attribute.name)
            } else {
                attribute.name.clone()
            };
            restore_always_attribute(target, source, &path, attribute)?;
        }
    }
    Ok(())
}

fn restore_always_attribute(
    target: &mut Value,
    source: &Value,
    path: &str,
    attribute: &SchemaAttribute,
) -> Result<(), ScimError> {
    if attribute.returned == Returned::Always {
        return restore_always_path(target, source, path);
    }
    if attribute.returned == Returned::Never
        || attribute.attribute_type != AttributeType::Complex
        || attribute.sub_attributes.is_empty()
    {
        return Ok(());
    }

    for sub_attribute in &attribute.sub_attributes {
        let path = format!("{path}.{}", sub_attribute.name);
        restore_always_attribute(target, source, &path, sub_attribute)?;
    }
    Ok(())
}

fn restore_always_path(target: &mut Value, source: &Value, path: &str) -> Result<(), ScimError> {
    let components = parse_projection_path(path)?.json_components();
    include_projected_components(target, source, &components)
}

fn is_explicitly_requested(selection: &Selection<'_>, path: &str) -> Result<bool, ScimError> {
    Ok(selection.requests(&parse_projection_path(path)?.json_components()))
}

pub(super) fn parse_projection_path(path: &str) -> Result<ScimPath, ScimError> {
    ScimPath::parse_at_boundary(path, PathBoundary::Attributes).map_err(|source| {
        ProjectionError::Path {
            selector: ProjectionSelector::Attributes,
            index: 0,
            source,
        }
        .into()
    })
}

pub(super) fn is_prefix(prefix: &[String], values: &[String]) -> bool {
    prefix.len() <= values.len() && prefix.iter().zip(values).all(|(left, right)| left == right)
}

pub(super) fn is_empty_container(value: &Value) -> bool {
    match value {
        Value::Object(object) => object.is_empty(),
        Value::Array(values) => values.iter().all(is_empty_container),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => false,
    }
}
