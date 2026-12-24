use scimera::v2::{
    error::FilterError, schema_free, AttributeType, Filter, Schema, SchemaAttribute,
    SchemaRegistry, Scim, ScimError, ScimStatus, ScimType, User, CORE_USER_SCHEMA,
    ENTERPRISE_USER_SCHEMA,
};
use serde_json::json;

fn filter(input: &str) -> Result<Filter, ScimError> {
    input.parse()
}

#[test]
fn evaluates_json_filter() -> Result<(), Box<dyn std::error::Error>> {
    let parsed = filter(r#"active eq true and userName co "@example.com""#)?;
    let user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "active": true
    });

    assert!(schema_free::matches(&parsed, &user)?);
    Ok(())
}

#[test]
fn evaluates_typed_user_filter() -> Result<(), Box<dyn std::error::Error>> {
    let user = User::builder()
        .user_name("sebas@example.com")
        .active(true)
        .build();
    let parsed = filter(r#"active eq true"#)?;

    assert!(schema_free::matches(&parsed, &user.to_json_value()?)?);
    Ok(())
}

#[test]
fn evaluates_default_string_comparison_case_insensitively() -> Result<(), Box<dyn std::error::Error>>
{
    let parsed = filter(r#"userName eq "SEBAS@EXAMPLE.COM""#)?;
    let user = json!({"userName": "sebas@example.com"});

    assert!(schema_free::matches(&parsed, &user)?);
    Ok(())
}

#[test]
fn evaluates_multi_valued_value_path() -> Result<(), Box<dyn std::error::Error>> {
    let parsed = filter(r#"emails[type eq "work" and value co "@example.com"]"#)?;
    let user = json!({
        "emails": [
            {"type": "home", "value": "a@home.test"},
            {"type": "work", "value": "sebas@example.com"}
        ]
    });

    assert!(schema_free::matches(&parsed, &user)?);
    Ok(())
}

#[test]
fn evaluates_filter_attribute_names_case_insensitively() -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen",
        "name": {"familyName": "Jensen"},
        "emails": [
            {"type": "work", "value": "bjensen@example.com"}
        ]
    });

    assert!(scim.matches(&filter(r#"USERNAME eq "bjensen""#)?, &user)?);
    assert!(scim.matches(&filter(r#"name.FAMILYNAME sw "J""#)?, &user)?);
    assert!(scim.matches(&filter(r#"emails[TYPE eq "work"]"#)?, &user)?);
    assert!(schema_free::matches(
        &filter(r#"USERNAME eq "bjensen""#)?,
        &user
    )?);
    Ok(())
}

#[test]
fn honors_case_exact_attribute_policy() -> Result<(), Box<dyn std::error::Error>> {
    let resource = json!({
        "id": "User-123",
        "userName": "Ada@Example.com",
        "displayName": "Ada Lovelace",
        "emails": [
            {"value": "ADA@EXAMPLE.COM", "type": "work"}
        ],
        "groups": [
            {"value": "Group-123"}
        ],
        "urn:ietf:params:scim:schemas:extension:enterprise:2.0:User": {
            "department": "Identity",
            "manager": {"value": "Manager-123"}
        }
    });

    assert!(schema_free::matches(
        &filter(r#"userName eq "ada@example.com""#)?,
        &resource
    )?);
    assert!(schema_free::matches(
        &filter(r#"emails.value co "example.com""#)?,
        &resource
    )?);
    assert!(schema_free::matches(
        &filter(
            r#"urn:ietf:params:scim:schemas:extension:enterprise:2.0:User:department eq "identity""#
        )?,
        &resource
    )?);
    assert!(!schema_free::matches(
        &filter(r#"id eq "user-123""#)?,
        &resource
    )?);
    assert!(!schema_free::matches(
        &filter(r#"displayName eq "ada lovelace""#)?,
        &resource
    )?);
    assert!(!schema_free::matches(
        &filter(r#"groups.value eq "group-123""#)?,
        &resource
    )?);
    assert!(!schema_free::matches(
        &filter(
            r#"urn:ietf:params:scim:schemas:extension:enterprise:2.0:User:manager.value eq "manager-123""#
        )?,
        &resource
    )?);
    Ok(())
}

#[test]
fn compares_identifiers_and_references_with_exact_case() -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let user = json!({
        "schemas": [CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA],
        "userName": "BJensen",
        "profileUrl": "https://example.com/BJensen",
        "meta": {"location": "https://example.com/Users/A7"},
        "groups": [{"value": "G7"}],
        ENTERPRISE_USER_SCHEMA: {"manager": {"value": "M7"}}
    });

    for (path, exact) in [
        ("profileUrl", "https://example.com/BJensen"),
        ("meta.location", "https://example.com/Users/A7"),
        ("groups.value", "G7"),
        (
            "urn:ietf:params:scim:schemas:extension:enterprise:2.0:User:manager.value",
            "M7",
        ),
    ] {
        let matches =
            |literal: &str| scim.matches(&filter(&format!("{path} eq \"{literal}\""))?, &user);
        assert!(matches(exact)?, "{path}");
        assert!(!matches(&exact.to_lowercase())?, "{path}");
    }
    assert!(scim.matches(&filter(r#"userName eq "bjensen""#)?, &user)?);
    Ok(())
}

#[test]
fn evaluates_string_ordering() -> Result<(), Box<dyn std::error::Error>> {
    let resource = json!({"userName": "maria@example.com"});

    assert!(schema_free::matches(
        &filter(r#"userName gt "ada@example.com""#)?,
        &resource
    )?);
    assert!(schema_free::matches(
        &filter(r#"userName le "maria@example.com""#)?,
        &resource
    )?);
    Ok(())
}

#[test]
fn evaluates_standard_datetime_with_schema_registry() -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let resource = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com",
        "meta": {
            "lastModified": "2025-01-01T00:00:00+02:00"
        }
    });

    let parsed = filter(r#"meta.lastModified lt "2024-12-31T23:00:00Z""#)?;

    assert!(scim.matches(&parsed, &resource)?);
    assert!(!schema_free::matches(&parsed, &resource)?);
    Ok(())
}

#[test]
fn datetime_filter_distinguishes_request_and_resource_sources(
) -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let valid_resource = json!({
        "schemas": [CORE_USER_SCHEMA],
        "meta": {"lastModified": "2025-01-01T00:00:00Z"}
    });
    let request_error = scim
        .matches(
            &filter(r#"meta.lastModified gt "not-a-date""#)?,
            &valid_resource,
        )
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid request dateTime"))?;

    assert_eq!(request_error.status(), ScimStatus::BAD_REQUEST);
    assert_eq!(request_error.scim_type(), Some(ScimType::InvalidFilter));
    assert!(matches!(
        request_error,
        ScimError::Filter(FilterError::DateTime { .. })
    ));

    let invalid_resource = json!({
        "schemas": [CORE_USER_SCHEMA],
        "meta": {"lastModified": "not-a-resource-date"}
    });
    let resource_error = scim
        .matches(
            &filter(r#"meta.lastModified gt "2024-01-01T00:00:00Z""#)?,
            &invalid_resource,
        )
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid resource dateTime"))?;

    assert_eq!(resource_error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(resource_error.scim_type(), None);
    assert!(matches!(
        resource_error,
        ScimError::Filter(FilterError::ResourceDateTime { .. })
    ));
    Ok(())
}

#[test]
fn registry_evaluation_distinguishes_bad_literal_from_bad_resource_type(
) -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let valid_resource = json!({"schemas": [CORE_USER_SCHEMA], "active": true});
    let request_error = scim
        .matches(&filter(r#"active eq "yes""#)?, &valid_resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected literal type error"))?;
    assert!(matches!(
        request_error,
        ScimError::Filter(FilterError::LiteralTypeMismatch { .. })
    ));

    let invalid_resource = json!({"schemas": [CORE_USER_SCHEMA], "active": "yes"});
    let resource_error = scim
        .matches(&filter("active eq true")?, &invalid_resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected resource type error"))?;
    assert_eq!(resource_error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert!(matches!(
        resource_error,
        ScimError::Filter(FilterError::ResourceFault { .. })
    ));
    Ok(())
}

#[test]
fn schema_free_evaluation_rejects_and_redacts_non_object_resource(
) -> Result<(), Box<dyn std::error::Error>> {
    let secret_resource = "resource-secret-123";
    let error = schema_free::matches(&filter("active eq true")?, &json!(secret_resource))
        .err()
        .ok_or_else(|| std::io::Error::other("expected resource fault"))?;
    let response = error.to_error_response();

    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert!(matches!(
        error,
        ScimError::Filter(FilterError::ResourceFault { .. })
    ));
    assert!(!response
        .detail
        .as_deref()
        .unwrap_or_default()
        .contains(secret_resource));
    Ok(())
}

#[test]
fn registry_evaluation_rejects_operator_incompatible_with_attribute_type(
) -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let resource = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com",
        "active": true,
        "name": {"givenName": "Barbara"}
    });

    let boolean_error = scim
        .matches(&filter(r#"active co "tr""#)?, &resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalidFilter error"))?;
    assert_eq!(boolean_error.scim_type(), Some(ScimType::InvalidFilter));
    assert!(!schema_free::matches(
        &filter(r#"active co "tr""#)?,
        &resource
    )?);

    let complex_error = scim
        .matches(&filter(r#"name eq "Barbara""#)?, &resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalidFilter error"))?;
    assert_eq!(complex_error.scim_type(), Some(ScimType::InvalidFilter));
    Ok(())
}

#[test]
fn registry_evaluation_rejects_unknown_filter_attributes() -> Result<(), Box<dyn std::error::Error>>
{
    let scim = Scim::default();
    let resource = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com",
        "emails": [
            {"value": "bjensen@example.com", "type": "work"}
        ]
    });

    let top_level_error = scim
        .matches(&filter(r#"notAUserAttribute eq "value""#)?, &resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected unknown attribute error"))?;
    assert_eq!(top_level_error.scim_type(), Some(ScimType::InvalidFilter));
    assert!(
        !schema_free::matches(&filter(r#"notAUserAttribute eq "value""#)?, &resource)?,
        "schema-free evaluation remains best-effort"
    );

    let extension_error = scim
        .matches(
            &filter(r#"urn:example:params:scim:schemas:extension:unknown:2.0:User:code eq "abc""#)?,
            &resource,
        )
        .err()
        .ok_or_else(|| std::io::Error::other("expected unknown extension error"))?;
    assert_eq!(extension_error.scim_type(), Some(ScimType::InvalidFilter));
    Ok(())
}

#[test]
fn registry_evaluation_rejects_non_string_schema_entries() -> Result<(), Box<dyn std::error::Error>>
{
    let scim = Scim::default();
    let resource = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User", 123],
        "userName": "bjensen@example.com"
    });

    let error = scim
        .matches(&filter(r#"userName eq "bjensen@example.com""#)?, &resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid schemas error"))?;

    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(error.scim_type(), None);
    assert!(matches!(
        error,
        ScimError::Filter(FilterError::ResourceFault { .. })
    ));
    Ok(())
}

#[test]
fn registry_evaluation_rejects_unknown_schema_entries() -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let resource = json!({
        "schemas": [
            CORE_USER_SCHEMA,
            "urn:example:params:scim:schemas:extension:missing:2.0:User"
        ],
        "userName": "bjensen@example.com"
    });

    let error = scim
        .matches(&filter(r#"userName eq "bjensen@example.com""#)?, &resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected unknown schema error"))?;

    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(error.scim_type(), None);
    assert!(matches!(
        error,
        ScimError::Filter(FilterError::ResourceFault { .. })
    ));
    Ok(())
}

#[test]
fn registry_evaluation_rejects_unknown_value_path_sub_attributes(
) -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let resource = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com",
        "emails": [
            {"value": "bjensen@example.com", "type": "work"}
        ]
    });

    let nested_error = scim
        .matches(
            &filter(r#"emails[notAnEmailSubAttr eq "work"]"#)?,
            &resource,
        )
        .err()
        .ok_or_else(|| std::io::Error::other("expected unknown sub-attribute error"))?;
    assert_eq!(nested_error.scim_type(), Some(ScimType::InvalidFilter));

    let outer_error = scim
        .matches(
            &filter(r#"emails[type eq "work" and notAnEmailSubAttr pr]"#)?,
            &resource,
        )
        .err()
        .ok_or_else(|| std::io::Error::other("expected unknown projected sub-attribute error"))?;
    assert_eq!(outer_error.scim_type(), Some(ScimType::InvalidFilter));
    Ok(())
}

#[test]
fn registry_evaluation_rejects_value_path_on_non_complex_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let resource = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com"
    });

    let error = scim
        .matches(&filter(r#"userName[value eq "bjensen"]"#)?, &resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid value-path error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    Ok(())
}

#[test]
fn registry_evaluation_rejects_datetime_filter_with_non_string_literal(
) -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let resource = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com",
        "meta": {
            "lastModified": "2025-01-01T00:00:00Z"
        }
    });

    let error = scim
        .matches(&filter(r#"meta.lastModified lt 123"#)?, &resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalidFilter error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    Ok(())
}

#[test]
fn registry_evaluation_rejects_literal_incompatible_with_attribute_type(
) -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let resource = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com",
        "active": true,
        "meta": {
            "lastModified": "2025-01-01T00:00:00Z"
        }
    });

    let boolean_error = scim
        .matches(&filter(r#"active eq "true""#)?, &resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected boolean literal error"))?;
    assert_eq!(boolean_error.scim_type(), Some(ScimType::InvalidFilter));
    assert!(!schema_free::matches(
        &filter(r#"active eq "true""#)?,
        &resource
    )?);

    let string_error = scim
        .matches(&filter(r#"userName co true"#)?, &resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected string literal error"))?;
    assert_eq!(string_error.scim_type(), Some(ScimType::InvalidFilter));

    let datetime_error = scim
        .matches(&filter(r#"meta.lastModified lt "not-a-date""#)?, &resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected dateTime literal error"))?;
    assert_eq!(datetime_error.scim_type(), Some(ScimType::InvalidFilter));
    Ok(())
}

#[test]
fn registry_evaluation_rejects_bad_literal_even_when_attribute_is_absent(
) -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let resource = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com"
    });

    let error = scim
        .matches(&filter(r#"active eq "true""#)?, &resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected absent bad literal error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));

    let valid_absent = scim.matches(&filter(r#"active eq true"#)?, &resource)?;
    assert!(!valid_absent);
    Ok(())
}

#[test]
fn registry_evaluation_handles_presence_and_null_values() -> Result<(), Box<dyn std::error::Error>>
{
    let scim = Scim::default();
    let resource = json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "bjensen@example.com",
        "nickName": null,
        "emails": [],
        "name": {},
        "active": false
    });

    assert!(!scim.matches(&filter(r#"nickName pr"#)?, &resource)?);
    assert!(!scim.matches(&filter(r#"emails pr"#)?, &resource)?);
    assert!(!scim.matches(&filter(r#"name pr"#)?, &resource)?);
    assert!(scim.matches(&filter(r#"active pr"#)?, &resource)?);
    assert!(scim.matches(&filter(r#"nickName eq null"#)?, &resource)?);
    assert!(!scim.matches(&filter(r#"nickName ne null"#)?, &resource)?);
    assert!(!scim.matches(&filter(r#"title eq null"#)?, &resource)?);
    Ok(())
}

#[test]
fn registry_evaluation_validates_decimal_and_reference_filter_literals(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:metrics:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(urn)
            .attribute("score", AttributeType::Decimal)
            .attribute("managerRef", AttributeType::Reference)
            .build()?,
    )?;
    let scim = Scim::new(registry);
    let resource = json!({
        "schemas": [CORE_USER_SCHEMA, urn],
        "userName": "bjensen@example.com",
        urn: {
            "score": 9.75,
            "managerRef": "https://example.com/scim/v2/Users/manager"
        }
    });

    assert!(scim.matches(&filter(&format!(r#"{urn}:score gt 9.5"#))?, &resource)?);
    assert!(scim.matches(
        &filter(&format!(r#"{urn}:managerRef sw "https://example.com/""#))?,
        &resource
    )?);

    let decimal_error = scim
        .matches(&filter(&format!(r#"{urn}:score eq "9.75""#))?, &resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected decimal literal error"))?;
    assert_eq!(decimal_error.scim_type(), Some(ScimType::InvalidFilter));

    let reference_error = scim
        .matches(&filter(&format!(r#"{urn}:managerRef eq true"#))?, &resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected reference literal error"))?;
    assert_eq!(reference_error.scim_type(), Some(ScimType::InvalidFilter));
    Ok(())
}

#[test]
fn registry_evaluation_validates_integer_filter_literals() -> Result<(), Box<dyn std::error::Error>>
{
    let urn = "urn:example:params:scim:schemas:extension:quota:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(urn)
            .attribute("seats", AttributeType::Integer)
            .build()?,
    )?;
    let scim = Scim::new(registry);
    let resource = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User", urn],
        "userName": "bjensen@example.com",
        urn: {
            "seats": 3
        }
    });

    assert!(scim.matches(&filter(&format!(r#"{urn}:seats ge 3"#))?, &resource)?);

    let error = scim
        .matches(&filter(&format!(r#"{urn}:seats ge 3.5"#))?, &resource)
        .err()
        .ok_or_else(|| std::io::Error::other("expected integer literal error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    Ok(())
}

#[test]
fn registry_evaluation_validates_binary_filter_literals() -> Result<(), Box<dyn std::error::Error>>
{
    let scim = Scim::default();
    let resource = json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "bjensen@example.com",
        "x509Certificates": [
            {"value": "TWFu"}
        ]
    });

    assert!(scim.matches(&filter(r#"x509Certificates[value eq "TWFu"]"#)?, &resource)?);

    let error = scim
        .matches(
            &filter(r#"x509Certificates[value eq "not base64!"]"#)?,
            &resource,
        )
        .err()
        .ok_or_else(|| std::io::Error::other("expected binary literal error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    Ok(())
}

#[test]
fn evaluates_extension_datetime_with_schema_registry() -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:lifecycle:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(urn)
            .attribute("expiresAt", AttributeType::DateTime)
            .build()?,
    )?;
    let scim = Scim::new(registry);
    let resource = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User", urn],
        "userName": "bjensen@example.com",
        urn: {
            "expiresAt": "2025-01-01T00:00:00Z"
        }
    });

    let parsed = filter(&format!(
        r#"{urn}:expiresAt lt "2024-12-31T20:00:00-05:00""#
    ))?;

    assert!(scim.matches(&parsed, &resource)?);
    assert!(!schema_free::matches(&parsed, &resource)?);
    Ok(())
}

#[test]
fn uses_schema_case_exact_for_custom_extension() -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:directory:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("employeeCode", AttributeType::String)
                    .case_exact(true)
                    .build(),
            )
            .build()?,
    )?;
    let scim = Scim::new(registry);
    let resource = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User", urn],
        "userName": "bjensen@example.com",
        urn: {
            "employeeCode": "AbC-123"
        }
    });

    let parsed = filter(&format!(r#"{urn}:employeeCode eq "abc-123""#))?;

    assert!(schema_free::matches(&parsed, &resource)?);
    assert!(!scim.matches(&parsed, &resource)?);
    Ok(())
}

#[test]
fn value_path_uses_schema_case_exact_for_complex_sub_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:directory:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("codes", AttributeType::Complex)
                    .multi_valued(true)
                    .sub_attribute(
                        SchemaAttribute::builder("value", AttributeType::String)
                            .case_exact(true)
                            .build(),
                    )
                    .build(),
            )
            .build()?,
    )?;
    let scim = Scim::new(registry);
    let resource = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User", urn],
        "userName": "bjensen@example.com",
        urn: {
            "codes": [
                {"value": "AbC-123"}
            ]
        }
    });

    let parsed = filter(&format!(r#"{urn}:codes[value eq "abc-123"]"#))?;

    assert!(schema_free::matches(&parsed, &resource)?);
    assert!(!scim.matches(&parsed, &resource)?);
    Ok(())
}

#[test]
fn value_path_uses_schema_datetime_for_complex_sub_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:lifecycle:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("events", AttributeType::Complex)
                    .multi_valued(true)
                    .sub_attribute(SchemaAttribute::builder("kind", AttributeType::String).build())
                    .sub_attribute(SchemaAttribute::builder("at", AttributeType::DateTime).build())
                    .build(),
            )
            .build()?,
    )?;
    let scim = Scim::new(registry);
    let resource = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User", urn],
        "userName": "bjensen@example.com",
        urn: {
            "events": [
                {"kind": "start", "at": "2025-01-01T00:00:00Z"}
            ]
        }
    });

    let parsed = filter(&format!(
        r#"{urn}:events[kind eq "start" and at lt "2024-12-31T20:00:00-05:00"]"#
    ))?;

    assert!(scim.matches(&parsed, &resource)?);
    assert!(!schema_free::matches(&parsed, &resource)?);
    Ok(())
}
