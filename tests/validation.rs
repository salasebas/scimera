use scim_rs::v2::{
    canonical_email_identity, is_usable_email_address, validate_email_identity, AttributeType,
    ResourceType, Schema, SchemaAttribute, SchemaRegistry, ScimType, User, ValidationMode,
    CORE_GROUP_SCHEMA, CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA, RESOURCE_TYPE_SCHEMA,
};

#[test]
fn strict_validation_requires_user_name() -> Result<(), Box<dyn std::error::Error>> {
    let user = User::builder().active(true).build()?;
    let result = SchemaRegistry::scim_v2()
        .validator()
        .mode(ValidationMode::Strict)
        .validate_user(&user);

    assert!(result.is_err());
    Ok(())
}

#[test]
fn validates_primary_uniqueness() -> Result<(), Box<dyn std::error::Error>> {
    let user = serde_json::from_value(serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "emails": [
            {"value": "a@example.com", "primary": true},
            {"value": "b@example.com", "primary": true}
        ]
    }))?;
    let result = SchemaRegistry::scim_v2().validator().validate_user(&user);

    assert!(result.is_err());
    Ok(())
}

#[test]
fn registry_validation_shortcut_accepts_valid_user() -> Result<(), Box<dyn std::error::Error>> {
    let user = User::builder().user_name("sebas@example.com").build()?;
    SchemaRegistry::scim_v2().validate_user(&user)?;
    Ok(())
}

#[test]
fn strict_validation_rejects_non_canonical_email_type() -> Result<(), Box<dyn std::error::Error>> {
    let user: User = serde_json::from_value(serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "emails": [{"value": "sebas@example.com", "type": "office"}]
    }))?;

    let result = SchemaRegistry::scim_v2()
        .validator()
        .mode(ValidationMode::Strict)
        .validate_user(&user);

    assert!(result.is_err());
    Ok(())
}

#[test]
fn generic_validation_rejects_wrong_attribute_type() {
    let resource = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "active": "true"
    });

    let result = SchemaRegistry::scim_v2()
        .validator()
        .validate_resource(&resource);

    assert!(result.is_err());
}

#[test]
fn strict_generic_validation_requires_required_attributes() {
    let resource = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "active": true
    });

    let result = SchemaRegistry::scim_v2()
        .validator()
        .mode(ValidationMode::Strict)
        .validate_resource(&resource);

    assert!(result.is_err());
}

#[test]
fn generic_validation_rejects_non_array_multi_valued_attribute() {
    let resource = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "emails": {"value": "sebas@example.com", "type": "work"}
    });

    let result = SchemaRegistry::scim_v2()
        .validator()
        .validate_resource(&resource);

    assert!(result.is_err());
}

#[test]
fn generic_validation_rejects_bad_canonical_subattribute() {
    let resource = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "emails": [{"value": "sebas@example.com", "type": "office"}]
    });

    let result = SchemaRegistry::scim_v2()
        .validator()
        .validate_resource(&resource);

    assert!(result.is_err());
}

#[test]
fn generic_validation_rejects_non_canonical_user_group_type() {
    let resource = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "groups": [{"value": "group-1", "type": "nested"}]
    });

    let result = SchemaRegistry::scim_v2()
        .validator()
        .validate_resource(&resource);

    assert!(result.is_err());
}

#[test]
fn generic_validation_rejects_invalid_binary_values() -> Result<(), Box<dyn std::error::Error>> {
    let valid = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "sebas@example.com",
        "x509Certificates": [{"value": "TWFu"}]
    });
    SchemaRegistry::scim_v2()
        .validator()
        .validate_resource(&valid)?;

    let invalid = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "sebas@example.com",
        "x509Certificates": [{"value": "not base64!"}]
    });
    let error = SchemaRegistry::scim_v2()
        .validator()
        .validate_resource(&invalid)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid binary value error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(error.detail().contains("base64"));
    Ok(())
}

#[test]
fn strict_generic_validation_rejects_unknown_core_attribute() {
    let resource = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "unknown": true
    });

    let result = SchemaRegistry::scim_v2()
        .validator()
        .mode(ValidationMode::Strict)
        .validate_resource(&resource);

    assert!(result.is_err());
}

#[test]
fn strict_generic_validation_rejects_duplicate_schema_urns(
) -> Result<(), Box<dyn std::error::Error>> {
    let resource = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA, CORE_USER_SCHEMA],
        "userName": "sebas@example.com"
    });

    let error = SchemaRegistry::scim_v2()
        .validator()
        .mode(ValidationMode::Strict)
        .validate_resource(&resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalidValue error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(error.detail().contains("duplicate schema URI"));
    Ok(())
}

#[test]
fn strict_generic_validation_rejects_extension_without_top_level_schema(
) -> Result<(), Box<dyn std::error::Error>> {
    let resource = serde_json::json!({
        "schemas": [ENTERPRISE_USER_SCHEMA],
        ENTERPRISE_USER_SCHEMA: {
            "department": "Engineering"
        }
    });

    let error = SchemaRegistry::scim_v2()
        .validator()
        .mode(ValidationMode::Strict)
        .validate_resource(&resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalidValue error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(error.detail().contains("top-level resource schema"));
    Ok(())
}

#[test]
fn strict_generic_validation_rejects_multiple_top_level_schemas(
) -> Result<(), Box<dyn std::error::Error>> {
    let resource = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA, CORE_GROUP_SCHEMA],
        "userName": "sebas@example.com",
        "displayName": "Admins"
    });

    let error = SchemaRegistry::scim_v2()
        .validator()
        .mode(ValidationMode::Strict)
        .validate_resource(&resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalidValue error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(error
        .detail()
        .contains("multiple top-level resource schemas"));
    Ok(())
}

#[test]
fn strict_generic_validation_accepts_user_with_enterprise_extension(
) -> Result<(), Box<dyn std::error::Error>> {
    let resource = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA],
        "userName": "sebas@example.com",
        ENTERPRISE_USER_SCHEMA: {
            "department": "Engineering"
        }
    });

    SchemaRegistry::scim_v2()
        .validator()
        .mode(ValidationMode::Strict)
        .validate_resource(&resource)?;
    Ok(())
}

#[test]
fn strict_generic_validation_rejects_declared_extension_without_object(
) -> Result<(), Box<dyn std::error::Error>> {
    let resource = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA],
        "userName": "sebas@example.com"
    });

    let error = SchemaRegistry::scim_v2()
        .validator()
        .mode(ValidationMode::Strict)
        .validate_resource(&resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalidValue error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(error.detail().contains("extension object is missing"));
    Ok(())
}

#[test]
fn strict_generic_validation_enforces_required_resource_type_extensions(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = SchemaRegistry::scim_v2();
    let mut user_resource_type = ResourceType::user();
    user_resource_type.schema_extensions[0].required = true;
    registry.register_resource_type(user_resource_type)?;

    let missing_extension = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "sebas@example.com"
    });
    let error = registry
        .validator()
        .mode(ValidationMode::Strict)
        .validate_resource(&missing_extension)
        .err()
        .ok_or_else(|| std::io::Error::other("expected required extension error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(error.detail().contains("requires schema extension"));

    let valid = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA],
        "userName": "sebas@example.com",
        ENTERPRISE_USER_SCHEMA: {
            "department": "Engineering"
        }
    });
    registry
        .validator()
        .mode(ValidationMode::Strict)
        .validate_resource(&valid)?;

    Ok(())
}

#[test]
fn strict_generic_validation_accepts_registered_custom_resource_type(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = SchemaRegistry::new();
    let schema_urn = "urn:example:params:scim:schemas:core:2.0:Device";
    registry.register_schema(
        Schema::builder(schema_urn)
            .name("Device")
            .schema_attribute(
                SchemaAttribute::builder("schemas", AttributeType::String)
                    .multi_valued(true)
                    .required(true)
                    .case_exact(true)
                    .build(),
            )
            .schema_attribute(
                SchemaAttribute::builder("displayName", AttributeType::String)
                    .required(true)
                    .build(),
            )
            .build()?,
    )?;
    registry.register_resource_type(ResourceType {
        schemas: vec![RESOURCE_TYPE_SCHEMA.to_owned()],
        id: "Device".to_owned(),
        name: "Device".to_owned(),
        endpoint: "/Devices".to_owned(),
        schema: schema_urn.to_owned(),
        description: Some("Managed device".to_owned()),
        schema_extensions: Vec::new(),
    })?;

    let valid = serde_json::json!({
        "schemas": [schema_urn],
        "displayName": "Laptop"
    });
    registry
        .validator()
        .mode(ValidationMode::Strict)
        .validate_resource(&valid)?;

    let missing_required = serde_json::json!({
        "schemas": [schema_urn]
    });
    let error = registry
        .validator()
        .mode(ValidationMode::Strict)
        .validate_resource(&missing_required)
        .err()
        .ok_or_else(|| std::io::Error::other("expected missing required attribute error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(error.detail().contains("displayName is required"));
    Ok(())
}

#[test]
fn generic_validation_validates_custom_extension_schema() -> Result<(), Box<dyn std::error::Error>>
{
    let mut registry = SchemaRegistry::scim_v2();
    let urn = "urn:example:params:scim:schemas:extension:billing:2.0:User";
    registry.register_extension(
        Schema::builder(urn)
            .attribute("plan", AttributeType::String)
            .attribute("seats", AttributeType::Integer)
            .build()?,
    )?;

    let resource = serde_json::json!({
        "schemas": [
            "urn:ietf:params:scim:schemas:core:2.0:User",
            urn
        ],
        "userName": "sebas@example.com",
        urn: {
            "plan": "enterprise",
            "seats": 25
        }
    });

    registry
        .validator()
        .mode(ValidationMode::Strict)
        .validate_resource(&resource)?;

    let invalid = serde_json::json!({
        "schemas": [
            "urn:ietf:params:scim:schemas:core:2.0:User",
            urn
        ],
        "userName": "sebas@example.com",
        urn: {
            "plan": "enterprise",
            "seats": "25"
        }
    });
    assert!(registry
        .validator()
        .mode(ValidationMode::Strict)
        .validate_resource(&invalid)
        .is_err());

    Ok(())
}

#[test]
fn email_identity_prefers_primary_then_first_then_user_name(
) -> Result<(), Box<dyn std::error::Error>> {
    let user: User = serde_json::from_value(serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "username@example.com",
        "emails": [
            {"value": "secondary@example.com", "primary": false},
            {"value": "PRIMARY@EXAMPLE.COM", "primary": true}
        ]
    }))?;
    assert_eq!(
        canonical_email_identity(&user)?,
        "primary@example.com".to_owned()
    );

    let fallback_first: User = serde_json::from_value(serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "username@example.com",
        "emails": [{"value": "FIRST@EXAMPLE.COM"}]
    }))?;
    assert_eq!(
        canonical_email_identity(&fallback_first)?,
        "first@example.com".to_owned()
    );

    let fallback_user_name = User::builder().user_name("USERNAME@EXAMPLE.COM").build()?;
    assert_eq!(
        canonical_email_identity(&fallback_user_name)?,
        "username@example.com".to_owned()
    );
    Ok(())
}

#[test]
fn email_identity_policy_rejects_invalid_email_values() -> Result<(), Box<dyn std::error::Error>> {
    assert!(is_usable_email_address("ada@example.com"));
    assert!(!is_usable_email_address("not an email"));

    let user: User = serde_json::from_value(serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "ada@example.com",
        "emails": [{"value": "bad value"}]
    }))?;

    assert!(validate_email_identity(&user).is_err());
    Ok(())
}

#[test]
fn normal_scim_validation_does_not_require_email_identity() -> Result<(), Box<dyn std::error::Error>>
{
    let user = User::builder().user_name("non-email-user-name").build()?;

    SchemaRegistry::scim_v2().validate_user(&user)?;
    assert!(validate_email_identity(&user).is_err());
    Ok(())
}
