use scimera::v2::error::{
    PatchError, ResourceError, SchemaError, SchemaSetError, SensitiveError, SensitiveRule,
};
use scimera::v2::security_event::{
    ScimSubjectId, SecurityEventClaims, SecurityEventPayload, SCIM_EVENT_URI_FEED_ADD,
    SCIM_EVENT_URI_PROVISIONING_CREATE_FULL,
};
use scimera::v2::{
    decode_unvalidated, schema_free, AnyResource, AttributeType, BulkMethod, BulkOperation,
    BulkOperationResponse, BulkRequest, ETag, Filter, Group, Mutability, PageCursors, PatchPath,
    PatchRequest, Projection, QueryFieldMapping, ResourceOperation, ResourceType, Returned, Schema,
    SchemaAttribute, SchemaRegistry, Scim, ScimError, ScimStatus, ScimType, ScimValue, User,
    BULK_REQUEST_SCHEMA, CORE_GROUP_SCHEMA, CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA,
    PATCH_OP_SCHEMA, SEARCH_REQUEST_SCHEMA,
};
use serde_json::{json, Value};

const BASE_URL: &str = "https://example.com/v2";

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
    registry.register_optional_extension(
        CORE_USER_SCHEMA,
        Schema::builder(VAULT_SCHEMA)
            .attribute("label", AttributeType::String)
            .schema_attribute(pin())
            .schema_attribute(complex("box").build())
            .schema_attribute(complex("boxes").multi_valued(true).build())
            .build()?,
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
    let scim = Scim::default();
    for key in ["password", "Password", "PASSWORD"] {
        let mut value = json!({
            "schemas": [CORE_USER_SCHEMA],
            "id": "usr_123",
            "userName": "ada@example.com",
        });
        value[key] = json!(SECRET);
        let user: User = serde_json::from_value(value.clone())?;

        for projection in [
            Projection::default(),
            scim.projection([("attributes", "userName,password")])?,
        ] {
            for projected in [
                schema_free::project(&value, &projection)?,
                scim.project(&value, &projection)?,
                scim.project(&user, &projection)?,
            ] {
                assert!(!projected.to_string().contains(SECRET), "{key}");
                assert_eq!(projected["userName"], "ada@example.com");
            }
        }
        let requested = schema_free::project(&value, &scim.projection([("attributes", key)])?)?;
        assert!(!requested.to_string().contains(SECRET), "{key}");
    }
    Ok(())
}

#[test]
fn default_output_validation_rejects_every_password_spelling() -> TestResult {
    let scim = Scim::default();
    for schema in [CORE_USER_SCHEMA, CORE_GROUP_SCHEMA] {
        for key in ["password", "Password", "PASSWORD"] {
            let mut value = json!({"schemas": [schema], "displayName": "Ada"});
            value[key] = json!(SECRET);
            let user: User = serde_json::from_value(value.clone())?;
            let group: Group = serde_json::from_value(value.clone())?;

            for result in [
                scim.validate_tolerant(&value, ResourceOperation::Response),
                scim.validate_tolerant(&user, ResourceOperation::Response),
                scim.validate_tolerant(&group, ResourceOperation::Response),
            ] {
                assert_policy(
                    result,
                    &format!("{CORE_USER_SCHEMA}.password"),
                    SensitiveRule::WriteOnly,
                );
            }
        }
    }
    Ok(())
}

#[test]
fn extension_password_does_not_allow_a_top_level_password() -> TestResult {
    let urn = "urn:example:params:scim:schemas:extension:wifi:2.0:Group";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(urn)
            .attribute("password", AttributeType::String)
            .build()?,
    )?;
    let mut value = json!({
        "schemas": [CORE_GROUP_SCHEMA, urn],
        "displayName": "Guests",
        urn: {"password": "shared"},
    });
    let scim = Scim::new(registry);
    scim.validate_tolerant(&value, ResourceOperation::Response)?;

    value["PASSWORD"] = json!(SECRET);
    assert_policy(
        scim.validate_tolerant(&value, ResourceOperation::Response),
        &format!("{CORE_USER_SCHEMA}.password"),
        SensitiveRule::WriteOnly,
    );
    Ok(())
}

#[test]
fn schema_id_that_matches_an_attribute_name_does_not_disable_protection() -> TestResult {
    let mut registry = vault_registry(Returned::Default)?;
    for id in ["password", "pin"] {
        registry.register_schema(Schema::builder(id).build()?)?;
    }
    let scim = Scim::new(registry);
    for (key, path) in [
        ("password", format!("{CORE_USER_SCHEMA}.password")),
        ("pin", format!("{VAULT_SCHEMA}.pin")),
    ] {
        let mut value = vault_user(json!({"label": "keep"}));
        value[key] = json!(SECRET);
        assert_policy(
            scim.validate_tolerant(&value, ResourceOperation::Response),
            &path,
            SensitiveRule::WriteOnly,
        );
        let projected = scim.project(&value, &Projection::default())?;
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
    let mut resource_type = ResourceType::user();
    resource_type.schema = urn.to_owned();
    resource_type.schema_extensions.clear();
    registry.register_resource_type(resource_type)?;

    Scim::new(registry).validate_tolerant(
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
        let scim = Scim::new(vault_registry(returned)?);
        for (extension, path) in &cases {
            let value = vault_user(extension.clone());
            assert_policy(
                scim.validate_tolerant(&value, ResourceOperation::Response),
                &format!("{VAULT_SCHEMA}.{path}"),
                SensitiveRule::WriteOnly,
            );

            let label = format!("{VAULT_SCHEMA}:label");
            let requested = format!("{label},{VAULT_SCHEMA}:{path}");
            for attributes in [None, Some(label.as_str()), Some(requested.as_str())] {
                let projection =
                    scim.projection(attributes.map(|selected| ("attributes", selected)))?;
                let projected = scim.project(&value, &projection)?;
                assert!(
                    !projected.to_string().contains(SECRET),
                    "{returned:?} {path} {attributes:?}: {projected}"
                );
                assert_eq!(projected[VAULT_SCHEMA]["label"], "keep");
                scim.validate_tolerant(&projected, ResourceOperation::Response)?;
            }
        }
    }
    Ok(())
}

#[test]
fn returned_never_ignores_attribute_and_container_case() -> TestResult {
    let urn = "urn:example:params:scim:schemas:extension:audit:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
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
        Scim::new(registry).validate_tolerant(&value, ResourceOperation::Response),
        &format!("{urn}.internalNote"),
        SensitiveRule::ReturnedNever,
    );
    Ok(())
}

#[test]
fn extension_policy_does_not_hide_a_core_attribute_with_the_same_name() -> TestResult {
    let urn = "urn:example:params:scim:schemas:extension:alias:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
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

    let scim = Scim::new(registry);
    let projected = scim.project(&value, &Projection::default())?;
    assert_eq!(projected["displayName"], "Ada");
    assert!(!projected.to_string().contains(SECRET));
    scim.validate_tolerant(&projected, ResourceOperation::Response)?;
    Ok(())
}

#[test]
fn default_operation_validation_requires_a_top_level_schema() -> TestResult {
    let scim = Scim::default();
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
                scim.validate_tolerant(&value, operation),
                scim.validate_tolerant(&user, operation),
                scim.validate_tolerant(&group, operation),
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
    let scim = Scim::default();
    let parsed_patch = scim.patch(
        json!({
            "schemas": [PATCH_OP_SCHEMA],
            "Operations": [
                {"op": "replace", "path": "password", "value": SECRET},
                {"op": "add", "value": {"password": SECRET}},
            ],
        })
        .to_string(),
    )?;
    let patch = PatchRequest {
        schemas: vec![PATCH_OP_SCHEMA.to_owned()],
        operations: parsed_patch.operations().to_vec(),
    };
    let bulk = BulkRequest {
        schemas: vec![BULK_REQUEST_SCHEMA.to_owned()],
        fail_on_errors: None,
        operations: vec![BulkOperation {
            method: BulkMethod::Post,
            bulk_id: Some("b1".to_owned()),
            version: None,
            path: "/Users".to_owned(),
            data: Some(json!({"password": SECRET})),
        }],
    };
    let parsed_bulk = scim.bulk(bulk.to_json_string()?, BASE_URL)?;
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
    let subject: ScimSubjectId = serde_json::from_value(json!({
        "format": "scim",
        "uri": "/Users/usr_123",
        "badge": SECRET,
    }))?;
    let full_event = SecurityEventPayload::from_uri_value_unvalidated(
        SCIM_EVENT_URI_PROVISIONING_CREATE_FULL,
        json!({"version": "v7", "data": extension.clone()}),
    )?;
    let full_event_extra = SecurityEventPayload::from_uri_value_unvalidated(
        SCIM_EVENT_URI_PROVISIONING_CREATE_FULL,
        json!({"vendorField": SECRET}),
    )?;
    let empty_event = SecurityEventPayload::from_uri_value_unvalidated(
        SCIM_EVENT_URI_FEED_ADD,
        json!({"vendorField": SECRET}),
    )?;
    let unknown_event =
        SecurityEventPayload::from_uri_value_unvalidated("urn:example:event", extension.clone())?;
    let claims = |events: Value, claim: Value| {
        SecurityEventClaims::from_json_value_unvalidated(json!({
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
    let filter: Filter = format!(r#"password eq "{SECRET}""#).parse()?;
    let mapped = filter
        .compile_mapped_filter(&[QueryFieldMapping::new("password", "password_hash")?])?
        .ok_or("expected a mapped filter")?;
    let patch_path: PatchPath = format!(r#"emails[value eq "{SECRET}"].display"#).parse()?;
    let malformed = format!(r#"password eq "{SECRET}" and"#);
    let pairs = [("filter", malformed.as_str()), ("sortBy", "userName")];
    let tolerant_query = scim.query_tolerant(pairs)?;
    let cursor_query = scim.query([("cursor", SECRET), ("sortBy", "userName")])?;
    let page_cursors = PageCursors {
        next: Some(SECRET.to_owned()),
        previous: Some(SECRET.to_owned()),
        total_results: Some(7),
    };
    let invalid_filter = scim
        .query_tolerant(pairs)?
        .into_strict()
        .err()
        .ok_or("expected an invalid filter")?;

    for (output, visible) in [
        (format!("{user:?}"), "ada@example.com"),
        (format!("{user:#?}"), VAULT_SCHEMA),
        (format!("{patch:?}"), "Replace"),
        (format!("{patch:#?}"), "password"),
        (format!("{parsed_patch:?}"), "Replace"),
        (format!("{parsed_bulk:?}"), "/Users"),
        (format!("{bulk:?}"), "/Users"),
        (format!("{bulk:#?}"), "b1"),
        (format!("{bulk_response:?}"), "200"),
        (format!("{group:?}"), "Guests"),
        (format!("{group:#?}"), VAULT_SCHEMA),
        (format!("{group_builder:?}"), VAULT_SCHEMA),
        (format!("{any_group:#?}"), VAULT_SCHEMA),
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
        (format!("{mapped:?}"), "password_hash"),
        (format!("{mapped:#?}"), "Eq"),
        (format!("{patch_path:?}"), "emails"),
        (format!("{patch_path:#?}"), "display"),
        (format!("{invalid_filter:?}"), "Grammar"),
        (format!("{invalid_filter:#?}"), "position"),
        (format!("{tolerant_query:?}"), "userName"),
        (format!("{cursor_query:?}"), "userName"),
        (format!("{page_cursors:?}"), "Some(7)"),
    ] {
        assert!(!output.contains(SECRET), "{output}");
        assert!(output.contains("[REDACTED]"), "{output}");
        assert!(output.contains(visible), "{output}");
    }
    assert!(invalid_filter
        .to_string()
        .starts_with("invalid SCIM filter: "));
    assert!(!invalid_filter.to_string().contains(SECRET));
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
fn typed_patch_that_fails_to_decode_keeps_the_user_and_redacts_the_value() -> TestResult {
    let mut registry = SchemaRegistry::empty();
    registry.register_schema(
        Schema::builder(CORE_USER_SCHEMA)
            .attribute("userName", AttributeType::String)
            .attribute("displayName", AttributeType::String)
            .attribute("active", AttributeType::String)
            .build()?,
    )?;
    let mut resource_type = ResourceType::user();
    resource_type.schema_extensions.clear();
    registry.register_resource_type(resource_type)?;
    let patch = Scim::new(registry).patch(
        json!({
            "schemas": [PATCH_OP_SCHEMA],
            "Operations": [
                {"op": "replace", "path": "displayName", "value": "Ada"},
                {"op": "replace", "path": "active", "value": SECRET}
            ]
        })
        .to_string(),
    )?;
    let mut user = User::builder().user_name("ada@example.com").build();
    let original = user.clone();

    let error = failure(patch.apply(&mut user))?;

    assert_eq!(user, original);
    assert_eq!(error.scim_type(), Some(ScimType::InvalidSyntax));
    let ScimError::Patch(PatchError::ResultValidation { source }) = &error else {
        return Err("expected a result validation error".into());
    };
    assert!(matches!(
        **source,
        ScimError::Resource(ResourceError::Decode { .. })
    ));
    for diagnostic in error_chain_diagnostics(&error) {
        assert!(!diagnostic.contains(SECRET), "{diagnostic}");
    }
    let wire = error.to_error_response().to_json_string()?;
    assert!(!wire.contains(SECRET), "{wire}");
    Ok(())
}

#[test]
fn json_errors_omit_rejected_values_from_every_diagnostic() -> TestResult {
    const MALFORMED: &str = "The request document is malformed.";
    const INVALID: &str = "The request contains an invalid value.";
    const INTERNAL: &str = "An internal server error occurred.";
    let syntax = Some(ScimType::InvalidSyntax);
    let value = Some(ScimType::InvalidValue);

    let user_active = json!({"schemas": [CORE_USER_SCHEMA], "active": SECRET});
    let scim = Scim::default();
    let patch_active = scim.patch(
        json!({
            "schemas": [PATCH_OP_SCHEMA],
            "Operations": [{"op": "replace", "path": "active", "value": SECRET}]
        })
        .to_string(),
    )?;
    let patch_members = scim.patch(
        json!({
            "schemas": [PATCH_OP_SCHEMA],
            "Operations": [{"op": "replace", "path": "members", "value": SECRET}]
        })
        .to_string(),
    )?;
    let mut typed_user = User::builder().user_name("ada@example.com").build();
    let mut typed_group = Group::builder().display_name("Guests").build();

    let cases = [
        (
            "user",
            failure(decode_unvalidated::<User>(user_active.to_string()))?,
            400,
            syntax,
            MALFORMED,
        ),
        (
            "group",
            failure(decode_unvalidated::<Group>(
                json!({"schemas": [CORE_GROUP_SCHEMA], "members": SECRET}).to_string(),
            ))?,
            400,
            syntax,
            MALFORMED,
        ),
        (
            "any resource",
            failure(AnyResource::try_from(user_active))?,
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
            failure(
                scim.patch(json!({"schemas": [PATCH_OP_SCHEMA], "Operations": SECRET}).to_string()),
            )?,
            400,
            syntax,
            MALFORMED,
        ),
        (
            "patched user",
            failure(patch_active.apply(&mut typed_user))?,
            400,
            Some(ScimType::InvalidValue),
            INVALID,
        ),
        (
            "patched group",
            failure(patch_members.apply(&mut typed_group))?,
            400,
            Some(ScimType::InvalidValue),
            INVALID,
        ),
        (
            "bulk request",
            failure(scim.bulk(
                json!({"schemas": [BULK_REQUEST_SCHEMA], "Operations": SECRET}).to_string(),
                BASE_URL,
            ))?,
            400,
            syntax,
            MALFORMED,
        ),
        (
            "search request",
            failure(scim.search(
                json!({"schemas": [SEARCH_REQUEST_SCHEMA], "attributes": SECRET}).to_string(),
            ))?,
            400,
            syntax,
            MALFORMED,
        ),
        (
            "search body that is not an object",
            failure(scim.search(json!(SECRET).to_string()))?,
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
    let error = failure(ETag::weak_sha256(&PositionShapedSecret))?;
    let diagnostics = error_chain_diagnostics(&error);
    assert!(
        !diagnostics
            .iter()
            .any(|text| text.contains("731942") || text.contains("846215")),
        "{diagnostics:#?}"
    );
    Ok(())
}

#[test]
fn bulk_rejections_omit_an_unsupported_method_from_every_diagnostic() -> TestResult {
    for method in [SECRET, " at line 731942 column 846215"] {
        let body = json!({
            "schemas": [BULK_REQUEST_SCHEMA],
            "Operations": [{"method": method, "path": "/Users"}]
        });
        let bulk = Scim::default().bulk(body.to_string(), BASE_URL)?;
        let [error] = bulk.rejections() else {
            return Err("expected one rejection".into());
        };
        assert_eq!(error.status().as_u16(), 400);
        assert_eq!(error.scim_type(), Some(ScimType::InvalidSyntax));
        assert_eq!(error.public_detail(), "The request document is malformed.");
        let mut diagnostics = error_chain_diagnostics(error);
        diagnostics.push(format!("{bulk:?}"));
        diagnostics.push(format!("{:?}", bulk.finish()?));
        assert!(
            !diagnostics.iter().any(|text| text.contains(method.trim())),
            "{diagnostics:#?}"
        );
    }
    Ok(())
}
