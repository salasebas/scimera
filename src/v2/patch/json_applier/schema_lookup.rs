//! Schema-aware PATCH path lookup helpers.

use std::borrow::Cow;

use serde_json::Value;

use crate::v2::{
    error::{FilterError, MutabilityRule},
    schema::{AttributeType, SchemaAttribute},
    Filter, PatchPath, SchemaRegistry, ScimError, ScimPath,
};

use super::{
    super::error::{malformed_target, mutability_failure, path_failure},
    write::protection,
};

pub(super) fn attribute_for_patch_path<'a>(
    target: &Value,
    registry: &'a SchemaRegistry,
    path: &PatchPath,
) -> Result<&'a SchemaAttribute, ScimError> {
    let attribute = attribute_for_scim_path(target, registry, &path.base)?;
    if let Some(filter) = &path.filter {
        if json_components_for_patch_path(target, Some(registry), path)? == ["schemas"] {
            return Err(mutability_failure("schemas", MutabilityRule::ReadOnly));
        }
        ensure_multi_valued(attribute, &path.base)?;
        ensure_patch_filter_known_attributes(&item_attribute(attribute), filter)?;
    }
    if let Some(sub_attr) = &path.sub_attribute {
        return sub_attribute_for_path(attribute, sub_attr).ok_or_else(|| {
            path_failure(format!(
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
        .ok_or_else(|| unknown_path(path))
}

pub(super) fn ensure_list_location(
    target: &Value,
    registry: &SchemaRegistry,
    path: &ScimPath,
) -> Result<(), ScimError> {
    if let Some(urn) = path
        .schema_components()
        .first()
        .filter(|name| name.starts_with("urn:"))
    {
        return ensure_schema_applies(target, registry, urn);
    }
    let mut schemas = resource_schemas_for_patch(target, registry)?;
    schemas.retain(|urn| registry.is_top_level_resource_schema(urn));
    registry
        .attribute_for_path(&schemas, path)
        .map(|_| ())
        .ok_or_else(|| unknown_path(path))
}

pub(super) fn json_components_for_patch_path(
    target: &Value,
    registry: Option<&SchemaRegistry>,
    path: &PatchPath,
) -> Result<Vec<String>, ScimError> {
    let Some(registry) = registry else {
        return Ok(path.base.json_components());
    };
    let schemas = resource_schemas_for_patch(target, registry)?;
    Ok(registry.json_components_for_path(&schemas, &path.base))
}

pub(super) struct Step<'a> {
    pub(super) name: String,
    pub(super) attribute: Option<&'a SchemaAttribute>,
}

pub(super) fn resolve_steps<'a>(
    target: &Value,
    registry: Option<&'a SchemaRegistry>,
    path: &PatchPath,
) -> Result<Vec<Step<'a>>, ScimError> {
    let names = json_components_for_patch_path(target, registry, path)?;
    let attributes = match registry {
        Some(registry) => {
            attribute_for_patch_path(target, registry, path)?;
            let schemas = resource_schemas_for_patch(target, registry)?;
            let attributes = registry
                .attributes_along_path(&schemas, &path.base)
                .ok_or_else(|| unknown_path(&path.base))?;
            ensure_no_list_parent(&attributes, &path.base)?;
            attributes
        }
        None => Vec::new(),
    };
    let containers = names.len().saturating_sub(attributes.len());
    let attributes = std::iter::repeat_n(None, containers).chain(attributes.into_iter().map(Some));
    Ok(names
        .into_iter()
        .zip(attributes)
        .map(|(name, attribute)| Step { name, attribute })
        .collect())
}

fn ensure_no_list_parent(
    attributes: &[&SchemaAttribute],
    path: &ScimPath,
) -> Result<(), ScimError> {
    let Some((leaf, parents)) = attributes.split_last() else {
        return Ok(());
    };
    if !parents.iter().any(|parent| parent.multi_valued) {
        return Ok(());
    }
    Err(match protection(leaf) {
        Some(rule) => mutability_failure(path.as_str(), rule),
        None => path_failure(format!("PATCH path needs a filter to enter a list: {path}")),
    })
}

pub(super) fn item_attribute(attribute: &SchemaAttribute) -> Cow<'_, SchemaAttribute> {
    if attribute.attribute_type == AttributeType::Complex {
        return Cow::Borrowed(attribute);
    }
    let mut value = attribute.clone();
    "value".clone_into(&mut value.name);
    value.multi_valued = false;
    Cow::Owned(
        SchemaAttribute::builder(attribute.name.as_str(), AttributeType::Complex)
            .sub_attribute(value)
            .build(),
    )
}

pub(super) fn is_extension(registry: &SchemaRegistry, urn: &str) -> bool {
    registry.contains(urn) && !registry.is_top_level_resource_schema(urn)
}

/// An extension that no resource type lists applies to every resource.
pub(super) fn ensure_schema_applies(
    target: &Value,
    registry: &SchemaRegistry,
    urn: &str,
) -> Result<(), ScimError> {
    let schemas = resource_schemas_for_patch(target, registry)?;
    let allows = |resource: &str| registry.resource_type_allows_extension(resource, urn);
    let is_unlisted_extension = is_extension(registry, urn)
        && !registry
            .resource_types()
            .any(|resource_type| allows(&resource_type.schema));
    if is_unlisted_extension || schemas.iter().any(|schema| schema == urn || allows(schema)) {
        return Ok(());
    }
    Err(path_failure(format!(
        "schema does not apply to the PATCH target: {urn}"
    )))
}

fn unknown_path(path: &ScimPath) -> ScimError {
    path_failure(format!("unknown PATCH path: {path}"))
}

fn resource_schemas_for_patch(
    target: &Value,
    registry: &SchemaRegistry,
) -> Result<Vec<String>, ScimError> {
    let schemas = target
        .get("schemas")
        .and_then(Value::as_array)
        .ok_or_else(|| malformed_target("schema-aware PATCH requires resource schemas"))?;
    let mut schemas = schemas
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
    schemas.sort_by_key(|urn| !registry.is_top_level_resource_schema(urn));
    Ok(schemas)
}

fn sub_attribute_for_path<'a>(
    attribute: &'a SchemaAttribute,
    sub_attr: &str,
) -> Option<&'a SchemaAttribute> {
    let mut current = attribute;
    for component in sub_attr.split('.') {
        current = current.sub_attribute(component)?;
    }
    Some(current)
}

fn ensure_multi_valued(attribute: &SchemaAttribute, path: &ScimPath) -> Result<(), ScimError> {
    if attribute.multi_valued {
        return Ok(());
    }
    Err(path_failure(format!(
        "filtered PATCH path requires a multi-valued attribute: {path}"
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
        Filter::And(operands) | Filter::Or(operands) => operands
            .iter()
            .try_for_each(|operand| ensure_patch_filter_known_attributes(attribute, operand)),
        Filter::Not(inner) => ensure_patch_filter_known_attributes(attribute, inner),
        Filter::ValuePath {
            path,
            filter,
            sub_attr,
        } => {
            let nested = ensure_relative_patch_filter_path(attribute, path)?;
            ensure_multi_valued(nested, path)?;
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
