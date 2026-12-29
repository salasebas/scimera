//! Dependency-free JSON Schema export helpers.

use serde_json::{Map, Value};

use crate::v2::{
    schema::{Mutability, Returned, Uniqueness},
    AttributeType, Schema, SchemaAttribute,
};

/// JSON Schema dialect emitted by the exporter.
pub const JSON_SCHEMA_DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";

/// Builds a JSON Schema document for a SCIM schema resource.
#[must_use]
pub fn json_schema_for_schema(schema: &Schema) -> Value {
    let mut document = object_schema(&schema.attributes);
    insert_string(&mut document, "$schema", JSON_SCHEMA_DIALECT);
    insert_string(&mut document, "$id", &schema.id);
    if let Some(name) = &schema.name {
        insert_string(&mut document, "title", name);
    }
    if let Some(description) = &schema.description {
        insert_string(&mut document, "description", description);
    }
    insert_string(&mut document, "x-scim-schema-id", &schema.id);
    document
}

pub(crate) fn json_schema_bundle<'a>(schemas: impl Iterator<Item = &'a Schema>) -> Value {
    let mut definitions = Map::new();
    for schema in schemas {
        definitions.insert(schema.id.clone(), json_schema_for_schema(schema));
    }

    let mut document = Map::new();
    document.insert(
        "$schema".to_owned(),
        Value::String(JSON_SCHEMA_DIALECT.to_owned()),
    );
    document.insert("$defs".to_owned(), Value::Object(definitions));
    Value::Object(document)
}

fn attribute_schema(attribute: &SchemaAttribute) -> Value {
    let mut schema = if attribute.multi_valued {
        let mut array = Map::new();
        array.insert("type".to_owned(), Value::String("array".to_owned()));
        array.insert("items".to_owned(), single_attribute_schema(attribute));
        Value::Object(array)
    } else {
        single_attribute_schema(attribute)
    };

    add_scim_annotations(&mut schema, attribute);
    schema
}

fn single_attribute_schema(attribute: &SchemaAttribute) -> Value {
    match attribute.attribute_type {
        AttributeType::Complex => object_schema(&attribute.sub_attributes),
        AttributeType::Boolean => typed_schema("boolean"),
        AttributeType::Integer => typed_schema("integer"),
        AttributeType::Decimal => typed_schema("number"),
        AttributeType::String => string_schema(None, None),
        AttributeType::Reference => string_schema(Some("uri-reference"), None),
        AttributeType::Binary => string_schema(None, Some("base64")),
        AttributeType::DateTime => string_schema(Some("date-time"), None),
    }
}

fn object_schema(attributes: &[SchemaAttribute]) -> Value {
    let mut object = Map::new();
    object.insert("type".to_owned(), Value::String("object".to_owned()));
    object.insert(
        "properties".to_owned(),
        Value::Object(properties(attributes)),
    );
    object.insert("additionalProperties".to_owned(), Value::Bool(true));

    let required = attributes
        .iter()
        .filter(|attribute| attribute.required)
        .map(|attribute| Value::String(attribute.name.clone()))
        .collect::<Vec<_>>();
    if !required.is_empty() {
        object.insert("required".to_owned(), Value::Array(required));
    }
    Value::Object(object)
}

fn properties(attributes: &[SchemaAttribute]) -> Map<String, Value> {
    attributes
        .iter()
        .map(|attribute| (attribute.name.clone(), attribute_schema(attribute)))
        .collect()
}

fn typed_schema(schema_type: &str) -> Value {
    let mut schema = Map::new();
    schema.insert("type".to_owned(), Value::String(schema_type.to_owned()));
    Value::Object(schema)
}

fn string_schema(format: Option<&str>, content_encoding: Option<&str>) -> Value {
    let mut schema = Map::new();
    schema.insert("type".to_owned(), Value::String("string".to_owned()));
    if let Some(format) = format {
        schema.insert("format".to_owned(), Value::String(format.to_owned()));
    }
    if let Some(content_encoding) = content_encoding {
        schema.insert(
            "contentEncoding".to_owned(),
            Value::String(content_encoding.to_owned()),
        );
    }
    Value::Object(schema)
}

fn add_scim_annotations(schema: &mut Value, attribute: &SchemaAttribute) {
    let Value::Object(object) = schema else {
        return;
    };

    object.insert(
        "x-scim-type".to_owned(),
        Value::String(attribute_type(attribute.attribute_type).to_owned()),
    );
    object.insert(
        "x-scim-multiValued".to_owned(),
        Value::Bool(attribute.multi_valued),
    );
    object.insert(
        "x-scim-required".to_owned(),
        Value::Bool(attribute.required),
    );
    object.insert(
        "x-scim-caseExact".to_owned(),
        Value::Bool(attribute.case_exact),
    );
    object.insert(
        "x-scim-mutability".to_owned(),
        Value::String(mutability(attribute.mutability).to_owned()),
    );
    object.insert(
        "x-scim-returned".to_owned(),
        Value::String(returned(attribute.returned).to_owned()),
    );
    object.insert(
        "x-scim-uniqueness".to_owned(),
        Value::String(uniqueness(attribute.uniqueness).to_owned()),
    );

    if !attribute.canonical_values.is_empty() {
        let values = string_array(&attribute.canonical_values);
        object.insert("enum".to_owned(), Value::Array(values.clone()));
        object.insert("x-scim-canonicalValues".to_owned(), Value::Array(values));
    }
    if !attribute.reference_types.is_empty() {
        object.insert(
            "x-scim-referenceTypes".to_owned(),
            Value::Array(string_array(&attribute.reference_types)),
        );
    }
}

fn insert_string(value: &mut Value, key: &str, text: &str) {
    if let Value::Object(object) = value {
        object.insert(key.to_owned(), Value::String(text.to_owned()));
    }
}

fn string_array(values: &[String]) -> Vec<Value> {
    values.iter().cloned().map(Value::String).collect()
}

const fn attribute_type(value: AttributeType) -> &'static str {
    match value {
        AttributeType::String => "string",
        AttributeType::Boolean => "boolean",
        AttributeType::Decimal => "decimal",
        AttributeType::Integer => "integer",
        AttributeType::DateTime => "dateTime",
        AttributeType::Binary => "binary",
        AttributeType::Reference => "reference",
        AttributeType::Complex => "complex",
    }
}

const fn mutability(value: Mutability) -> &'static str {
    match value {
        Mutability::ReadOnly => "readOnly",
        Mutability::ReadWrite => "readWrite",
        Mutability::Immutable => "immutable",
        Mutability::WriteOnly => "writeOnly",
    }
}

const fn returned(value: Returned) -> &'static str {
    match value {
        Returned::Always => "always",
        Returned::Never => "never",
        Returned::Default => "default",
        Returned::Request => "request",
    }
}

const fn uniqueness(value: Uniqueness) -> &'static str {
    match value {
        Uniqueness::None => "none",
        Uniqueness::Server => "server",
        Uniqueness::Global => "global",
    }
}
