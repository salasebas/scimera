use scim_rs::v2::{
    group::Member, user::GroupMembership, EnterpriseUser, Group, User, CORE_GROUP_SCHEMA,
    CORE_USER_SCHEMA,
};
use serde_json::json;

#[test]
fn user_roundtrips_with_scim_field_names() -> Result<(), Box<dyn std::error::Error>> {
    let user = User::builder()
        .id("usr_123")
        .user_name("sebas@example.com")
        .active(true)
        .email("sebas@example.com")
        .enterprise_user(EnterpriseUser::builder().department("Engineering").build())
        .build()?;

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
            .enterprise_user()?
            .and_then(|value| value.department),
        Some("Engineering".to_owned())
    );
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
        .member("usr_123")
        .build()?;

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
        .build()?;
    user.groups.push(GroupMembership {
        value: Some("grp_123".to_owned()),
        ref_: Some("https://example.com/scim/v2/Groups/grp_123".to_owned()),
        display: Some("Admins".to_owned()),
        type_: Some("direct".to_owned()),
    });

    let mut group = Group::builder()
        .id("grp_123")
        .display_name("Admins")
        .build()?;
    group.members.push(Member {
        value: Some("usr_123".to_owned()),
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
    let response = scim_rs::v2::ListResponse::new(vec![json!({"id": "usr_123"})])
        .total_results(1)
        .start_index(1)
        .items_per_page(1);

    let value = serde_json::to_value(response)?;
    assert_eq!(value["Resources"][0]["id"], "usr_123");
    assert_eq!(value["totalResults"], 1);
    Ok(())
}
