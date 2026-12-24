use scimera::v2::{
    error::{PathBoundary, PathError, ProjectionError, ProjectionSelector},
    schema_free, AttributeType, Group, Projection, Returned, Schema, SchemaAttribute,
    SchemaRegistry, Scim, ScimError, ScimStatus, ScimType, User, CORE_USER_SCHEMA,
    ENTERPRISE_USER_SCHEMA,
};

#[test]
fn applies_attributes_projection() -> Result<(), Box<dyn std::error::Error>> {
    let user = User::builder()
        .id("usr_123")
        .user_name("sebas@example.com")
        .active(true)
        .work_email("sebas@example.com")
        .build();
    let projection = Scim::default().projection([("attributes", "userName,emails")])?;
    let projected = Scim::default().project(&user, &projection)?;

    assert_eq!(projected["id"], "usr_123");
    assert_eq!(projected["userName"], "sebas@example.com");
    assert!(projected.get("active").is_none());
    Ok(())
}

#[test]
fn attributes_projection_preserves_multi_valued_sub_attribute_shape(
) -> Result<(), Box<dyn std::error::Error>> {
    let value = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "id": "usr_123",
        "userName": "sebas@example.com",
        "emails": [
            {"value": "work@example.com", "type": "work", "primary": true},
            {"value": "home@example.com", "type": "home"}
        ]
    });
    let projection = Scim::default().projection([("attributes", "emails.value,emails.type")])?;
    let projected = schema_free::project(&value, &projection)?;

    assert_eq!(projected["emails"][0]["value"], "work@example.com");
    assert_eq!(projected["emails"][0]["type"], "work");
    assert!(projected["emails"][0].get("primary").is_none());
    assert_eq!(projected["emails"][1]["value"], "home@example.com");
    assert_eq!(projected["emails"][1]["type"], "home");
    assert!(projected.get("userName").is_none());
    Ok(())
}

#[test]
fn excluded_attributes_removes_password() -> Result<(), Box<dyn std::error::Error>> {
    let mut value = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "password": "secret",
        "groups": [{"value": "grp_123"}]
    });
    let projection = Scim::default().projection([("excludedAttributes", "groups")])?;
    value = schema_free::project(&value, &projection)?;

    assert!(value.get("password").is_none());
    assert!(value.get("groups").is_none());
    Ok(())
}

#[test]
fn excluded_attributes_removes_multi_valued_sub_attribute() -> Result<(), Box<dyn std::error::Error>>
{
    let value = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "emails": [
            {"value": "work@example.com", "type": "work"},
            {"value": "home@example.com", "type": "home"}
        ]
    });
    let projection = Scim::default().projection([("excludedAttributes", "emails.value")])?;
    let projected = schema_free::project(&value, &projection)?;

    assert!(projected["emails"][0].get("value").is_none());
    assert_eq!(projected["emails"][0]["type"], "work");
    assert!(projected["emails"][1].get("value").is_none());
    assert_eq!(projected["emails"][1]["type"], "home");
    Ok(())
}

#[test]
fn excluded_attributes_take_precedence_over_requested_attributes(
) -> Result<(), Box<dyn std::error::Error>> {
    let value = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "id": "usr_123",
        "userName": "sebas@example.com",
        "emails": [
            {"value": "work@example.com", "type": "work", "primary": true}
        ]
    });
    let projection = Scim::default().projection([
        ("attributes", "userName,emails.value,emails.type"),
        ("excludedAttributes", "emails.value"),
    ])?;
    let projected = schema_free::project(&value, &projection)?;

    assert_eq!(projected["userName"], "sebas@example.com");
    assert!(projected["emails"][0].get("value").is_none());
    assert_eq!(projected["emails"][0]["type"], "work");
    assert!(projected["emails"][0].get("primary").is_none());
    Ok(())
}

#[test]
fn strict_projection_rejects_attributes_and_excluded_attributes(
) -> Result<(), Box<dyn std::error::Error>> {
    let error = Scim::default()
        .projection([("attributes", "userName"), ("excludedAttributes", "emails")])
        .and_then(Projection::deny_conflicting_selectors)
        .err()
        .ok_or_else(|| std::io::Error::other("expected strict projection error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn compatibility_projection_allows_attributes_and_excluded_attributes(
) -> Result<(), Box<dyn std::error::Error>> {
    let value = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "password": "secret"
    });
    let projection = Scim::default().projection([
        ("attributes", "userName"),
        ("excludedAttributes", "password"),
    ])?;
    let projected = schema_free::project(&value, &projection)?;

    assert_eq!(projection.attributes(), ["userName"]);
    assert_eq!(projection.excluded_attributes(), ["password"]);
    assert_eq!(projected["userName"], "sebas@example.com");
    assert!(projected.get("password").is_none());
    Ok(())
}

#[test]
fn registry_projection_handles_rfc_user_and_group_fixtures(
) -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let user: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/rfc7643/user.json"))?;
    let group: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/rfc7643/group.json"))?;

    let user_projection = scim.projection([
        ("attributes", "userName,name.givenName,emails.value"),
        ("excludedAttributes", "active,emails.type"),
    ])?;
    let projected_user = scim.project(&user, &user_projection)?;
    assert_eq!(projected_user["userName"], "bjensen@example.com");
    assert_eq!(projected_user["name"]["givenName"], "Barbara");
    assert!(projected_user["name"].get("familyName").is_none());
    assert_eq!(projected_user["emails"][0]["value"], "bjensen@example.com");
    assert!(projected_user["emails"][0].get("type").is_none());
    assert!(projected_user["emails"][0].get("primary").is_none());
    assert!(projected_user.get("active").is_none());

    let group_projection = scim.projection([
        ("attributes", "displayName,members.value"),
        ("excludedAttributes", "members.display"),
    ])?;
    let projected_group = scim.project(&group, &group_projection)?;
    assert_eq!(projected_group["displayName"], "Tour Guides");
    assert_eq!(
        projected_group["members"][0]["value"],
        "2819c223-7f76-453a-919d-413861904646"
    );
    assert!(projected_group["members"][0].get("display").is_none());
    Ok(())
}

#[test]
fn registry_projection_handles_vendor_extension_payload() -> Result<(), Box<dyn std::error::Error>>
{
    let scim = Scim::default();
    let value: serde_json::Value = serde_json::from_str(include_str!(
        "../fixtures/vendors/jumpcloud_put_user_full.json"
    ))?;
    let projection = scim.projection([
        (
            "attributes",
            format!("userName,photos.value,{ENTERPRISE_USER_SCHEMA}:department"),
        ),
        ("excludedAttributes", "addresses,phoneNumbers".to_owned()),
    ])?;

    let projected = scim.project(&value, &projection)?;

    assert_eq!(projected["userName"], "john.doe@example.com");
    assert_eq!(
        projected["photos"][0]["value"],
        "https://img.example.com/2a27d237-db8c-4f82-84fb-5824dfaedc87.png"
    );
    assert_eq!(projected[ENTERPRISE_USER_SCHEMA]["department"], "C-Suite");
    assert!(projected.get("addresses").is_none());
    assert!(projected.get("phoneNumbers").is_none());
    Ok(())
}

#[test]
fn schema_free_projection_keeps_structural_id_and_schemas_when_excluded(
) -> Result<(), Box<dyn std::error::Error>> {
    let value = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "id": "usr_123",
        "userName": "sebas@example.com",
        "password": "secret"
    });
    let projection = Scim::default().projection([
        ("attributes", "userName"),
        ("excludedAttributes", "id,schemas,password"),
    ])?;
    let projected = schema_free::project(&value, &projection)?;

    assert_eq!(
        projected["schemas"][0],
        "urn:ietf:params:scim:schemas:core:2.0:User"
    );
    assert_eq!(projected["id"], "usr_123");
    assert_eq!(projected["userName"], "sebas@example.com");
    assert!(projected.get("password").is_none());
    Ok(())
}

#[test]
fn requested_password_is_never_returned() -> Result<(), Box<dyn std::error::Error>> {
    let value = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "password": "secret"
    });
    let projection = Scim::default().projection([("attributes", "userName,password")])?;
    let projected = schema_free::project(&value, &projection)?;

    assert!(projected.get("password").is_none());
    assert_eq!(projected["userName"], "sebas@example.com");
    Ok(())
}

#[test]
fn registry_projection_keeps_returned_always_when_excluded(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:tenant:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("tenantId", AttributeType::String)
                    .returned(Returned::Always)
                    .build(),
            )
            .schema_attribute(
                SchemaAttribute::builder("debugCode", AttributeType::String)
                    .returned(Returned::Request)
                    .build(),
            )
            .build()?,
    )?;
    let value = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User", urn],
        "id": "usr_123",
        "userName": "sebas@example.com",
        urn: {
            "tenantId": "tenant_123",
            "debugCode": "debug_123"
        }
    });
    let projection = Scim::default().projection([
        ("attributes", format!("{urn}:tenantId,{urn}:debugCode")),
        (
            "excludedAttributes",
            format!("{urn}:tenantId,{urn}:debugCode"),
        ),
    ])?;
    let projected = Scim::new(registry).project(&value, &projection)?;

    assert_eq!(projected[urn]["tenantId"], "tenant_123");
    assert!(projected[urn].get("debugCode").is_none());
    Ok(())
}

#[test]
fn projection_accepts_registry_entrypoint() -> Result<(), Box<dyn std::error::Error>> {
    let value = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "id": "usr_123",
        "userName": "sebas@example.com"
    });
    let projection = Scim::default().projection([("attributes", "userName")])?;
    let projected = Scim::default().project(&value, &projection)?;

    assert_eq!(projected["userName"], "sebas@example.com");
    Ok(())
}

#[test]
fn projection_distinguishes_bad_request_path_from_bad_resource_type(
) -> Result<(), Box<dyn std::error::Error>> {
    let request_error = Scim::default()
        .projection([("attributes", "name.family.given")])
        .err()
        .ok_or_else(|| std::io::Error::other("expected projection path error"))?;
    assert_eq!(request_error.status(), ScimStatus::BAD_REQUEST);
    assert!(matches!(
        request_error,
        ScimError::Projection(ProjectionError::Path {
            selector: ProjectionSelector::Attributes,
            index: 0,
            source: PathError::UnsupportedNesting {
                boundary: PathBoundary::Attributes,
                actual: 3,
                maximum: 2,
            },
        })
    ));

    let projection = Scim::default().projection([("attributes", "userName")])?;
    let resource_error =
        schema_free::project(&serde_json::json!("resource-secret-123"), &projection)
            .err()
            .ok_or_else(|| std::io::Error::other("expected resource type error"))?;
    let response = resource_error.to_error_response();
    assert_eq!(resource_error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert!(matches!(
        resource_error,
        ScimError::Projection(ProjectionError::InvalidResourceType { .. })
    ));
    assert!(!response
        .detail
        .as_deref()
        .unwrap_or_default()
        .contains("resource-secret-123"));
    Ok(())
}

#[test]
fn registry_projection_rejects_unknown_resource_schema_entries(
) -> Result<(), Box<dyn std::error::Error>> {
    let missing = "urn:example:params:scim:schemas:extension:missing:2.0:User";
    let value = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA, missing],
        "id": "usr_123",
        "userName": "sebas@example.com"
    });
    let projection = Scim::default().projection([("attributes", "userName")])?;

    let error = Scim::default()
        .project(&value, &projection)
        .err()
        .ok_or_else(|| std::io::Error::other("expected unknown schema projection error"))?;

    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(error.scim_type(), None);
    assert!(matches!(
        error,
        ScimError::Projection(ProjectionError::RegistryFault { .. })
    ));
    Ok(())
}

#[test]
fn registry_projection_rejects_unknown_requested_attributes(
) -> Result<(), Box<dyn std::error::Error>> {
    let value = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA],
        "id": "usr_123",
        "userName": "sebas@example.com"
    });
    let projection = Scim::default().projection([("attributes", "notAUserAttribute")])?;

    let error = Scim::default()
        .project(&value, &projection)
        .err()
        .ok_or_else(|| std::io::Error::other("expected unknown requested attribute error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Projection(ProjectionError::UnknownAttribute { .. })
    ));
    Ok(())
}

#[test]
fn registry_projection_rejects_requested_inactive_extension_data(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:hidden:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(urn)
            .schema_attribute(SchemaAttribute::builder("publicCode", AttributeType::String).build())
            .build()?,
    )?;
    let value = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA],
        "id": "usr_123",
        "userName": "sebas@example.com",
        urn: {
            "publicCode": "visible-only-when-active"
        }
    });
    let projection = Scim::default().projection([("attributes", format!("{urn}:publicCode"))])?;

    let error = Scim::new(registry)
        .project(&value, &projection)
        .err()
        .ok_or_else(|| std::io::Error::other("expected inactive extension projection error"))?;

    let response = error.to_error_response();
    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(error.scim_type(), None);
    assert!(matches!(
        error,
        ScimError::Projection(ProjectionError::ResourceFault { .. })
    ));
    assert!(!response.detail.as_deref().unwrap_or_default().contains(urn));
    Ok(())
}

#[test]
fn registry_projection_rejects_default_inactive_extension_data(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:hidden:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(urn)
            .schema_attribute(SchemaAttribute::builder("publicCode", AttributeType::String).build())
            .build()?,
    )?;
    let value = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA],
        "id": "usr_123",
        "userName": "sebas@example.com",
        urn: {
            "publicCode": "visible-only-when-active"
        }
    });
    let projection = Scim::default().projection([("", ""); 0])?;

    let error = Scim::new(registry)
        .project(&value, &projection)
        .err()
        .ok_or_else(|| std::io::Error::other("expected inactive extension projection error"))?;

    let response = error.to_error_response();
    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(error.scim_type(), None);
    assert!(matches!(
        error,
        ScimError::Projection(ProjectionError::ResourceFault { .. })
    ));
    assert!(!response.detail.as_deref().unwrap_or_default().contains(urn));
    Ok(())
}

#[test]
fn registry_projection_rejects_unknown_excluded_attributes(
) -> Result<(), Box<dyn std::error::Error>> {
    let value = serde_json::json!({
        "schemas": [CORE_USER_SCHEMA],
        "id": "usr_123",
        "userName": "sebas@example.com"
    });
    let projection = Scim::default().projection([(
        "excludedAttributes",
        "urn:example:params:scim:schemas:extension:missing:2.0:User:debugCode",
    )])?;

    let error = Scim::default()
        .project(&value, &projection)
        .err()
        .ok_or_else(|| std::io::Error::other("expected unknown excluded attribute error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Projection(ProjectionError::UnknownAttribute { .. })
    ));
    Ok(())
}

#[test]
fn registry_projection_removes_returned_never_custom_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:privacy:2.0:User";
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
    let value = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User", urn],
        "id": "usr_123",
        "userName": "sebas@example.com",
        urn: {
            "internalNote": "do not return"
        }
    });
    let projection =
        Scim::default().projection([("attributes", format!("{urn}:internalNote,userName"))])?;
    let projected = Scim::new(registry).project(&value, &projection)?;

    assert_eq!(projected["userName"], "sebas@example.com");
    assert!(projected.get(urn).is_none());
    Ok(())
}

#[test]
fn typed_user_projection_rejects_custom_extension_without_registry(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:privacy:2.0:User";
    let user = User::builder()
        .id("usr_123")
        .user_name("sebas@example.com")
        .try_extension(
            urn,
            serde_json::json!({
                "internalNote": "do not return"
            }),
        )?
        .build();
    let projection =
        Scim::default().projection([("attributes", format!("{urn}:internalNote,userName"))])?;

    let error = Scim::default()
        .project(&user, &projection)
        .err()
        .ok_or_else(|| std::io::Error::other("expected unknown extension projection error"))?;

    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(error.scim_type(), None);
    assert!(matches!(
        error,
        ScimError::Projection(ProjectionError::RegistryFault { .. })
    ));
    Ok(())
}

#[test]
fn typed_user_projection_with_registry_removes_returned_never_custom_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:privacy:2.0:User";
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
    let user = User::builder()
        .id("usr_123")
        .user_name("sebas@example.com")
        .try_extension(
            urn,
            serde_json::json!({
                "internalNote": "do not return"
            }),
        )?
        .build();
    let projection =
        Scim::default().projection([("attributes", format!("{urn}:internalNote,userName"))])?;
    let projected = Scim::new(registry).project(&user, &projection)?;

    assert_eq!(projected["userName"], "sebas@example.com");
    assert!(projected.get(urn).is_none());
    Ok(())
}

#[test]
fn typed_group_projection_with_registry_removes_returned_never_custom_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:privacy:2.0:Group";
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
    let mut group = Group::builder()
        .id("grp_123")
        .display_name("Engineering")
        .build();
    group.schemas.push(urn.to_owned());
    group.extensions.insert(
        urn.to_owned(),
        serde_json::json!({
            "internalNote": "do not return"
        }),
    );
    let projection =
        Scim::default().projection([("attributes", format!("{urn}:internalNote,displayName"))])?;
    let projected = Scim::new(registry).project(&group, &projection)?;

    assert_eq!(projected["displayName"], "Engineering");
    assert!(projected.get(urn).is_none());
    Ok(())
}

#[test]
fn registry_projection_returns_request_attribute_only_when_requested(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:debug:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("diagnosticCode", AttributeType::String)
                    .returned(Returned::Request)
                    .build(),
            )
            .build()?,
    )?;
    let scim = Scim::new(registry);
    let value = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User", urn],
        "id": "usr_123",
        "userName": "sebas@example.com",
        urn: {
            "diagnosticCode": "diag-123"
        }
    });

    let default_projection = Scim::default().projection([("", ""); 0])?;
    let default_projected = scim.project(&value, &default_projection)?;
    assert!(default_projected.get(urn).is_none());

    let requested_projection =
        Scim::default().projection([("attributes", format!("{urn}:diagnosticCode"))])?;
    let requested_projected = scim.project(&value, &requested_projection)?;
    assert_eq!(requested_projected[urn]["diagnosticCode"], "diag-123");
    Ok(())
}

#[test]
fn registry_projection_parent_request_does_not_return_request_only_sub_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:profile:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("profile", AttributeType::Complex)
                    .sub_attribute(
                        SchemaAttribute::builder("display", AttributeType::String).build(),
                    )
                    .sub_attribute(
                        SchemaAttribute::builder("debugCode", AttributeType::String)
                            .returned(Returned::Request)
                            .build(),
                    )
                    .build(),
            )
            .build()?,
    )?;
    let scim = Scim::new(registry);
    let value = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User", urn],
        "id": "usr_123",
        "userName": "sebas@example.com",
        urn: {
            "profile": {
                "display": "Sebas",
                "debugCode": "debug-123"
            }
        }
    });

    let parent_projection =
        Scim::default().projection([("attributes", format!("{urn}:profile"))])?;
    let parent_projected = scim.project(&value, &parent_projection)?;
    assert_eq!(parent_projected[urn]["profile"]["display"], "Sebas");
    assert!(parent_projected[urn]["profile"].get("debugCode").is_none());

    let sub_attribute_projection =
        Scim::default().projection([("attributes", format!("{urn}:profile.debugCode"))])?;
    let sub_attribute_projected = scim.project(&value, &sub_attribute_projection)?;
    assert_eq!(
        sub_attribute_projected[urn]["profile"]["debugCode"],
        "debug-123"
    );
    assert!(sub_attribute_projected[urn]["profile"]
        .get("display")
        .is_none());
    Ok(())
}

#[test]
fn registry_projection_parent_request_does_not_return_request_only_multi_valued_sub_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:devices:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("devices", AttributeType::Complex)
                    .multi_valued(true)
                    .sub_attribute(SchemaAttribute::builder("id", AttributeType::String).build())
                    .sub_attribute(
                        SchemaAttribute::builder("debugCode", AttributeType::String)
                            .returned(Returned::Request)
                            .build(),
                    )
                    .build(),
            )
            .build()?,
    )?;
    let scim = Scim::new(registry);
    let value = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User", urn],
        "id": "usr_123",
        "userName": "sebas@example.com",
        urn: {
            "devices": [
                {"id": "dev-1", "debugCode": "debug-1"},
                {"id": "dev-2", "debugCode": "debug-2"}
            ]
        }
    });

    let parent_projection =
        Scim::default().projection([("attributes", format!("{urn}:devices"))])?;
    let parent_projected = scim.project(&value, &parent_projection)?;
    assert_eq!(parent_projected[urn]["devices"][0]["id"], "dev-1");
    assert_eq!(parent_projected[urn]["devices"][1]["id"], "dev-2");
    assert!(parent_projected[urn]["devices"][0]
        .get("debugCode")
        .is_none());
    assert!(parent_projected[urn]["devices"][1]
        .get("debugCode")
        .is_none());

    let sub_attribute_projection =
        Scim::default().projection([("attributes", format!("{urn}:devices.debugCode"))])?;
    let sub_attribute_projected = scim.project(&value, &sub_attribute_projection)?;
    assert_eq!(
        sub_attribute_projected[urn]["devices"][0]["debugCode"],
        "debug-1"
    );
    assert_eq!(
        sub_attribute_projected[urn]["devices"][1]["debugCode"],
        "debug-2"
    );
    assert!(sub_attribute_projected[urn]["devices"][0]
        .get("id")
        .is_none());
    assert!(sub_attribute_projected[urn]["devices"][1]
        .get("id")
        .is_none());
    Ok(())
}

#[test]
fn registry_projection_restores_returned_always_custom_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:tenant:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("tenantId", AttributeType::String)
                    .returned(Returned::Always)
                    .build(),
            )
            .build()?,
    )?;
    let value = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User", urn],
        "id": "usr_123",
        "userName": "sebas@example.com",
        urn: {
            "tenantId": "tenant_123"
        }
    });
    let projection = Scim::default().projection([
        ("attributes", "userName".to_owned()),
        ("excludedAttributes", format!("{urn}:tenantId,id,schemas")),
    ])?;
    let projected = Scim::new(registry).project(&value, &projection)?;

    assert_eq!(projected["schemas"][1], urn);
    assert_eq!(projected["id"], "usr_123");
    assert_eq!(projected[urn]["tenantId"], "tenant_123");
    assert_eq!(projected["userName"], "sebas@example.com");
    Ok(())
}

#[test]
fn registry_projection_restores_returned_always_multi_valued_sub_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:licenses:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("licenses", AttributeType::Complex)
                    .multi_valued(true)
                    .sub_attribute(
                        SchemaAttribute::builder("id", AttributeType::String)
                            .returned(Returned::Always)
                            .build(),
                    )
                    .sub_attribute(SchemaAttribute::builder("name", AttributeType::String).build())
                    .build(),
            )
            .build()?,
    )?;
    let value = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User", urn],
        "id": "usr_123",
        "userName": "sebas@example.com",
        urn: {
            "licenses": [
                {"id": "lic-1", "name": "Core"},
                {"id": "lic-2", "name": "Add-on"}
            ]
        }
    });
    let projection = Scim::default().projection([("attributes", "userName")])?;
    let projected = Scim::new(registry).project(&value, &projection)?;

    assert_eq!(projected["userName"], "sebas@example.com");
    assert_eq!(projected[urn]["licenses"][0]["id"], "lic-1");
    assert_eq!(projected[urn]["licenses"][1]["id"], "lic-2");
    assert!(projected[urn]["licenses"][0].get("name").is_none());
    assert!(projected[urn]["licenses"][1].get("name").is_none());
    Ok(())
}

#[test]
fn registry_projection_restores_returned_always_sub_attribute_under_request_only_parent(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:sessions:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("sessions", AttributeType::Complex)
                    .multi_valued(true)
                    .returned(Returned::Request)
                    .sub_attribute(
                        SchemaAttribute::builder("id", AttributeType::String)
                            .returned(Returned::Always)
                            .build(),
                    )
                    .sub_attribute(
                        SchemaAttribute::builder("secret", AttributeType::String).build(),
                    )
                    .build(),
            )
            .build()?,
    )?;
    let value = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User", urn],
        "id": "usr_123",
        "userName": "sebas@example.com",
        urn: {
            "sessions": [
                {"id": "sess-1", "secret": "do-not-return"},
                {"id": "sess-2", "secret": "do-not-return"}
            ]
        }
    });
    let projection = Scim::default().projection([("attributes", "userName")])?;
    let projected = Scim::new(registry).project(&value, &projection)?;

    assert_eq!(projected["userName"], "sebas@example.com");
    assert_eq!(projected[urn]["sessions"][0]["id"], "sess-1");
    assert_eq!(projected[urn]["sessions"][1]["id"], "sess-2");
    assert!(projected[urn]["sessions"][0].get("secret").is_none());
    assert!(projected[urn]["sessions"][1].get("secret").is_none());
    Ok(())
}

#[test]
fn registry_projection_excluded_container_keeps_returned_always_sub_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:licenses:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("licenses", AttributeType::Complex)
                    .multi_valued(true)
                    .sub_attribute(
                        SchemaAttribute::builder("id", AttributeType::String)
                            .returned(Returned::Always)
                            .build(),
                    )
                    .sub_attribute(SchemaAttribute::builder("name", AttributeType::String).build())
                    .build(),
            )
            .build()?,
    )?;
    let value = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User", urn],
        "id": "usr_123",
        "userName": "sebas@example.com",
        urn: {
            "licenses": [
                {"id": "lic-1", "name": "Core"},
                {"id": "lic-2", "name": "Add-on"}
            ]
        }
    });
    let projection =
        Scim::default().projection([("excludedAttributes", format!("{urn}:licenses"))])?;
    let projected = Scim::new(registry).project(&value, &projection)?;

    assert_eq!(projected[urn]["licenses"][0]["id"], "lic-1");
    assert_eq!(projected[urn]["licenses"][1]["id"], "lic-2");
    assert!(projected[urn]["licenses"][0].get("name").is_none());
    assert!(projected[urn]["licenses"][1].get("name").is_none());
    Ok(())
}
