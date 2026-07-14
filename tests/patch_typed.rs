mod patch_support;

use patch_support::registry_with_license_extension;
use scim_rs::v2::{
    error::PatchError, user::Email, Group, PatchApplier, PatchRequest, SchemaRegistry, ScimError,
    ScimType, User,
};
use serde_json::json;
#[test]
fn applies_replace_to_typed_user() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = User::builder()
        .id("usr_123")
        .user_name("old@example.com")
        .active(true)
        .build();
    let patch: PatchRequest = serde_json::from_value(json!({
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
        "Operations": [
            {"op": "Replace", "path": "userName", "value": "new@example.com"}
        ]
    }))?;

    PatchApplier::new().apply_to_user(&mut user, patch)?;
    assert_eq!(user.user_name(), Some("new@example.com"));
    Ok(())
}

#[test]
fn apply_validated_to_user_rejects_wrong_message_schema_without_mutating_user(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = User::builder()
        .id("usr_123")
        .user_name("old@example.com")
        .active(true)
        .build();
    let original = user.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "Operations": [
            {"op": "replace", "path": "userName", "value": "new@example.com"}
        ]
    }))?;

    let error = PatchApplier::new()
        .apply_validated_to_user(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid schema error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert_eq!(user, original);
    Ok(())
}

#[test]
fn typed_user_patch_rolls_back_when_patched_shape_cannot_deserialize(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = User::builder()
        .id("usr_123")
        .user_name("typed@example.com")
        .email_attr(Email {
            value: Some("typed@example.com".to_owned()),
            display: None,
            type_: Some("work".to_owned()),
            primary: Some(true),
        })
        .build();
    let original = user.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "emails", "value": "not-an-array"}
        ]
    }))?;

    let error = PatchApplier::new()
        .apply_to_user(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected typed deserialization error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    let ScimError::Patch(PatchError::ResultValidation { source }) = &error else {
        return Err(std::io::Error::other("expected typed User result validation error").into());
    };
    assert_eq!(source.scim_type(), Some(ScimType::InvalidValue));
    assert_eq!(user, original);
    Ok(())
}

#[test]
fn typed_group_patch_rolls_back_when_patched_shape_cannot_deserialize(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut group = Group::builder()
        .id("grp_123")
        .display_name("Admins")
        .member("usr_123")
        .build();
    let original = group.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "displayName", "value": ["not-a-string"]}
        ]
    }))?;

    let error = PatchApplier::new()
        .apply_to_group(&mut group, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected typed deserialization error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    let ScimError::Patch(PatchError::ResultValidation { source }) = &error else {
        return Err(std::io::Error::other("expected typed Group result validation error").into());
    };
    assert_eq!(source.scim_type(), Some(ScimType::InvalidValue));
    assert_eq!(group, original);
    Ok(())
}

#[test]
fn apply_validated_to_group_rejects_wrong_message_schema_without_mutating_group(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut group = Group::builder()
        .id("grp_123")
        .display_name("Admins")
        .member("usr_123")
        .build();
    let original = group.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:Group"],
        "Operations": [
            {"op": "replace", "path": "displayName", "value": "Operators"}
        ]
    }))?;

    let error = PatchApplier::new()
        .apply_validated_to_group(&mut group, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid schema error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert_eq!(group, original);
    Ok(())
}

#[test]
fn typed_user_schema_aware_patch_preserves_extension_map() -> Result<(), Box<dyn std::error::Error>>
{
    let urn = "urn:example:params:scim:schemas:extension:license:2.0:User";
    let mut user = User::builder()
        .id("usr_123")
        .user_name("typed@example.com")
        .try_extension(
            urn,
            json!({
                "status": "active",
                "licenses": [
                    {"id": "old-license", "serial": "OLD", "primary": true}
                ]
            }),
        )?
        .build();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "add",
                "value": {
                    urn: {
                        "licenses": [
                            {"id": "new-license", "serial": "NEW", "primary": true}
                        ]
                    }
                }
            }
        ]
    }))?;

    PatchApplier::new()
        .schema_registry(registry_with_license_extension(urn)?)
        .apply_to_user(&mut user, patch)?;

    let extension = user
        .extensions
        .get(urn)
        .ok_or_else(|| std::io::Error::other("expected extension to remain present"))?;
    assert_eq!(extension["status"], "active");
    assert_eq!(extension["licenses"].as_array().map(Vec::len), Some(2));
    assert_eq!(extension["licenses"][0]["primary"], false);
    assert_eq!(extension["licenses"][1]["primary"], true);
    Ok(())
}

#[test]
fn typed_user_schema_aware_pathless_add_appends_and_normalizes_primary(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = User::builder()
        .id("usr_123")
        .user_name("typed@example.com")
        .email_attr(Email {
            value: Some("old@example.com".to_owned()),
            display: None,
            type_: Some("home".to_owned()),
            primary: Some(true),
        })
        .build();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "add",
                "value": {
                    "emails": [
                        {"value": "new@example.com", "type": "work", "primary": true}
                    ],
                    "nickName": "Babs"
                }
            }
        ]
    }))?;

    PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_to_user(&mut user, patch)?;

    assert_eq!(user.emails.len(), 2);
    assert_eq!(user.emails[0].primary, Some(false));
    assert_eq!(user.emails[1].primary, Some(true));
    assert_eq!(user.nick_name.as_deref(), Some("Babs"));
    Ok(())
}

#[test]
fn typed_group_default_rejects_immutable_member_value_and_rolls_back(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut group = Group::builder()
        .id("grp_123")
        .display_name("Admins")
        .member("usr_123")
        .build();
    let original = group.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "members.value", "value": "usr_456"}
        ]
    }))?;

    let error = PatchApplier::new()
        .apply_to_group(&mut group, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected typed mutability error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::Mutability));
    assert_eq!(group, original);
    Ok(())
}
