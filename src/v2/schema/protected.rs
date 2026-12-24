//! Attribute values that a service provider must not return.

use serde_json::{Map, Value};

use crate::v2::{
    error::SensitiveRule,
    schema::{Mutability, Returned, Schema, SchemaAttribute},
    SchemaRegistry, CORE_USER_SCHEMA,
};

pub(crate) struct ProtectedValue<'a> {
    pub(crate) parent_pointer: String,
    pub(crate) key: &'a str,
    pub(crate) value: &'a Value,
    pub(crate) path: String,
    pub(crate) rule: SensitiveRule,
}

pub(crate) fn is_password(name: &str) -> bool {
    name.eq_ignore_ascii_case("password")
}

pub(crate) fn protected_values<'a>(
    resource: &'a Map<String, Value>,
    schema_ids: &[impl AsRef<str>],
    registry: &SchemaRegistry,
) -> Vec<ProtectedValue<'a>> {
    let (resource_schemas, extensions): (Vec<&Schema>, Vec<&Schema>) = schema_ids
        .iter()
        .filter_map(|id| registry.get(id.as_ref()))
        .partition(|schema| registry.is_top_level_resource_schema(&schema.id));
    let mut found = Vec::new();

    for (key, value) in resource {
        let mut is_container = false;
        for schema in registry
            .schemas()
            .filter(|schema| schema.id.eq_ignore_ascii_case(key))
        {
            is_container = true;
            let pointer = child_pointer("", key);
            collect_nested(value, &schema.attributes, &schema.id, &pointer, &mut found);
        }
        if is_container {
            continue;
        }

        let mut definitions = definitions_named(&resource_schemas, key);
        if definitions.is_empty() {
            if is_password(key) {
                found.push(ProtectedValue {
                    parent_pointer: String::new(),
                    key,
                    value,
                    path: format!("{CORE_USER_SCHEMA}.password"),
                    rule: SensitiveRule::WriteOnly,
                });
                continue;
            }
            definitions = definitions_named(&extensions, key);
        }
        for (schema, attribute) in definitions {
            collect_attribute(key, value, attribute, &schema.id, "", &mut found);
        }
    }
    found
}

fn definitions_named<'s>(
    schemas: &[&'s Schema],
    name: &'s str,
) -> Vec<(&'s Schema, &'s SchemaAttribute)> {
    schemas
        .iter()
        .flat_map(|schema| {
            attributes_named(&schema.attributes, name).map(move |attribute| (*schema, attribute))
        })
        .collect()
}

fn collect_attribute<'a>(
    key: &'a str,
    value: &'a Value,
    attribute: &SchemaAttribute,
    parent_path: &str,
    parent_pointer: &str,
    found: &mut Vec<ProtectedValue<'a>>,
) {
    let path = format!("{parent_path}.{}", attribute.name);
    if let Some(rule) = protection_rule(attribute) {
        found.push(ProtectedValue {
            parent_pointer: parent_pointer.to_owned(),
            key,
            value,
            path,
            rule,
        });
    } else if !attribute.sub_attributes.is_empty() {
        let pointer = child_pointer(parent_pointer, key);
        collect_nested(value, &attribute.sub_attributes, &path, &pointer, found);
    }
}

fn collect_nested<'a>(
    value: &'a Value,
    attributes: &[SchemaAttribute],
    path: &str,
    pointer: &str,
    found: &mut Vec<ProtectedValue<'a>>,
) {
    match value {
        Value::Object(object) => {
            for (key, value) in object {
                for attribute in attributes_named(attributes, key) {
                    collect_attribute(key, value, attribute, path, pointer, found);
                }
            }
        }
        Value::Array(values) => {
            for (index, value) in values.iter().enumerate() {
                let pointer = format!("{pointer}/{index}");
                collect_nested(value, attributes, path, &pointer, found);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

fn attributes_named<'s>(
    attributes: &'s [SchemaAttribute],
    name: &'s str,
) -> impl Iterator<Item = &'s SchemaAttribute> {
    attributes
        .iter()
        .filter(move |attribute| attribute.name.eq_ignore_ascii_case(name))
}

fn protection_rule(attribute: &SchemaAttribute) -> Option<SensitiveRule> {
    if attribute.mutability == Mutability::WriteOnly {
        Some(SensitiveRule::WriteOnly)
    } else if attribute.returned == Returned::Never {
        Some(SensitiveRule::ReturnedNever)
    } else {
        None
    }
}

fn child_pointer(parent_pointer: &str, key: &str) -> String {
    format!(
        "{parent_pointer}/{}",
        key.replace('~', "~0").replace('/', "~1")
    )
}
