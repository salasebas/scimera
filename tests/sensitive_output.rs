use scimera::v2::{
    error::{SchemaError, SchemaSetError, SensitiveError, SensitiveRule},
    schema::{Mutability, Returned},
    AnyResource, AttributeType, BulkOperationResponse, BulkRequest, DynamicExtension, ETag, Filter,
    Group, ListQuery, MaybeFilter, PatchApplier, PatchPath, PatchRequest, Projection,
    QueryFieldMapping, ResourceOperation, Schema, SchemaAttribute, SchemaRegistry, ScimError,
    ScimStatus, ScimSubjectId, ScimType, ScimValue, SearchRequest, SecurityEventClaims,
    SecurityEventPayload, TolerantListQuery, User, ValidationMode, BULK_REQUEST_SCHEMA,
    CORE_GROUP_SCHEMA, CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA, PATCH_OP_SCHEMA,
    SCIM_EVENT_URI_FEED_ADD, SCIM_EVENT_URI_PROVISIONING_CREATE_FULL, SEARCH_REQUEST_SCHEMA,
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
    let extension = json!({"pin": SECRET});
    let mut group = Group {
        display_name: Some("Guests".to_owned()),
        ..Group::default()
    };
    group.set_extension(VAULT_SCHEMA, extension.clone())?;
    let group_builder = Group::builder().try_extension(VAULT_SCHEMA, extension.clone())?;
    let any_group = AnyResource::Group(Box::new(group.clone()));
    let dynamic = DynamicExtension::new(VAULT_SCHEMA, extension.clone());
    let subject: ScimSubjectId = serde_json::from_value(json!({
        "format": "scim",
        "uri": "/Users/usr_123",
        "badge": SECRET,
    }))?;
    let full_event = SecurityEventPayload::from_uri_value_raw(
        SCIM_EVENT_URI_PROVISIONING_CREATE_FULL,
        json!({"version": "v7", "data": extension.clone()}),
    )?;
    let full_event_extra = SecurityEventPayload::from_uri_value_raw(
        SCIM_EVENT_URI_PROVISIONING_CREATE_FULL,
        json!({"vendorField": SECRET}),
    )?;
    let empty_event = SecurityEventPayload::from_uri_value_raw(
        SCIM_EVENT_URI_FEED_ADD,
        json!({"vendorField": SECRET}),
    )?;
    let unknown_event =
        SecurityEventPayload::from_uri_value_raw("urn:example:event", extension.clone())?;
    let claims = |events: Value, claim: Value| {
        SecurityEventClaims::from_json_value_raw(json!({
            "jti": "event-1",
            "iat": 1,
            "iss": "https://issuer.example",
            "aud": "https://receiver.example",
            "sub_id": {"format": "scim", "uri": "/Users/usr_123"},
            "events": events,
            "vendorClaim": claim,
        }))
    };
    let claims_extra = claims(json!({}), json!(SECRET))?;
    let claims_events = claims(json!({"urn:example:event": extension}), json!(null))?;
    let filter = Filter::parse(&format!(r#"password eq "{SECRET}""#))?;
    let query_expr = filter.compile_to_query_expr()?;
    let mapped = filter
        .compile_mapped_filter(&[QueryFieldMapping::new("password", "password_hash")?])?
        .ok_or("expected a mapped filter")?;
    let patch_path = PatchPath::parse(&format!(r#"emails[value eq "{SECRET}"].display"#))?;
    let malformed = format!(r#"password eq "{SECRET}" and"#);
    let maybe_filter = MaybeFilter::parse(&malformed);
    let tolerant_query =
        TolerantListQuery::from_json_value(json!({"filter": malformed, "sortBy": "userName"}))?;

    for (output, visible) in [
        (format!("{user:?}"), "ada@example.com"),
        (format!("{user:#?}"), VAULT_SCHEMA),
        (format!("{patch:?}"), "Replace"),
        (format!("{patch:#?}"), "password"),
        (format!("{bulk:?}"), "/Users"),
        (format!("{bulk:#?}"), "b1"),
        (format!("{bulk_response:?}"), "200"),
        (format!("{group:?}"), "Guests"),
        (format!("{group:#?}"), VAULT_SCHEMA),
        (format!("{group_builder:?}"), VAULT_SCHEMA),
        (format!("{any_group:#?}"), VAULT_SCHEMA),
        (format!("{dynamic:?}"), VAULT_SCHEMA),
        (format!("{dynamic:#?}"), VAULT_SCHEMA),
        (format!("{subject:?}"), "badge"),
        (format!("{subject:#?}"), "/Users/usr_123"),
        (format!("{full_event:?}"), "ProvisioningCreateFull"),
        (format!("{full_event:#?}"), "v7"),
        (format!("{full_event_extra:?}"), "vendorField"),
        (format!("{empty_event:?}"), "FeedAdd"),
        (format!("{empty_event:#?}"), "vendorField"),
        (format!("{unknown_event:?}"), "Unknown"),
        (format!("{claims_extra:?}"), "vendorClaim"),
        (format!("{claims_extra:#?}"), "event-1"),
        (format!("{:?}", claims_events.events), "urn:example:event"),
        (format!("{filter:?}"), "Eq"),
        (format!("{filter:#?}"), "password"),
        (format!("{query_expr:?}"), "password"),
        (format!("{query_expr:#?}"), "Eq"),
        (format!("{mapped:?}"), "password_hash"),
        (format!("{mapped:#?}"), "Eq"),
        (format!("{patch_path:?}"), "emails"),
        (format!("{patch_path:#?}"), "display"),
        (format!("{maybe_filter:?}"), "Grammar"),
        (format!("{maybe_filter:#?}"), "position"),
        (format!("{tolerant_query:?}"), "userName"),
    ] {
        assert!(!output.contains(SECRET), "{output}");
        assert!(output.contains("[REDACTED]"), "{output}");
        assert!(output.contains(visible), "{output}");
    }
    for (literal, expected) in [
        (json!(SECRET), "String([REDACTED])"),
        (json!(90210), "Number([REDACTED])"),
        (json!(true), "Bool([REDACTED])"),
        (json!(null), "Null"),
    ] {
        let value = ScimValue::from_json(&literal).ok_or("expected a scalar")?;
        assert_eq!(format!("{value:?}"), expected);
    }
    assert!(format!("{:?}", User::default()).contains("password: None"));
    Ok(())
}

fn error_chain_diagnostics(error: &dyn std::error::Error) -> Vec<String> {
    std::iter::successors(Some(error), |current| current.source())
        .flat_map(|current| {
            [
                format!("{current}"),
                format!("{current:?}"),
                format!("{current:#?}"),
            ]
        })
        .collect()
}

fn failure<T>(result: Result<T, ScimError>) -> Result<ScimError, std::io::Error> {
    result
        .err()
        .ok_or_else(|| std::io::Error::other("expected a rejected value"))
}

struct UnserializableSecret;

impl serde::Serialize for UnserializableSecret {
    fn serialize<S: serde::Serializer>(&self, _serializer: S) -> Result<S::Ok, S::Error> {
        Err(serde::ser::Error::custom(SECRET))
    }
}

#[test]
fn json_errors_omit_rejected_values_from_every_diagnostic() -> TestResult {
    const MALFORMED: &str = "The request document is malformed.";
    const INVALID: &str = "The request contains an invalid value.";
    const INTERNAL: &str = "An internal server error occurred.";
    let syntax = Some(ScimType::InvalidSyntax);
    let value = Some(ScimType::InvalidValue);

    let user_active = json!({"schemas": [CORE_USER_SCHEMA], "active": SECRET});
    let patch_active = PatchRequest::from_json_value(json!({
        "schemas": [PATCH_OP_SCHEMA],
        "Operations": [{"op": "replace", "path": "active", "value": SECRET}]
    }))?;
    let mut typed_user = User::builder().user_name("ada@example.com").build();
    let mut typed_group = Group::builder().display_name("Guests").build();

    let cases = [
        (
            "user value",
            failure(User::from_json_value(user_active.clone()))?,
            400,
            syntax,
            MALFORMED,
        ),
        (
            "user text",
            failure(User::from_json_str(&user_active.to_string()))?,
            400,
            syntax,
            MALFORMED,
        ),
        (
            "group",
            failure(Group::from_json_value(
                json!({"schemas": [CORE_GROUP_SCHEMA], "members": SECRET}),
            ))?,
            400,
            syntax,
            MALFORMED,
        ),
        (
            "any resource",
            failure(AnyResource::from_value(user_active))?,
            400,
            syntax,
            MALFORMED,
        ),
        (
            "typed extension",
            failure(typed_user.set_extension(ENTERPRISE_USER_SCHEMA, json!(SECRET)))?,
            400,
            value,
            INVALID,
        ),
        (
            "patch request",
            failure(PatchRequest::from_json_value(
                json!({"schemas": [PATCH_OP_SCHEMA], "Operations": SECRET}),
            ))?,
            400,
            syntax,
            MALFORMED,
        ),
        (
            "patched user",
            failure(PatchApplier::schema_free().apply_to_user(&mut typed_user, patch_active))?,
            400,
            syntax,
            MALFORMED,
        ),
        (
            "patched group",
            failure(PatchApplier::schema_free().apply_to_group(
                &mut typed_group,
                PatchRequest::from_json_value(json!({
                    "schemas": [PATCH_OP_SCHEMA],
                    "Operations": [{"op": "replace", "path": "members", "value": SECRET}]
                }))?,
            ))?,
            400,
            syntax,
            MALFORMED,
        ),
        (
            "bulk request",
            failure(BulkRequest::from_json_value(
                json!({"schemas": [BULK_REQUEST_SCHEMA], "Operations": SECRET}),
            ))?,
            400,
            syntax,
            MALFORMED,
        ),
        (
            "bulk operation method",
            failure(BulkRequest::from_json_value(json!({
                "schemas": [BULK_REQUEST_SCHEMA],
                "Operations": [{"method": SECRET, "path": "/Users"}]
            })))?,
            400,
            syntax,
            MALFORMED,
        ),
        (
            "search request",
            failure(SearchRequest::from_json_value(
                json!({"schemas": [SEARCH_REQUEST_SCHEMA], "attributes": SECRET}),
            ))?,
            400,
            syntax,
            MALFORMED,
        ),
        (
            "list query",
            failure(ListQuery::from_json_value(json!(SECRET)))?,
            400,
            syntax,
            MALFORMED,
        ),
        (
            "security event claims",
            failure(SecurityEventClaims::from_json_value(json!({"iat": SECRET})))?,
            400,
            syntax,
            MALFORMED,
        ),
        (
            "security event payload",
            failure(SecurityEventPayload::from_uri_value(
                SCIM_EVENT_URI_PROVISIONING_CREATE_FULL,
                json!({"attributes": SECRET}),
            ))?,
            400,
            value,
            INVALID,
        ),
        (
            "etag hash",
            failure(ETag::weak_sha256(&UnserializableSecret))?,
            500,
            None,
            INTERNAL,
        ),
    ];

    for (name, error, status, scim_type, detail) in cases {
        assert_eq!(error.status().as_u16(), status, "{name}");
        assert_eq!(error.scim_type(), scim_type, "{name}");
        assert_eq!(error.public_detail(), detail, "{name}");
        let diagnostics = error_chain_diagnostics(&error);
        assert!(
            !diagnostics.iter().any(|text| text.contains(SECRET)),
            "{name}: {diagnostics:#?}"
        );
    }
    Ok(())
}

struct PositionShapedSecret;

impl serde::Serialize for PositionShapedSecret {
    fn serialize<S: serde::Serializer>(&self, _serializer: S) -> Result<S::Ok, S::Error> {
        Err(serde::ser::Error::custom(
            "secret at line 731942 column 846215",
        ))
    }
}

#[test]
fn json_errors_omit_rejected_values_shaped_like_positions() -> TestResult {
    let bulk = json!({
        "schemas": [BULK_REQUEST_SCHEMA],
        "Operations": [{"method": " at line 731942 column 846215", "path": "/Users"}]
    });

    for error in [
        failure(BulkRequest::from_json_value(bulk.clone()))?,
        failure(BulkRequest::from_json_str(&bulk.to_string()))?,
        failure(ETag::weak_sha256(&PositionShapedSecret))?,
    ] {
        let diagnostics = error_chain_diagnostics(&error);
        assert!(
            !diagnostics
                .iter()
                .any(|text| text.contains("731942") || text.contains("846215")),
            "{diagnostics:#?}"
        );
    }
    Ok(())
}
