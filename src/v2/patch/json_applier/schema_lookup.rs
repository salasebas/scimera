//! Schema-aware PATCH path lookup helpers.

use serde_json::Value;

use crate::v2::{
    error::FilterError,
    schema::{AttributeType, SchemaAttribute},
    Filter, PatchPath, SchemaRegistry, ScimError, ScimPath,
};

use super::super::error::{malformed_target, path_failure};

pub(super) fn attribute_for_patch_path<'a>(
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
            path_failure(format!(
                "unknown PATCH sub-attribute {}.{}",
                path.base, sub_attr
            ))
        });
    }
    Ok(attribute)
}

pub(super) fn attribute_for_scim_path<'a>(
    target: &Value,
    registry: &'a SchemaRegistry,
    path: &ScimPath,
) -> Result<&'a SchemaAttribute, ScimError> {
    let schemas = resource_schemas_for_patch(target, registry)?;
    registry
        .attribute_for_path(&schemas, path)
        .ok_or_else(|| path_failure(format!("unknown PATCH path: {path}")))
}

pub(super) fn json_components_for_patch_path(
    target: &Value,
    registry: Option<&SchemaRegistry>,
    path: &PatchPath,
) -> Result<Vec<String>, ScimError> {
    json_components_for_scim_path(target, registry, &path.base)
}

pub(super) fn json_components_for_scim_path(
    target: &Value,
    registry: Option<&SchemaRegistry>,
    path: &ScimPath,
) -> Result<Vec<String>, ScimError> {
    let Some(registry) = registry else {
        return Ok(path.json_components());
    };
    let schemas = resource_schemas_for_patch(target, registry)?;
    Ok(registry.json_components_for_path(&schemas, path))
}

pub(super) fn values_at_patch_path<'a>(
    target: &'a Value,
    registry: Option<&SchemaRegistry>,
    path: &PatchPath,
) -> Result<Option<&'a Value>, ScimError> {
    values_at_scim_path(target, registry, &path.base)
}

pub(super) fn values_at_scim_path<'a>(
    target: &'a Value,
    registry: Option<&SchemaRegistry>,
    path: &ScimPath,
) -> Result<Option<&'a Value>, ScimError> {
    let mut current = target;
    for component in json_components_for_scim_path(target, registry, path)? {
        let Some(next) = current
            .as_object()
            .and_then(|object| object.get(&component))
        else {
            return Ok(None);
        };
        current = next;
    }
    Ok(Some(current))
}

fn resource_schemas_for_patch(
    target: &Value,
    registry: &SchemaRegistry,
) -> Result<Vec<String>, ScimError> {
    let schemas = target
        .get("schemas")
        .and_then(Value::as_array)
        .ok_or_else(|| malformed_target("schema-aware PATCH requires resource schemas"))?;
    let schemas = schemas
        .iter()
        .map(|schema| {
            schema.as_str().map(ToOwned::to_owned).ok_or_else(|| {
                malformed_target("schemas entries must be strings for schema-aware PATCH")
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(schema) = registry.unknown_schema_id(&schemas) {
        return Err(malformed_target(format!(
            "unknown schema in existing PATCH target: {schema}"
        )));
    }
    Ok(schemas)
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
    Err(path_failure(format!(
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
                        ScimError::from(FilterError::UnknownAttribute {
                            path: format!("{path}.{sub_attr}"),
                        })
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
    if path.is_schema_qualified() {
        return Err(FilterError::Grammar {
            position: 0,
            expected: "relative attribute path in PATCH value filter",
        }
        .into());
    }
    sub_attribute_for_path(attribute, path.as_str()).ok_or_else(|| {
        ScimError::from(FilterError::UnknownAttribute {
            path: path.to_string(),
        })
    })
}
