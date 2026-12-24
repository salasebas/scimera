use scimera::v2::{
    decode_unvalidated, EnterpriseUser, ErrorResponse, Group, GroupMembership, ListResponse,
    Member, PatchRequest, Scim, ScimId, ScimType, User, CORE_GROUP_SCHEMA, CORE_USER_SCHEMA,
    ENTERPRISE_USER_SCHEMA, LIST_RESPONSE_SCHEMA,
};
use serde_json::json;

#[test]
fn user_roundtrips_with_scim_field_names() -> Result<(), Box<dyn std::error::Error>> {
    let user = User::builder()
        .id("usr_123")
        .user_name("sebas@example.com")
        .active(true)
        .work_email("sebas@example.com")
        .enterprise_user(EnterpriseUser::builder().department("Engineering").build())
        .build();

    let value = serde_json::to_value(&user)?;
    assert_eq!(value["schemas"][0], CORE_USER_SCHEMA);
    assert_eq!(value["userName"], "sebas@example.com");
    assert_eq!(
        value["urn:ietf:params:scim:schemas:extension:enterprise:2.0:User"]["department"],
        "Engineering"
    );

    let roundtrip: User = serde_json::from_value(value)?;
    assert_eq!(roundtrip.user_name(), Some("sebas@example.com"));
    assert_eq!(
        roundtrip
            .enterprise_user()
            .and_then(|value| value.department.as_deref()),
        Some("Engineering")
    );
    Ok(())
}

#[test]
fn user_uses_typed_ids_and_enterprise_user_storage() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = User::builder()
        .id(ScimId::new("usr_123"))
        .user_name("sebas@example.com")
        .enterprise_user(EnterpriseUser::builder().department("Engineering").build())
        .build();
    user.extensions.insert(
        ENTERPRISE_USER_SCHEMA.to_owned(),
        json!({"department": "Shadow"}),
    );

    assert_eq!(user.id(), Some("usr_123"));
    assert_eq!(
        user.enterprise_user()
            .and_then(|value| value.department.as_deref()),
        Some("Engineering")
    );

    let value = user.to_json_value()?;
    assert_eq!(value["id"], "usr_123");
    assert_eq!(value[ENTERPRISE_USER_SCHEMA]["department"], "Engineering");
    let object = value
        .as_object()
        .ok_or_else(|| std::io::Error::other("expected user object"))?;
    let enterprise_keys = object
        .keys()
        .filter(|key| key.as_str() == ENTERPRISE_USER_SCHEMA)
        .count();
    assert_eq!(enterprise_keys, 1);
    Ok(())
}

#[test]
fn user_serialization_omits_write_only_password_but_deserializes_input(
) -> Result<(), Box<dyn std::error::Error>> {
    let user: User = serde_json::from_value(json!({
        "schemas": [CORE_USER_SCHEMA],
        "id": "usr_123",
        "userName": "sebas@example.com",
        "password": "secret"
    }))?;

    assert_eq!(user.password.as_deref(), Some("secret"));

    let value = serde_json::to_value(user)?;
    assert_eq!(value["userName"], "sebas@example.com");
    assert!(value.get("password").is_none());
    Ok(())
}

#[test]
fn group_roundtrips_with_members() -> Result<(), Box<dyn std::error::Error>> {
    let group = Group::builder()
        .id("grp_123")
        .display_name("Admins")
        .user_member("usr_123")
        .build();

    let value = serde_json::to_value(&group)?;
    assert_eq!(value["schemas"][0], CORE_GROUP_SCHEMA);
    assert_eq!(value["displayName"], "Admins");
    assert_eq!(value["members"][0]["value"], "usr_123");

    let roundtrip: Group = serde_json::from_value(value)?;
    assert_eq!(roundtrip.display_name(), Some("Admins"));
    Ok(())
}

#[test]
fn relationship_references_serialize_ref_fields() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = User::builder()
        .id("usr_123")
        .user_name("sebas@example.com")
        .build();
    user.groups.push(GroupMembership {
        value: Some(ScimId::from("grp_123")),
        ref_: Some("https://example.com/scim/v2/Groups/grp_123".to_owned()),
        display: Some("Admins".to_owned()),
        type_: Some("direct".to_owned()),
    });

    let mut group = Group::builder()
        .id("grp_123")
        .display_name("Admins")
        .build();
    group.members.push(Member {
        value: Some(ScimId::from("usr_123")),
        ref_: Some("https://example.com/scim/v2/Users/usr_123".to_owned()),
        display: Some("Sebastian".to_owned()),
        type_: Some("User".to_owned()),
    });

    let user_value = serde_json::to_value(&user)?;
    let group_value = serde_json::to_value(&group)?;

    assert_eq!(user_value["groups"][0]["value"], "grp_123");
    assert_eq!(
        user_value["groups"][0]["$ref"],
        "https://example.com/scim/v2/Groups/grp_123"
    );
    assert_eq!(user_value["groups"][0]["type"], "direct");
    assert_eq!(group_value["members"][0]["value"], "usr_123");
    assert_eq!(
        group_value["members"][0]["$ref"],
        "https://example.com/scim/v2/Users/usr_123"
    );
    assert_eq!(group_value["members"][0]["type"], "User");
    Ok(())
}

#[test]
fn list_response_preserves_uppercase_resources() -> Result<(), Box<dyn std::error::Error>> {
    let response = ListResponse {
        schemas: vec![LIST_RESPONSE_SCHEMA.to_owned()],
        total_results: Some(1),
        start_index: Some(1),
        items_per_page: 1,
        resources: vec![json!({"id": "usr_123"})],
        next_cursor: None,
        previous_cursor: None,
    };

    let value = serde_json::to_value(response)?;
    assert_eq!(value["Resources"][0]["id"], "usr_123");
    assert_eq!(value["totalResults"], 1);
    Ok(())
}

#[test]
fn user_and_group_json_helpers_parse_and_serialize() -> Result<(), Box<dyn std::error::Error>> {
    let user: User = decode_unvalidated(
        r#"{"schemas":["urn:ietf:params:scim:schemas:core:2.0:User"],"id":"usr_123","userName":"sebas@example.com"}"#,
    )?;
    assert_eq!(user.id(), Some("usr_123"));
    assert_eq!(user.user_name(), Some("sebas@example.com"));
    assert_eq!(user.to_json_value()?["id"], "usr_123");

    let group: Group = decode_unvalidated(
        br#"{"schemas":["urn:ietf:params:scim:schemas:core:2.0:Group"],"id":"grp_123","displayName":"Admins"}"#,
    )?;
    assert_eq!(group.id(), Some("grp_123"));
    assert_eq!(group.display_name(), Some("Admins"));
    assert!(group
        .to_json_string()?
        .contains("\"displayName\":\"Admins\""));
    Ok(())
}

#[test]
fn protocol_message_json_helpers_parse_and_serialize() -> Result<(), Box<dyn std::error::Error>> {
    let parsed = Scim::default().patch(
        json!({
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
            "Operations": [{"op": "replace", "path": "active", "value": false}]
        })
        .to_string(),
    )?;
    assert_eq!(parsed.operations().len(), 1);
    let patch = PatchRequest {
        schemas: vec!["urn:ietf:params:scim:api:messages:2.0:PatchOp".to_owned()],
        operations: parsed.operations().to_vec(),
    };
    assert_eq!(
        patch.to_json_value()?["schemas"][0],
        "urn:ietf:params:scim:api:messages:2.0:PatchOp"
    );

    let error: ErrorResponse = decode_unvalidated(
        r#"{"schemas":["urn:ietf:params:scim:api:messages:2.0:Error"],"status":"400","scimType":"invalidValue"}"#,
    )?;
    assert_eq!(
        error.scim_type.as_deref(),
        Some(ScimType::InvalidValue.as_str())
    );
    assert!(error.to_json_string()?.contains("\"status\":\"400\""));
    Ok(())
}
