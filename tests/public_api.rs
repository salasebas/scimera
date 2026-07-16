use scimera::v2::{
    BulkRequest, ErrorResponse, Filter, Group, PatchPath, PatchRequest, Projection, ScimError,
    ScimLimits, ScimPath, ScimStatus, ScimType, User, ENTERPRISE_USER_SCHEMA, PATCH_OP_SCHEMA,
};

#[test]
fn user_builder_build_returns_user() {
    let user: User = User::builder()
        .id("usr_123")
        .user_name("sebas@example.com")
        .active(true)
        .build();

    assert_eq!(user.user_name(), Some("sebas@example.com"));
}

#[test]
fn group_builder_build_returns_group() {
    let group: Group = Group::builder()
        .id("grp_123")
        .display_name("Admins")
        .member("usr_123")
        .build();

    assert_eq!(group.display_name(), Some("Admins"));
}

#[test]
fn user_builder_try_extension_adds_valid_extension() -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:billing:2.0:User";
    let user = User::builder()
        .user_name("sebas@example.com")
        .try_extension(
            urn,
            serde_json::json!({
                "plan": "enterprise"
            }),
        )?
        .build();

    assert_eq!(
        user.extension(urn),
        Some(&serde_json::json!({"plan": "enterprise"}))
    );
    assert!(user.schemas.iter().any(|schema| schema == urn));
    Ok(())
}

#[test]
fn user_builder_try_extension_reports_invalid_enterprise_extension(
) -> Result<(), Box<dyn std::error::Error>> {
    let error = User::builder()
        .try_extension(ENTERPRISE_USER_SCHEMA, serde_json::json!("not an object"))
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid EnterpriseUser extension"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn group_builder_try_extension_adds_valid_extension() -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:billing:2.0:Group";
    let mut group = Group::builder()
        .display_name("Billing")
        .try_extension(
            urn,
            serde_json::json!({
                "plan": "enterprise"
            }),
        )?
        .build();

    assert_eq!(
        group.extension(urn),
        Some(&serde_json::json!({"plan": "enterprise"}))
    );
    assert!(group.schemas.iter().any(|schema| schema == urn));

    let removed = group
        .remove_extension(urn)
        .ok_or_else(|| std::io::Error::other("expected extension to be removed"))?;
    assert_eq!(removed, serde_json::json!({"plan": "enterprise"}));
    assert!(group.extension(urn).is_none());
    assert!(!group.schemas.iter().any(|schema| schema == urn));
    Ok(())
}

#[test]
fn parsers_are_available_from_public_facade() -> Result<(), Box<dyn std::error::Error>> {
    let filter = Filter::parse(r#"userName eq "sebas@example.com""#)?;
    assert!(matches!(filter, Filter::Compare { .. }));

    let path = "userName".parse::<ScimPath>()?;
    assert_eq!(path.as_str(), "userName");

    let patch_path = r#"members[value eq "usr_123"].display"#.parse::<PatchPath>()?;
    assert_eq!(
        patch_path.to_string(),
        r#"members[value eq "usr_123"].display"#
    );

    Ok(())
}

#[test]
fn projection_limits_and_strict_conflicts_are_public() -> Result<(), Box<dyn std::error::Error>> {
    let projection = Projection::from_query_with_limits(
        Some("userName,displayName"),
        None,
        ScimLimits::default(),
    )?;

    assert_eq!(projection.attributes().len(), 2);
    assert_eq!(projection.attributes()[0], "userName");
    assert_eq!(projection.attributes()[1], "displayName");
    assert!(Projection::from_query_strict_with_limits(
        Some("userName"),
        Some("displayName"),
        ScimLimits::default(),
    )
    .is_err());

    Ok(())
}

#[test]
fn patch_request_json_boundary_validates_patch_schema() -> Result<(), Box<dyn std::error::Error>> {
    let request = PatchRequest::from_json_value(serde_json::json!({
        "schemas": [PATCH_OP_SCHEMA],
        "Operations": [
            {
                "op": "replace",
                "path": "displayName",
                "value": "Admins"
            }
        ]
    }))?;

    request.validate()?;
    Ok(())
}

#[test]
fn error_protocol_helpers_are_available_from_public_facade(
) -> Result<(), Box<dyn std::error::Error>> {
    use scimera::v2::error::ProtocolError;

    assert_eq!(ScimStatus::try_from_u16(400)?, ScimStatus::BAD_REQUEST);

    ErrorResponse::new(ScimStatus::BAD_REQUEST, Some(ScimType::InvalidValue), "bad").validate()?;
    let error = ScimError::from(ProtocolError::InvalidStatusCode { actual: 200 });
    assert!(matches!(
        error,
        ScimError::Protocol(ProtocolError::InvalidStatusCode { actual: 200 })
    ));
    let response = error.to_error_response();
    assert_eq!(response.status, "400");
    assert_eq!(response.scim_type.as_deref(), Some("invalidValue"));
    assert!(!response
        .detail
        .as_deref()
        .unwrap_or_default()
        .contains("200"));
    response.validate()?;

    Ok(())
}

#[test]
fn bulk_request_strict_and_tolerant_boundaries_are_distinct(
) -> Result<(), Box<dyn std::error::Error>> {
    let request_without_schemas = serde_json::json!({
        "Operations": [
            {
                "method": "POST",
                "bulkId": "user1",
                "path": "/Users",
                "data": {
                    "userName": "sebas@example.com"
                }
            }
        ]
    });

    assert!(BulkRequest::from_json_value(request_without_schemas.clone()).is_err());

    let tolerant = BulkRequest::from_json_value_tolerant(request_without_schemas)?;
    tolerant.validate()?;

    Ok(())
}
