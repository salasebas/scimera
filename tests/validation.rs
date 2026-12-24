use scimera::v2::error::{
    AttributeError, ExtensionError, JsonValueKind, MutabilityError, MutabilityRule, SchemaError,
    SchemaSetError, SensitiveError, SensitiveRule,
};
use scimera::v2::{
    canonical_email_identity, is_usable_email_address, validate_email_values, AttributeType,
    EnterpriseUser, Group, Manager, Meta, Mutability, ResourceOperation, ResourceType, Returned,
    Schema, SchemaAttribute, SchemaRegistry, Scim, ScimError, ScimStatus, ScimType, User,
    CORE_GROUP_SCHEMA, CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA, RESOURCE_TYPE_SCHEMA,
};

fn user_resource_with(
    name: &str,
    value: serde_json::Value,
) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let mut resource = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "sebas@example.com"
    });
    resource
        .as_object_mut()
        .ok_or_else(|| std::io::Error::other("expected user resource object"))?
        .insert(name.to_owned(), value);
    Ok(resource)
}

struct FailingSerialize;

impl serde::Serialize for FailingSerialize {
    fn serialize<S>(&self, _serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        Err(serde::ser::Error::custom("serde-validation-sentinel"))
    }
}

#[test]
fn strict_validation_requires_user_name() -> Result<(), Box<dyn std::error::Error>> {
    let user = User::builder().active(true).build();
    let result = Scim::default().validate(&user, ResourceOperation::CreateRequest);

    assert!(result.is_err());
    Ok(())
}

#[test]
fn validates_primary_uniqueness() -> Result<(), Box<dyn std::error::Error>> {
    let user: User = serde_json::from_value(serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "emails": [
            {"value": "a@example.com", "primary": true},
            {"value": "b@example.com", "primary": true}
        ]
    }))?;
    let result = Scim::default().validate_tolerant(&user, ResourceOperation::CreateRequest);

    assert!(result.is_err());
    Ok(())
}

#[test]
fn tolerant_validation_accepts_valid_user() -> Result<(), Box<dyn std::error::Error>> {
    let user = User::builder().user_name("sebas@example.com").build();
    Scim::default().validate_tolerant(&user, ResourceOperation::CreateRequest)?;
    Ok(())
}

#[test]
fn strict_validation_rejects_non_canonical_email_type() -> Result<(), Box<dyn std::error::Error>> {
    let user: User = serde_json::from_value(serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "emails": [{"value": "sebas@example.com", "type": "office"}]
    }))?;

    let result = Scim::default().validate(&user, ResourceOperation::CreateRequest);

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

    let result = Scim::default().validate_tolerant(&resource, ResourceOperation::CreateRequest);

    assert!(result.is_err());
}

#[test]
fn strict_generic_validation_requires_required_attributes() {
    let resource = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "active": true
    });

    let result = Scim::default().validate(&resource, ResourceOperation::CreateRequest);

    assert!(result.is_err());
}

#[test]
fn generic_validation_rejects_non_array_multi_valued_attribute() {
    let resource = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "emails": {"value": "sebas@example.com", "type": "work"}
    });

    let result = Scim::default().validate_tolerant(&resource, ResourceOperation::CreateRequest);

    assert!(result.is_err());
}

#[test]
fn generic_validation_rejects_bad_canonical_subattribute() {
    let resource = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "emails": [{"value": "sebas@example.com", "type": "office"}]
    });

    let result = Scim::default().validate_tolerant(&resource, ResourceOperation::CreateRequest);

    assert!(result.is_err());
}

#[test]
fn generic_validation_rejects_non_canonical_user_group_type(
) -> Result<(), Box<dyn std::error::Error>> {
    let resource = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "groups": [{"value": "group-1", "type": "nested"}]
    });

    let error = Scim::default()
        .validate_tolerant(&resource, ResourceOperation::CreateRequest)
        .err()
        .ok_or("expected a canonical value error")?;

    assert!(matches!(
        error,
        ScimError::Schema(SchemaError::Attribute(AttributeError::CanonicalValue { ref path }))
            if path == &format!("{CORE_USER_SCHEMA}.groups.type")
    ));
    Ok(())
}

#[test]
fn generic_validation_rejects_invalid_binary_values() -> Result<(), Box<dyn std::error::Error>> {
    let valid = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "sebas@example.com",
        "x509Certificates": [{"value": "TWFu"}]
    });
    Scim::default().validate_tolerant(&valid, ResourceOperation::CreateRequest)?;

    let invalid = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "sebas@example.com",
        "x509Certificates": [{"value": "not base64!"}]
    });
    let error = Scim::default()
        .validate_tolerant(&invalid, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid binary value error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Schema(SchemaError::Attribute(AttributeError::Base64 { ref path }))
            if path == &format!("{CORE_USER_SCHEMA}.x509Certificates.value")
    ));
    Ok(())
}

#[test]
fn strict_generic_validation_rejects_unknown_core_attribute() {
    let resource = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "unknown": true
    });

    let result = Scim::default().validate(&resource, ResourceOperation::CreateRequest);

    assert!(result.is_err());
}

#[test]
fn strict_generic_validation_rejects_top_level_core_schema_object(
) -> Result<(), Box<dyn std::error::Error>> {
    let resource = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "sebas@example.com",
        CORE_USER_SCHEMA: {
            "password": "shadow-secret"
        }
    });

    let error = Scim::default()
        .validate(&resource, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalidValue error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Schema(SchemaError::Extension(ExtensionError::TopLevelObject {
            ref schema
        })) if schema == CORE_USER_SCHEMA
    ));
    Ok(())
}

#[test]
fn strict_generic_validation_rejects_duplicate_schema_urns(
) -> Result<(), Box<dyn std::error::Error>> {
    let resource = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA, CORE_USER_SCHEMA],
        "userName": "sebas@example.com"
    });

    let error = Scim::default()
        .validate(&resource, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalidValue error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Schema(SchemaError::SchemaSet(SchemaSetError::Duplicate {
            ref schema
        })) if schema == CORE_USER_SCHEMA
    ));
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

    let error = Scim::default()
        .validate(&resource, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalidValue error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Schema(SchemaError::SchemaSet(SchemaSetError::MissingTopLevel))
    ));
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

    let error = Scim::default()
        .validate(&resource, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalidValue error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Schema(SchemaError::SchemaSet(
            SchemaSetError::AmbiguousTopLevel { ref schemas }
        )) if schemas == &[CORE_USER_SCHEMA.to_owned(), CORE_GROUP_SCHEMA.to_owned()]
    ));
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

    Scim::default().validate(&resource, ResourceOperation::CreateRequest)?;
    Ok(())
}

#[test]
fn typed_user_validation_rejects_raw_enterprise_extension_map(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = User::builder().user_name("sebas@example.com").build();
    user.schemas.push(ENTERPRISE_USER_SCHEMA.to_owned());
    user.extensions.insert(
        ENTERPRISE_USER_SCHEMA.to_owned(),
        serde_json::json!({"department": "Engineering"}),
    );

    let error = Scim::default()
        .validate(&user, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected raw EnterpriseUser rejection"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Schema(SchemaError::Extension(
            ExtensionError::TypedContainerRequired { ref schema, ref path }
        )) if schema == ENTERPRISE_USER_SCHEMA && path == "User.enterprise_user"
    ));
    Ok(())
}

#[test]
fn strict_typed_user_validation_calls_enterprise_user_validator(
) -> Result<(), Box<dyn std::error::Error>> {
    let user = User::builder()
        .user_name("sebas@example.com")
        .enterprise_user(
            EnterpriseUser::builder()
                .manager(Manager {
                    value: Some(String::new()),
                    ..Manager::default()
                })
                .build(),
        )
        .build();

    let error = Scim::default()
        .validate(&user, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected EnterpriseUser validation error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Schema(SchemaError::Attribute(AttributeError::Policy {
            ref path,
            ref rule
        })) if path == "EnterpriseUser.manager.value" && rule == "nonEmpty"
    ));
    Ok(())
}

#[test]
fn strict_generic_validation_rejects_declared_extension_without_object(
) -> Result<(), Box<dyn std::error::Error>> {
    let resource = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA],
        "userName": "sebas@example.com"
    });

    let error = Scim::default()
        .validate(&resource, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalidValue error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Schema(SchemaError::Extension(ExtensionError::MissingObject {
            ref schema
        })) if schema == ENTERPRISE_USER_SCHEMA
    ));
    Ok(())
}

#[test]
fn strict_generic_validation_enforces_required_resource_type_extensions(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = SchemaRegistry::scim_v2();
    let mut user_resource_type = ResourceType::user();
    user_resource_type.schema_extensions[0].required = true;
    registry.register_resource_type(user_resource_type)?;
    let scim = Scim::new(registry);

    let missing_extension = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "sebas@example.com"
    });
    let error = scim
        .validate(&missing_extension, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected required extension error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Schema(SchemaError::Extension(
            ExtensionError::MissingRequiredSchema {
                ref resource_schema,
                ref extension_schema
            }
        )) if resource_schema == CORE_USER_SCHEMA && extension_schema == ENTERPRISE_USER_SCHEMA
    ));

    let declared_without_object = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA],
        "userName": "sebas@example.com"
    });
    let error = scim
        .validate(&declared_without_object, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected required extension object error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Schema(SchemaError::Extension(ExtensionError::MissingObject {
            ref schema
        })) if schema == ENTERPRISE_USER_SCHEMA
    ));

    let valid = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA],
        "userName": "sebas@example.com",
        ENTERPRISE_USER_SCHEMA: {
            "department": "Engineering"
        }
    });
    scim.validate(&valid, ResourceOperation::CreateRequest)?;

    Ok(())
}

#[test]
fn strict_generic_validation_accepts_registered_custom_resource_type(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = SchemaRegistry::empty();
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
        meta: None,
        schema_extensions: Vec::new(),
    })?;
    let scim = Scim::new(registry);

    let valid = serde_json::json!({
        "schemas": [schema_urn],
        "displayName": "Laptop"
    });
    scim.validate(&valid, ResourceOperation::CreateRequest)?;

    let missing_required = serde_json::json!({
        "schemas": [schema_urn]
    });
    let error = scim
        .validate(&missing_required, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected missing required attribute error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Schema(SchemaError::Attribute(AttributeError::MissingRequired {
            ref path
        })) if path == &format!("{schema_urn}.displayName")
    ));
    Ok(())
}

#[test]
fn strict_generic_validation_validates_listed_custom_extension_schema(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = SchemaRegistry::scim_v2();
    let urn = "urn:example:params:scim:schemas:extension:billing:2.0:User";
    registry.register_optional_extension(
        CORE_USER_SCHEMA,
        Schema::builder(urn)
            .attribute("plan", AttributeType::String)
            .attribute("seats", AttributeType::Integer)
            .build()?,
    )?;
    let scim = Scim::new(registry);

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

    scim.validate(&resource, ResourceOperation::CreateRequest)?;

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
    assert!(scim
        .validate(&invalid, ResourceOperation::CreateRequest)
        .is_err());

    Ok(())
}

#[test]
fn strict_generic_validation_rejects_unlisted_registered_extension(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = SchemaRegistry::scim_v2();
    let urn = "urn:example:params:scim:schemas:extension:billing:2.0:User";
    registry.register_schema(
        Schema::builder(urn)
            .attribute("plan", AttributeType::String)
            .build()?,
    )?;
    let scim = Scim::new(registry);

    let resource = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA, urn],
        "userName": "sebas@example.com",
        urn: {
            "plan": "enterprise"
        }
    });
    let error = scim
        .validate(&resource, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected unlisted extension error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Schema(SchemaError::Extension(
            ExtensionError::WrongApplicability {
                ref resource_schema,
                ref extension_schema
            }
        )) if resource_schema == CORE_USER_SCHEMA && extension_schema == urn
    ));
    Ok(())
}

#[test]
fn non_strict_generic_validation_accepts_registered_unlisted_extension(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = SchemaRegistry::scim_v2();
    let urn = "urn:example:params:scim:schemas:extension:billing:2.0:User";
    registry.register_schema(
        Schema::builder(urn)
            .attribute("plan", AttributeType::String)
            .build()?,
    )?;
    let scim = Scim::new(registry);

    let resource = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA, urn],
        "userName": "sebas@example.com",
        urn: {
            "plan": "enterprise"
        }
    });

    scim.validate_tolerant(&resource, ResourceOperation::CreateRequest)?;
    Ok(())
}

#[test]
fn response_operation_validation_rejects_user_password() -> Result<(), Box<dyn std::error::Error>> {
    let resource = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "sebas@example.com",
        "password": "secret"
    });
    let scim = Scim::default();
    let error = scim
        .validate_tolerant(&resource, ResourceOperation::Response)
        .err()
        .ok_or_else(|| std::io::Error::other("expected sensitive response error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::Sensitive));
    assert_eq!(error.status(), ScimStatus::FORBIDDEN);
    assert!(matches!(
        &error,
        ScimError::Schema(SchemaError::Sensitive(SensitiveError::Policy {
            path,
            rule: SensitiveRule::WriteOnly,
            operation: ResourceOperation::Response
        })) if path == &format!("{CORE_USER_SCHEMA}.password")
    ));
    let wire = serde_json::to_string(&error.to_error_response())?;
    assert!(!wire.contains("secret"));
    assert!(!wire.contains("password"));

    let user: User = serde_json::from_value(resource)?;
    let error = scim
        .validate_tolerant(&user, ResourceOperation::Response)
        .err()
        .ok_or_else(|| std::io::Error::other("expected sensitive user response error"))?;
    assert_eq!(error.scim_type(), Some(ScimType::Sensitive));
    Ok(())
}

#[test]
fn patch_result_can_be_validated_and_stored_with_its_secrets(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:secret:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_optional_extension(
        CORE_USER_SCHEMA,
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("pin", AttributeType::String)
                    .mutability(Mutability::WriteOnly)
                    .build(),
            )
            .schema_attribute(
                SchemaAttribute::builder("hint", AttributeType::String)
                    .returned(Returned::Never)
                    .build(),
            )
            .build()?,
    )?;
    let scim = Scim::new(registry);
    let secrets = serde_json::json!({"pin": "1234", "hint": "pet"});
    let mut document = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA, urn],
        "id": "usr_123",
        "userName": "sebas@example.com",
        "password": "secret",
        urn: secrets
    });
    let mut user: User = serde_json::from_value(document.clone())?;
    let patch = scim.patch(
        r#"{
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
            "Operations": [{"op": "add", "path": "title", "value": "Guide"}]
        }"#,
    )?;

    patch.apply(&mut user)?;
    patch.apply(&mut document)?;

    scim.validate(&user, ResourceOperation::PatchResult)?;
    scim.validate(&document, ResourceOperation::PatchResult)?;
    assert_eq!(user.password.as_deref(), Some("secret"));
    assert_eq!(document["password"], "secret");
    assert_eq!(user.extensions[urn], secrets);
    assert_eq!(document[urn], secrets);
    assert!(scim.validate(&user, ResourceOperation::Response).is_err());
    assert!(scim
        .validate(&document, ResourceOperation::Response)
        .is_err());

    user.user_name = None;
    assert!(scim
        .validate(&user, ResourceOperation::PatchResult)
        .is_err());
    Ok(())
}

#[test]
fn user_with_two_passwords_is_rejected() {
    let mut user = User::builder().user_name("ada").build();
    user.password = Some("first-secret".to_owned());
    user.extensions
        .insert("password".to_owned(), serde_json::json!(["second-secret"]));

    for operation in [
        ResourceOperation::CreateRequest,
        ResourceOperation::ReplaceRequest,
        ResourceOperation::PatchResult,
        ResourceOperation::Response,
    ] {
        let error = Scim::default().validate(&user, operation).err();
        assert!(error.is_some(), "{operation:?}");
        assert!(!format!("{error:?}").contains("-secret"), "{operation:?}");
    }
}

#[test]
fn typed_password_follows_the_registered_schema() -> Result<(), Box<dyn std::error::Error>> {
    let standard = SchemaRegistry::scim_v2()
        .get(CORE_USER_SCHEMA)
        .ok_or("expected the User schema")?
        .clone();
    let mut without_password = standard.clone();
    without_password
        .attributes
        .retain(|attribute| attribute.name != "password");
    let mut required_password = standard;
    for attribute in &mut required_password.attributes {
        attribute.required |= attribute.name == "password";
    }

    for (schema, password, valid) in [
        (&without_password, Some("secret"), false),
        (&without_password, None, true),
        (&required_password, Some("secret"), true),
        (&required_password, None, false),
    ] {
        let mut registry = SchemaRegistry::scim_v2();
        registry.register_schema(schema.clone())?;
        let scim = Scim::new(registry);
        let mut document = serde_json::json!({
            "schemas": [CORE_USER_SCHEMA],
            "userName": "sebas@example.com"
        });
        if let Some(password) = password {
            document["password"] = password.into();
        }
        let user: User = serde_json::from_value(document.clone())?;
        for operation in [
            ResourceOperation::CreateRequest,
            ResourceOperation::PatchResult,
        ] {
            assert_eq!(scim.validate(&document, operation).is_ok(), valid);
            assert_eq!(scim.validate(&user, operation).is_ok(), valid);
        }
    }
    Ok(())
}

#[test]
fn response_operation_validation_rejects_sensitive_extension_metadata(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = SchemaRegistry::scim_v2();
    let urn = "urn:example:params:scim:schemas:extension:secret:2.0:User";
    registry.register_schema(
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("secretCode", AttributeType::String)
                    .returned(Returned::Never)
                    .build(),
            )
            .schema_attribute(
                SchemaAttribute::builder("apiToken", AttributeType::String)
                    .mutability(Mutability::WriteOnly)
                    .build(),
            )
            .build()?,
    )?;
    let scim = Scim::new(registry);

    for (attribute, value) in [
        ("secretCode", serde_json::json!("hidden")),
        ("apiToken", serde_json::json!("token")),
    ] {
        let resource = serde_json::json!({
            "schemas": [CORE_USER_SCHEMA, urn],
            "userName": "sebas@example.com",
            urn: {
                attribute: value
            }
        });
        let error = scim
            .validate_tolerant(&resource, ResourceOperation::Response)
            .err()
            .ok_or_else(|| std::io::Error::other("expected sensitive extension error"))?;

        assert_eq!(error.scim_type(), Some(ScimType::Sensitive));
        let expected_rule = if attribute == "apiToken" {
            SensitiveRule::WriteOnly
        } else {
            SensitiveRule::ReturnedNever
        };
        assert!(matches!(
            error,
            ScimError::Schema(SchemaError::Sensitive(SensitiveError::Policy {
                ref path,
                rule,
                operation: ResourceOperation::Response
            })) if path == &format!("{urn}.{attribute}") && rule == expected_rule
        ));
    }
    Ok(())
}

#[test]
fn create_and_replace_operation_validation_reject_read_only_user_attributes(
) -> Result<(), Box<dyn std::error::Error>> {
    for operation in [
        ResourceOperation::CreateRequest,
        ResourceOperation::ReplaceRequest,
    ] {
        for (attribute, value) in [
            ("id", serde_json::json!("usr_123")),
            (
                "meta",
                serde_json::json!({
                    "resourceType": "User"
                }),
            ),
            (
                "groups",
                serde_json::json!([
                    {
                        "value": "grp_123",
                        "type": "direct"
                    }
                ]),
            ),
        ] {
            let resource = user_resource_with(attribute, value)?;
            let error = Scim::default()
                .validate_tolerant(&resource, operation)
                .err()
                .ok_or_else(|| std::io::Error::other("expected readOnly operation error"))?;

            assert_eq!(error.scim_type(), Some(ScimType::Mutability));
            assert!(matches!(
                error,
                ScimError::Schema(SchemaError::Mutability(MutabilityError::Operation {
                    ref path,
                    rule: MutabilityRule::ReadOnly,
                    operation: actual_operation
                })) if path == &format!("{CORE_USER_SCHEMA}.{attribute}")
                    && actual_operation == operation
            ));
        }
    }
    Ok(())
}

#[test]
fn typed_group_operation_validation_rejects_read_only_create_id(
) -> Result<(), Box<dyn std::error::Error>> {
    let group: Group = serde_json::from_value(serde_json::json!({
        "schemas": [CORE_GROUP_SCHEMA],
        "id": "grp_123",
        "displayName": "Admins"
    }))?;
    let error = Scim::default()
        .validate_tolerant(&group, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected group readOnly operation error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::Mutability));
    assert!(matches!(
        error,
        ScimError::Schema(SchemaError::Mutability(MutabilityError::Operation {
            ref path,
            rule: MutabilityRule::ReadOnly,
            operation: ResourceOperation::CreateRequest
        })) if path == &format!("{CORE_GROUP_SCHEMA}.id")
    ));
    Ok(())
}

#[test]
fn structural_validation_accepts_rfc_response_server_managed_fields(
) -> Result<(), Box<dyn std::error::Error>> {
    let resource: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/rfc7643/user.json"))?;

    Scim::default().validate_tolerant(&resource, ResourceOperation::Response)?;
    Ok(())
}

#[test]
fn structural_validation_accepts_valid_meta_version() -> Result<(), Box<dyn std::error::Error>> {
    let resource = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "sebas@example.com",
        "meta": {
            "resourceType": "User",
            "version": "W/\"abc\""
        }
    });

    Scim::default().validate_tolerant(&resource, ResourceOperation::Response)?;
    Ok(())
}

#[test]
fn structural_validation_rejects_invalid_meta_version() -> Result<(), Box<dyn std::error::Error>> {
    let resource = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "sebas@example.com",
        "meta": {
            "resourceType": "User",
            "version": "not-an-etag"
        }
    });

    let error = Scim::default()
        .validate_tolerant(&resource, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid meta.version error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        &error,
        ScimError::Schema(SchemaError::Attribute(AttributeError::ETag {
            path,
            source: _
        })) if path == &format!("{CORE_USER_SCHEMA}.meta.version")
    ));
    assert!(std::error::Error::source(&error).is_some());
    let wire = serde_json::to_string(&error.to_error_response())?;
    assert!(!wire.contains("not-an-etag"));
    Ok(())
}

#[test]
fn typed_user_validation_rejects_invalid_meta_version() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = User::builder().user_name("sebas@example.com").build();
    user.meta = Some(Meta::user().version("not-an-etag"));

    let error = Scim::default()
        .validate_tolerant(&user, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid user meta.version error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Schema(SchemaError::Attribute(AttributeError::ETag {
            ref path,
            source: _
        })) if path == &format!("{CORE_USER_SCHEMA}.meta.version")
    ));
    Ok(())
}

#[test]
fn typed_group_validation_rejects_invalid_meta_version() -> Result<(), Box<dyn std::error::Error>> {
    let mut group = Group::builder().display_name("Admins").build();
    group.meta = Some(Meta::group().version("not-an-etag"));

    let error = Scim::default()
        .validate_tolerant(&group, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid group meta.version error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Schema(SchemaError::Attribute(AttributeError::ETag {
            ref path,
            source: _
        })) if path == &format!("{CORE_GROUP_SCHEMA}.meta.version")
    ));
    Ok(())
}

#[test]
fn output_operation_wraps_malformed_server_resource_as_internal(
) -> Result<(), Box<dyn std::error::Error>> {
    let resource = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "sebas@example.com",
        "active": "not-a-boolean"
    });
    let scim = Scim::default();

    let response_error = scim
        .validate_tolerant(&resource, ResourceOperation::Response)
        .err()
        .ok_or_else(|| std::io::Error::other("expected malformed server resource error"))?;
    assert_eq!(response_error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(response_error.scim_type(), None);
    assert!(matches!(
        &response_error,
        ScimError::Schema(SchemaError::ServerResource {
            operation: ResourceOperation::Response,
            source
        }) if matches!(
            source.as_ref(),
            ScimError::Schema(SchemaError::Attribute(AttributeError::Type {
                path,
                expected: JsonValueKind::Boolean,
                actual: JsonValueKind::String
            })) if path == &format!("{CORE_USER_SCHEMA}.active")
        )
    ));

    let request_error = scim
        .validate_tolerant(&resource, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected malformed request resource error"))?;
    assert_eq!(request_error.status(), ScimStatus::BAD_REQUEST);
    assert_eq!(request_error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn date_time_validation_preserves_parse_source_and_redacts_value(
) -> Result<(), Box<dyn std::error::Error>> {
    let sentinel = "invalid-time-sentinel";
    let resource = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "sebas@example.com",
        "meta": {"created": sentinel}
    });
    let error = Scim::default()
        .validate_tolerant(&resource, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected date-time error"))?;

    assert!(matches!(
        &error,
        ScimError::Schema(SchemaError::Attribute(AttributeError::DateTime {
            path,
            source: _
        })) if path == &format!("{CORE_USER_SCHEMA}.meta.created")
    ));
    assert!(std::error::Error::source(&error).is_some());
    assert!(!serde_json::to_string(&error.to_error_response())?.contains(sentinel));
    Ok(())
}

#[test]
fn schema_serialization_preserves_category_and_redacts_diagnostic(
) -> Result<(), Box<dyn std::error::Error>> {
    let source = serde_json::to_value(FailingSerialize)
        .err()
        .ok_or_else(|| std::io::Error::other("expected serde serialization error"))?;
    let error = ScimError::from(SchemaError::Serialization {
        target: "validation-sentinel-target".to_owned(),
        source: source.into(),
    });

    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(error.scim_type(), None);
    assert!(matches!(
        &error,
        ScimError::Schema(SchemaError::Serialization { target, source })
            if target == "validation-sentinel-target"
                && source.category() == serde_json::error::Category::Data
    ));
    assert_eq!(error.public_detail(), "An internal server error occurred.");
    let wire = serde_json::to_string(&error.to_error_response())?;
    assert!(!wire.contains("serde-validation-sentinel"));
    assert!(!wire.contains("validation-sentinel-target"));
    Ok(())
}

#[test]
fn canonical_value_reason_redacts_rejected_value() -> Result<(), Box<dyn std::error::Error>> {
    let sentinel = "canonical-value-sentinel";
    let user: User = serde_json::from_value(serde_json::json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "sebas@example.com",
        "emails": [{"value": "sebas@example.com", "type": sentinel}]
    }))?;
    let error = Scim::default()
        .validate(&user, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected canonical value error"))?;

    assert!(matches!(
        &error,
        ScimError::Schema(SchemaError::Attribute(AttributeError::CanonicalValue {
            path
        })) if path == "emails.type"
    ));
    assert!(!serde_json::to_string(&error.to_error_response())?.contains(sentinel));
    Ok(())
}

#[test]
fn enterprise_extension_decode_preserves_typed_reason_and_redacts_data(
) -> Result<(), Box<dyn std::error::Error>> {
    let sentinel = "extension-data-sentinel";
    let mut user = User::builder().user_name("sebas@example.com").build();
    let error = user
        .set_extension(ENTERPRISE_USER_SCHEMA, serde_json::json!(sentinel))
        .err()
        .ok_or_else(|| std::io::Error::other("expected extension decode error"))?;

    assert!(matches!(
        &error,
        ScimError::Schema(SchemaError::Extension(ExtensionError::Decode {
            schema,
            source: _
        })) if schema == ENTERPRISE_USER_SCHEMA
    ));
    assert!(std::error::Error::source(&error).is_some());
    assert!(!serde_json::to_string(&error.to_error_response())?.contains(sentinel));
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

    let fallback_user_name = User::builder().user_name("USERNAME@EXAMPLE.COM").build();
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

    assert!(validate_email_values(&user).is_err());
    assert!(canonical_email_identity(&user).is_err());

    let without_identity = User::builder()
        .user_name("ada")
        .work_email("ada@example.com")
        .build();
    validate_email_values(&without_identity)?;
    Ok(())
}

#[test]
fn normal_scim_validation_does_not_require_email_identity() -> Result<(), Box<dyn std::error::Error>>
{
    let user = User::builder().user_name("non-email-user-name").build();

    Scim::default().validate_tolerant(&user, ResourceOperation::CreateRequest)?;
    assert!(canonical_email_identity(&user).is_err());
    Ok(())
}
