#![cfg(feature = "json-schema")]

use scimera::v2::{SchemaRegistry, CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA, JSON_SCHEMA_DIALECT};
use serde_json::Value;

#[test]
fn user_schema_export_marks_user_name_required() -> Result<(), Box<dyn std::error::Error>> {
    let schema = user_json_schema()?;

    assert_eq!(string_at(&schema, "/$schema")?, JSON_SCHEMA_DIALECT);
    assert_eq!(string_at(&schema, "/properties/userName/type")?, "string");
    assert_array_contains(&schema, "/required", "userName")?;
    assert_eq!(
        string_at(&schema, "/properties/userName/x-scim-uniqueness")?,
        "server"
    );
    Ok(())
}

#[test]
fn emails_export_as_array_of_complex_values() -> Result<(), Box<dyn std::error::Error>> {
    let schema = user_json_schema()?;

    assert_eq!(string_at(&schema, "/properties/emails/type")?, "array");
    assert_eq!(
        string_at(&schema, "/properties/emails/items/type")?,
        "object"
    );
    assert_eq!(
        string_at(&schema, "/properties/emails/items/properties/value/type")?,
        "string"
    );
    assert_eq!(
        string_at(&schema, "/properties/emails/items/properties/type/type")?,
        "string"
    );
    assert_eq!(
        string_at(&schema, "/properties/emails/items/properties/primary/type")?,
        "boolean"
    );
    Ok(())
}

#[test]
fn canonical_values_export_as_suggestions() -> Result<(), Box<dyn std::error::Error>> {
    let schema = user_json_schema()?;
    let email_type = schema
        .pointer("/properties/emails/items/properties/type")
        .ok_or("missing email type")?;

    assert_array_contains(email_type, "/x-scim-canonicalValues", "work")?;
    assert!(email_type.get("enum").is_none());
    Ok(())
}

#[test]
fn password_exports_sensitive_scim_annotations() -> Result<(), Box<dyn std::error::Error>> {
    let schema = user_json_schema()?;

    assert_eq!(
        string_at(&schema, "/properties/password/x-scim-mutability")?,
        "writeOnly"
    );
    assert_eq!(
        string_at(&schema, "/properties/password/x-scim-returned")?,
        "never"
    );
    Ok(())
}

#[test]
fn common_meta_exports_read_only_annotations() -> Result<(), Box<dyn std::error::Error>> {
    let schema = user_json_schema()?;

    assert_eq!(
        string_at(&schema, "/properties/meta/x-scim-mutability")?,
        "readOnly"
    );
    assert_eq!(
        string_at(
            &schema,
            "/properties/meta/properties/resourceType/x-scim-mutability"
        )?,
        "readOnly"
    );
    assert_eq!(
        string_at(
            &schema,
            "/properties/meta/properties/version/x-scim-mutability"
        )?,
        "readOnly"
    );
    assert!(bool_at(
        &schema,
        "/properties/meta/properties/version/x-scim-caseExact"
    )?);
    Ok(())
}

#[test]
fn enterprise_user_exports_nested_manager() -> Result<(), Box<dyn std::error::Error>> {
    let registry = SchemaRegistry::scim_v2();
    let schema = registry
        .json_schema_for(ENTERPRISE_USER_SCHEMA)
        .ok_or_else(|| std::io::Error::other("missing EnterpriseUser schema"))?;

    assert_eq!(string_at(&schema, "/properties/manager/type")?, "object");
    assert_eq!(
        string_at(&schema, "/properties/manager/properties/$ref/type")?,
        "string"
    );
    assert_array_contains(
        &schema,
        "/properties/manager/properties/$ref/x-scim-referenceTypes",
        "User",
    )?;
    Ok(())
}

#[test]
fn registry_json_schema_helpers_handle_unknown_urn() -> Result<(), Box<dyn std::error::Error>> {
    let registry = SchemaRegistry::scim_v2();
    assert!(registry.json_schema_for("urn:example:missing").is_none());

    let bundle = registry.schemas_json_schema_bundle();
    assert_eq!(string_at(&bundle, "/$schema")?, JSON_SCHEMA_DIALECT);
    assert!(bundle.pointer("/$defs").is_some());
    Ok(())
}

fn user_json_schema() -> Result<Value, Box<dyn std::error::Error>> {
    SchemaRegistry::scim_v2()
        .json_schema_for(CORE_USER_SCHEMA)
        .ok_or_else(|| std::io::Error::other("missing User schema").into())
}

fn string_at<'a>(value: &'a Value, pointer: &str) -> Result<&'a str, Box<dyn std::error::Error>> {
    value
        .pointer(pointer)
        .and_then(Value::as_str)
        .ok_or_else(|| std::io::Error::other(format!("missing string at {pointer}")).into())
}

fn bool_at(value: &Value, pointer: &str) -> Result<bool, Box<dyn std::error::Error>> {
    value
        .pointer(pointer)
        .and_then(Value::as_bool)
        .ok_or_else(|| std::io::Error::other(format!("missing bool at {pointer}")).into())
}

fn assert_array_contains(
    value: &Value,
    pointer: &str,
    expected: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let values = value
        .pointer(pointer)
        .and_then(Value::as_array)
        .ok_or_else(|| std::io::Error::other(format!("missing array at {pointer}")))?;
    assert!(values.iter().any(|value| value.as_str() == Some(expected)));
    Ok(())
}
