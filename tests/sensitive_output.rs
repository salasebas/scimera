use scimera::v2::{
    error::{SchemaError, SchemaSetError, SensitiveError, SensitiveRule},
    schema::{Mutability, Returned},
    AttributeType, BulkOperationResponse, BulkRequest, Group, PatchRequest, Projection,
    ResourceOperation, Schema, SchemaAttribute, SchemaRegistry, ScimError, ScimStatus, User,
    ValidationMode, BULK_REQUEST_SCHEMA, CORE_GROUP_SCHEMA, CORE_USER_SCHEMA,
    ENTERPRISE_USER_SCHEMA, PATCH_OP_SCHEMA,
};
use serde_json::{json, Value};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const SECRET: &str = "s3cret-sentinel";
const VAULT_SCHEMA: &str = "urn:example:params:scim:schemas:extension:vault:2.0:User";
const OPERATIONS: [ResourceOperation; 4] = [
    ResourceOperation::CreateRequest,
    ResourceOperation::ReplaceRequest,
    ResourceOperation::PatchResult,
    ResourceOperation::Response,
];

fn vault_registry(returned: Returned) -> Result<SchemaRegistry, ScimError> {
    let pin = || {
        SchemaAttribute::builder("pin", AttributeType::String)
            .mutability(Mutability::WriteOnly)
            .returned(returned)
            .build()
    };
    let complex = |name: &str| {
        SchemaAttribute::builder(name, AttributeType::Complex)
            .sub_attribute(SchemaAttribute::builder("label", AttributeType::String).build())
            .sub_attribute(pin())
    };
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_extension_for_resource(
        CORE_USER_SCHEMA,
        Schema::builder(VAULT_SCHEMA)
            .attribute("label", AttributeType::String)
            .schema_attribute(pin())
            .schema_attribute(complex("box").build())
            .schema_attribute(complex("boxes").multi_valued(true).build())
            .build()?,
        false,
    )?;
    Ok(registry)
}

fn vault_user(extension: Value) -> Value {
    json!({
        "schemas": [CORE_USER_SCHEMA, VAULT_SCHEMA],
        "id": "usr_123",
        "userName": "ada@example.com",
        VAULT_SCHEMA: extension,
    })
}

fn assert_policy(result: Result<(), ScimError>, path: &str, rule: SensitiveRule) {
    assert!(
        matches!(
            &result,
            Err(ScimError::Schema(SchemaError::Sensitive(SensitiveError::Policy {
                path: actual_path,
                rule: actual_rule,
                ..
            }))) if actual_path == path && *actual_rule == rule
        ),
        "expected {rule:?} at {path}, got {result:?}"
    );
}

#[test]
fn no_password_spelling_leaves_projection() -> TestResult {
    let registry = SchemaRegistry::scim_v2();
    for key in ["password", "Password", "PASSWORD"] {
        let mut value = json!({
            "schemas": [CORE_USER_SCHEMA],
            "id": "usr_123",
            "userName": "ada@example.com",
        });
        value[key] = json!(SECRET);
        let user: User = serde_json::from_value(value.clone())?;

        for projection in [
            Projection::from_query(None, None)?,
            Projection::from_query(Some("userName,password"), None)?,
        ] {
            for projected in [
                projection.apply_json(&value)?,
                projection.apply_json_with_registry(&value, &registry)?,
                projection.apply_to_user(&user)?,
            ] {
                assert!(!projected.to_string().contains(SECRET), "{key}");
                assert_eq!(projected["userName"], "ada@example.com");
            }
        }
        let requested = Projection::from_query(Some(key), None)?.apply_json(&value)?;
        assert!(!requested.to_string().contains(SECRET), "{key}");
    }
    Ok(())
}

#[test]
fn default_output_validation_rejects_every_password_spelling() -> TestResult {
    let registry = SchemaRegistry::scim_v2();
    let validator = registry.validator();
    for schema in [CORE_USER_SCHEMA, CORE_GROUP_SCHEMA] {
        for key in ["password", "Password", "PASSWORD"] {
            let mut value = json!({"schemas": [schema], "displayName": "Ada"});
            value[key] = json!(SECRET);
            let user: User = serde_json::from_value(value.clone())?;
            let group: Group = serde_json::from_value(value.clone())?;

            for operation in [ResourceOperation::PatchResult, ResourceOperation::Response] {
                for result in [
                    validator.validate_resource_for_operation(&value, operation),
                    validator.validate_user_for_operation(&user, operation),
                    validator.validate_group_for_operation(&group, operation),
                ] {
                    assert_policy(
                        result,
                        &format!("{CORE_USER_SCHEMA}.password"),
                        SensitiveRule::WriteOnly,
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn extension_password_does_not_allow_a_top_level_password() -> TestResult {
    let urn = "urn:example:params:scim:schemas:extension:wifi:2.0:Group";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_extension(
        Schema::builder(urn)
            .attribute("password", AttributeType::String)
            .build()?,
    )?;
    let mut value = json!({
        "schemas": [CORE_GROUP_SCHEMA, urn],
        "displayName": "Guests",
        urn: {"password": "shared"},
    });
    let validator = registry.validator();
    validator.validate_resource_for_operation(&value, ResourceOperation::Response)?;

    value["PASSWORD"] = json!(SECRET);
    for operation in [ResourceOperation::PatchResult, ResourceOperation::Response] {
        assert_policy(
            validator.validate_resource_for_operation(&value, operation),
            &format!("{CORE_USER_SCHEMA}.password"),
            SensitiveRule::WriteOnly,
        );
    }
    Ok(())
}

#[test]
fn schema_id_that_matches_an_attribute_name_does_not_disable_protection() -> TestResult {
    let mut registry = vault_registry(Returned::Default)?;
    for id in ["password", "pin"] {
        registry.register_extension(Schema::builder(id).build()?)?;
    }
    for (key, path) in [
        ("password", format!("{CORE_USER_SCHEMA}.password")),
        ("pin", format!("{VAULT_SCHEMA}.pin")),
    ] {
        let mut value = vault_user(json!({"label": "keep"}));
        value[key] = json!(SECRET);
        for operation in [ResourceOperation::PatchResult, ResourceOperation::Response] {
            assert_policy(
                registry
                    .validator()
                    .validate_resource_for_operation(&value, operation),
                &path,
                SensitiveRule::WriteOnly,
            );
        }
        let projected =
            Projection::from_query(None, None)?.apply_json_with_registry(&value, &registry)?;
        assert!(!projected.to_string().contains(SECRET), "{key}");
    }
    Ok(())
}

#[test]
fn custom_resource_may_return_its_own_password_attribute() -> TestResult {
    let urn = "urn:example:params:scim:schemas:core:2.0:Door";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(urn)
            .attribute("password", AttributeType::String)
            .build()?,
    )?;
    let mut resource_type = scimera::v2::ResourceType::user();
    resource_type.schema = urn.to_owned();
    resource_type.schema_extensions.clear();
    registry.register_resource_type(resource_type)?;

    registry.validator().validate_resource_for_operation(
        &json!({"schemas": [urn], "password": "speak friend"}),
        ResourceOperation::Response,
    )?;
    Ok(())
}

#[test]
fn write_only_overrides_returned_in_projection_and_validation() -> TestResult {
    let cases = [
        (json!({"label": "keep", "pin": SECRET}), "pin"),
        (json!({"label": "keep", "PIN": SECRET}), "pin"),
        (
            json!({"label": "keep", "box": {"label": "b", "pin": SECRET}}),
            "box.pin",
        ),
        (
            json!({"label": "keep", "Box": {"label": "b", "Pin": SECRET}}),
            "box.pin",
        ),
        (
            json!({"label": "keep", "boxes": [{"label": "b"}, {"pin": SECRET}]}),
            "boxes.pin",
        ),
    ];
    for returned in [Returned::Default, Returned::Always, Returned::Request] {
        let registry = vault_registry(returned)?;
        for (extension, path) in &cases {
            let value = vault_user(extension.clone());
            assert_policy(
                registry
                    .validator()
                    .validate_resource_for_operation(&value, ResourceOperation::Response),
                &format!("{VAULT_SCHEMA}.{path}"),
                SensitiveRule::WriteOnly,
            );

            let label = format!("{VAULT_SCHEMA}:label");
            let requested = format!("{label},{VAULT_SCHEMA}:{path}");
            for attributes in [None, Some(label.as_str()), Some(requested.as_str())] {
                let projected = Projection::from_query(attributes, None)?
                    .apply_json_with_registry(&value, &registry)?;
                assert!(
                    !projected.to_string().contains(SECRET),
                    "{returned:?} {path} {attributes:?}: {projected}"
                );
                assert_eq!(projected[VAULT_SCHEMA]["label"], "keep");
                registry
                    .validator()
                    .validate_resource_for_operation(&projected, ResourceOperation::Response)?;
            }
        }
    }
    Ok(())
}

#[test]
fn returned_never_ignores_attribute_and_container_case() -> TestResult {
    let urn = "urn:example:params:scim:schemas:extension:audit:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_extension(
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("internalNote", AttributeType::String)
                    .returned(Returned::Never)
                    .build(),
            )
            .build()?,
    )?;
    let container = urn.to_ascii_uppercase();
    let value = json!({
        "schemas": [CORE_USER_SCHEMA, urn],
        "userName": "ada@example.com",
        container: {"INTERNALNOTE": SECRET},
    });

    assert_policy(
        registry
            .validator()
            .validate_resource_for_operation(&value, ResourceOperation::Response),
        &format!("{urn}.internalNote"),
        SensitiveRule::ReturnedNever,
    );
    Ok(())
}

#[test]
fn extension_policy_does_not_hide_a_core_attribute_with_the_same_name() -> TestResult {
    let urn = "urn:example:params:scim:schemas:extension:alias:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_extension(
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("displayName", AttributeType::String)
                    .mutability(Mutability::WriteOnly)
                    .build(),
            )
            .build()?,
    )?;
    let value = json!({
        "schemas": [urn, CORE_USER_SCHEMA],
        "userName": "ada@example.com",
        "displayName": "Ada",
        urn: {"displayName": SECRET},
    });

    let projected =
        Projection::from_query(None, None)?.apply_json_with_registry(&value, &registry)?;
    assert_eq!(projected["displayName"], "Ada");
    assert!(!projected.to_string().contains(SECRET));
    registry
        .validator()
        .validate_resource_for_operation(&projected, ResourceOperation::Response)?;
    Ok(())
}

#[test]
fn default_operation_validation_requires_a_top_level_schema() -> TestResult {
    let registry = SchemaRegistry::scim_v2();
    let validator = registry.validator().mode(ValidationMode::Lax);
    for schemas in [json!([]), json!([ENTERPRISE_USER_SCHEMA])] {
        let value = json!({"schemas": schemas, "displayName": "Ada"});
        let user: User = serde_json::from_value(value.clone())?;
        let group: Group = serde_json::from_value(value.clone())?;

        for operation in OPERATIONS {
            let is_request = matches!(
                operation,
                ResourceOperation::CreateRequest | ResourceOperation::ReplaceRequest
            );
            for result in [
                validator.validate_resource_for_operation(&value, operation),
                validator.validate_user_for_operation(&user, operation),
                validator.validate_group_for_operation(&group, operation),
            ] {
                let error = result.err().ok_or("expected a missing schema error")?;
                let (reason, status) = match &error {
                    ScimError::Schema(SchemaError::ServerResource { source, .. }) => {
                        (source.as_ref(), ScimStatus::INTERNAL_SERVER_ERROR)
                    }
                    request => (request, ScimStatus::BAD_REQUEST),
                };
                assert!(
                    matches!(
                        reason,
                        ScimError::Schema(SchemaError::SchemaSet(SchemaSetError::MissingTopLevel))
                    ),
                    "{schemas} {operation:?}: {error:?}"
                );
                assert_eq!(status == ScimStatus::BAD_REQUEST, is_request);
                assert_eq!(error.status(), status);
            }
        }
    }
    Ok(())
}

#[test]
fn debug_output_redacts_values_that_can_hold_a_password() -> TestResult {
    let mut user: User = serde_json::from_value(json!({
        "schemas": [CORE_USER_SCHEMA, VAULT_SCHEMA],
        "userName": "ada@example.com",
        "PASSWORD": SECRET,
        VAULT_SCHEMA: {"pin": SECRET},
    }))?;
    user.password = Some(SECRET.to_owned());
    let patch = PatchRequest::from_json_value(json!({
        "schemas": [PATCH_OP_SCHEMA],
        "Operations": [
            {"op": "replace", "path": "password", "value": SECRET},
            {"op": "add", "value": {"password": SECRET}},
        ],
    }))?;
    let bulk: BulkRequest = serde_json::from_value(json!({
        "schemas": [BULK_REQUEST_SCHEMA],
        "Operations": [{
            "method": "POST",
            "path": "/Users",
            "bulkId": "b1",
            "data": {"password": SECRET},
        }],
    }))?;
    let bulk_response: BulkOperationResponse = serde_json::from_value(json!({
        "method": "POST",
        "status": "200",
        "response": {"Password": SECRET},
    }))?;

    for (output, visible) in [
        (format!("{user:?}"), "ada@example.com"),
        (format!("{user:#?}"), VAULT_SCHEMA),
        (format!("{patch:?}"), "Replace"),
        (format!("{patch:#?}"), "password"),
        (format!("{bulk:?}"), "/Users"),
        (format!("{bulk:#?}"), "b1"),
        (format!("{bulk_response:?}"), "200"),
    ] {
        assert!(!output.contains(SECRET), "{output}");
        assert!(output.contains("[REDACTED]"), "{output}");
        assert!(output.contains(visible), "{output}");
    }
    assert!(format!("{:?}", User::default()).contains("password: None"));
    Ok(())
}
