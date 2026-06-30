use scim_rs::v2::{
    PatchApplier, PatchRequest, SchemaRegistry, ScimType, CORE_GROUP_SCHEMA, CORE_USER_SCHEMA,
    ENTERPRISE_USER_SCHEMA,
};
use serde_json::json;
#[test]
fn applies_filtered_array_update_to_json() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "emails": [
            {"type": "home", "value": "old@home.test"},
            {"type": "work", "value": "old@example.com"}
        ]
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "emails[type eq \"work\"].value", "value": "new@example.com"}
        ]
    }))?;

    PatchApplier::new().apply_json(&mut user, patch)?;
    assert_eq!(user["emails"][1]["value"], "new@example.com");
    Ok(())
}

#[test]
fn rejects_read_only_patch_path() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({"id": "usr_123"});
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "id", "value": "usr_456"}
        ]
    }))?;

    let result = PatchApplier::new().apply_json(&mut user, patch);
    assert!(result.is_err());
    Ok(())
}

#[test]
fn remove_missing_attribute_returns_no_target_and_rolls_back(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "userName": "sebas@example.com",
        "active": true
    });
    let original = user.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "remove", "path": "emails"}
        ]
    }))?;

    let error = PatchApplier::new()
        .apply_json(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected noTarget error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::NoTarget));
    assert_eq!(user, original);
    Ok(())
}

#[test]
fn filtered_replace_without_match_returns_no_target() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "emails": [
            {"type": "home", "value": "home@example.com"}
        ]
    });
    let original = user.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "emails[type eq \"work\"].value", "value": "work@example.com"}
        ]
    }))?;

    let error = PatchApplier::new()
        .apply_json(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected noTarget error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::NoTarget));
    assert_eq!(user, original);
    Ok(())
}

#[test]
fn filtered_path_on_non_array_returns_invalid_path() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "emails": {
            "type": "work",
            "value": "old@example.com"
        }
    });
    let original = user.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "emails[type eq \"work\"].value", "value": "new@example.com"}
        ]
    }))?;

    let error = PatchApplier::new()
        .apply_json(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalidPath error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidPath));
    assert_eq!(user, original);
    Ok(())
}

#[test]
fn schema_aware_group_member_value_rejects_immutable_sub_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "schemas": [CORE_GROUP_SCHEMA],
        "displayName": "Admins",
        "members": [
            {"value": "old", "type": "User"}
        ]
    });
    let original = group.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "members.value", "value": "new"}
        ]
    }))?;

    let error = PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut group, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected mutability error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::Mutability));
    assert_eq!(group, original);
    Ok(())
}

#[test]
fn schema_aware_filtered_group_member_value_rejects_immutable_sub_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "schemas": [CORE_GROUP_SCHEMA],
        "displayName": "Admins",
        "members": [
            {"value": "old", "type": "User", "display": "Old User"}
        ]
    });
    let original = group.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "members[value eq \"old\"].value", "value": "new"}
        ]
    }))?;

    let error = PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut group, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected mutability error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::Mutability));
    assert_eq!(group, original);
    Ok(())
}

#[test]
fn schema_aware_filtered_group_member_object_rejects_immutable_sub_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "schemas": [CORE_GROUP_SCHEMA],
        "displayName": "Admins",
        "members": [
            {
                "value": "old",
                "$ref": "/Users/old",
                "type": "User",
                "display": "Old User"
            }
        ]
    });
    let original = group.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "path": "members[value eq \"old\"]",
                "value": {
                    "value": "new",
                    "$ref": "/Users/new",
                    "type": "User",
                    "display": "New User"
                }
            }
        ]
    }))?;

    let error = PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut group, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected mutability error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::Mutability));
    assert_eq!(group, original);
    Ok(())
}

#[test]
fn schema_aware_enterprise_manager_object_rejects_read_only_sub_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA],
        "userName": "bjensen@example.com",
        ENTERPRISE_USER_SCHEMA: {
            "manager": {
                "value": "manager-1",
                "displayName": "Original Manager"
            }
        }
    });
    let original = user.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "path": format!("{ENTERPRISE_USER_SCHEMA}:manager"),
                "value": {
                    "value": "manager-1",
                    "displayName": "Changed Manager"
                }
            }
        ]
    }))?;

    let error = PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected mutability error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::Mutability));
    assert_eq!(user, original);
    Ok(())
}

#[test]
fn accepts_schema_registry_builder_method() {
    let applier = PatchApplier::new().schema_registry(SchemaRegistry::scim_v2());
    assert!(applier.registry().is_some());
}

#[test]
fn rejects_read_only_groups_patch_path() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({"groups": [{"value": "grp_123"}]});
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "remove", "path": "groups"}
        ]
    }))?;

    let result = PatchApplier::new().apply_json(&mut user, patch);
    assert!(result.is_err());
    Ok(())
}

#[test]
fn patch_path_deserializes_as_typed_path() -> Result<(), Box<dyn std::error::Error>> {
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "emails[type eq \"work\"].value", "value": "new@example.com"}
        ]
    }))?;

    let path = patch.operations[0].path.as_ref().ok_or("missing path")?;
    assert_eq!(path.to_string(), r#"emails[type eq "work"].value"#);
    Ok(())
}

#[test]
fn schema_aware_add_wraps_single_value_for_multi_valued_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com"
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "add",
                "path": "emails",
                "value": {"value": "sebas@example.com", "type": "work"}
            }
        ]
    }))?;

    PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut user, patch)?;

    assert_eq!(user["emails"][0]["value"], "sebas@example.com");
    Ok(())
}

#[test]
fn schema_aware_add_primary_multi_valued_value_clears_existing_primary(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "emails": [
            {"value": "old@example.com", "type": "home", "primary": true}
        ]
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "add",
                "path": "emails",
                "value": {"value": "new@example.com", "type": "work", "primary": true}
            }
        ]
    }))?;

    PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut user, patch)?;

    assert_eq!(user["emails"].as_array().map(Vec::len), Some(2));
    assert_eq!(user["emails"][0]["primary"], false);
    assert_eq!(user["emails"][1]["primary"], true);
    Ok(())
}

#[test]
fn schema_aware_patch_rejects_unknown_attribute_path() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "bjensen@example.com"
    });
    let original = user.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "localOnly", "value": "shadow"}
        ]
    }))?;

    let error = PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected unknown PATCH path error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidPath));
    assert_eq!(user, original);
    Ok(())
}

#[test]
fn schema_aware_pathless_patch_rejects_unknown_attribute() -> Result<(), Box<dyn std::error::Error>>
{
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "bjensen@example.com"
    });
    let original = user.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "add",
                "value": {
                    "localOnly": "shadow"
                }
            }
        ]
    }))?;

    let error = PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected unknown pathless PATCH error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidPath));
    assert_eq!(user, original);
    Ok(())
}

#[test]
fn schema_aware_patch_rejects_unknown_filtered_sub_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "bjensen@example.com",
        "emails": [
            {"value": "bjensen@example.com", "type": "work"}
        ]
    });
    let original = user.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "path": "emails[type eq \"work\"].localOnly",
                "value": "shadow"
            }
        ]
    }))?;

    let error = PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected unknown filtered sub-attribute error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidPath));
    assert_eq!(user, original);
    Ok(())
}

#[test]
fn schema_aware_patch_rejects_unknown_filter_attribute() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "bjensen@example.com",
        "emails": [
            {"value": "bjensen@example.com", "type": "work"}
        ]
    });
    let original = user.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "path": "emails[localOnly eq \"work\"].value",
                "value": "new@example.com"
            }
        ]
    }))?;

    let error = PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected unknown PATCH filter attribute error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    assert_eq!(user, original);
    Ok(())
}

#[test]
fn schema_free_patch_still_allows_unknown_attribute_path() -> Result<(), Box<dyn std::error::Error>>
{
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "bjensen@example.com"
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "localOnly", "value": "shadow"}
        ]
    }))?;

    PatchApplier::new().apply_json(&mut user, patch)?;

    assert_eq!(user["localOnly"], "shadow");
    Ok(())
}
