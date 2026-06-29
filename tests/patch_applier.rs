use scim_rs::v2::{
    schema::{Mutability, SchemaAttribute},
    user::Email,
    AttributeType, Group, PatchApplier, PatchRequest, Schema, SchemaRegistry, ScimLimits, ScimType,
    User, CORE_GROUP_SCHEMA, CORE_USER_SCHEMA, PATCH_OP_SCHEMA,
};
use serde_json::json;

fn registry_with_license_extension(
    urn: &str,
) -> Result<SchemaRegistry, Box<dyn std::error::Error>> {
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_extension(
        Schema::builder(urn)
            .schema_attribute(SchemaAttribute::builder("status", AttributeType::String).build())
            .schema_attribute(
                SchemaAttribute::builder("licenses", AttributeType::Complex)
                    .multi_valued(true)
                    .sub_attribute(SchemaAttribute::builder("id", AttributeType::String).build())
                    .sub_attribute(
                        SchemaAttribute::builder("serial", AttributeType::String)
                            .case_exact(true)
                            .build(),
                    )
                    .sub_attribute(
                        SchemaAttribute::builder("primary", AttributeType::Boolean).build(),
                    )
                    .build(),
            )
            .build()?,
    )?;
    Ok(registry)
}

#[test]
fn applies_replace_to_typed_user() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = User::builder()
        .id("usr_123")
        .user_name("old@example.com")
        .active(true)
        .build()?;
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
        .build()?;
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
        .build()?;
    let original = group.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "members", "value": "not-an-array"}
        ]
    }))?;

    let error = PatchApplier::new()
        .apply_to_group(&mut group, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected typed deserialization error"))?;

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
        .extension(
            urn,
            json!({
                "status": "active",
                "licenses": [
                    {"id": "old-license", "serial": "OLD", "primary": true}
                ]
            }),
        )?
        .build()?;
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
        .build()?;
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
fn typed_group_schema_aware_rejects_immutable_member_value_and_rolls_back(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut group = Group::builder()
        .id("grp_123")
        .display_name("Admins")
        .member("usr_123")
        .build()?;
    let original = group.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "members.value", "value": "usr_456"}
        ]
    }))?;

    let error = PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_to_group(&mut group, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected typed mutability error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::Mutability));
    assert_eq!(group, original);
    Ok(())
}

#[test]
fn patch_request_validation_accepts_valid_message() -> Result<(), Box<dyn std::error::Error>> {
    let patch: PatchRequest = serde_json::from_value(json!({
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
        "Operations": [
            {"op": "replace", "path": "userName", "value": "new@example.com"}
        ]
    }))?;

    patch.validate()?;
    Ok(())
}

#[test]
fn patch_request_validation_rejects_wrong_schema_and_bad_operation_shape(
) -> Result<(), Box<dyn std::error::Error>> {
    let wrong_schema: PatchRequest = serde_json::from_value(json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "Operations": [
            {"op": "replace", "path": "userName", "value": "new@example.com"}
        ]
    }))?;
    let error = wrong_schema
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid schema error"))?;
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));

    let extra_schema: PatchRequest = serde_json::from_value(json!({
        "schemas": [PATCH_OP_SCHEMA, "urn:example:extra"],
        "Operations": [
            {"op": "replace", "path": "userName", "value": "new@example.com"}
        ]
    }))?;
    let error = extra_schema
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected extra schema error"))?;
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));

    let pathless_scalar_add: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "add", "value": "not-an-object"}
        ]
    }))?;
    assert_eq!(
        pathless_scalar_add
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected invalid value error"))?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let pathless_remove: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "remove"}
        ]
    }))?;
    assert_eq!(
        pathless_remove
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected invalid path error"))?
            .scim_type(),
        Some(ScimType::InvalidPath)
    );
    Ok(())
}

#[test]
fn patch_request_validation_enforces_operation_limit() -> Result<(), Box<dyn std::error::Error>> {
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "userName", "value": "a@example.com"},
            {"op": "replace", "path": "displayName", "value": "A"}
        ]
    }))?;
    let limits = ScimLimits {
        max_patch_operations: 1,
        ..ScimLimits::default()
    };

    let error = patch
        .validate_with_limits(limits)
        .err()
        .ok_or_else(|| std::io::Error::other("expected tooMany error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::TooMany));
    Ok(())
}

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

#[test]
fn schema_aware_pathless_add_appends_multi_valued_values_and_normalizes_primary(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com",
        "emails": [
            {"value": "old@example.com", "type": "home", "primary": true}
        ]
    });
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
        .apply_json(&mut user, patch)?;

    assert_eq!(user["emails"].as_array().map(Vec::len), Some(2));
    assert_eq!(user["emails"][0]["primary"], false);
    assert_eq!(user["emails"][1]["primary"], true);
    assert_eq!(user["nickName"], "Babs");
    Ok(())
}

#[test]
fn schema_aware_pathless_add_appends_extension_multi_valued_values_and_normalizes_primary(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:license:2.0:User";
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA, urn],
        "userName": "bjensen@example.com",
        urn: {
            "licenses": [
                {"id": "old-license", "primary": true}
            ]
        }
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "add",
                "value": {
                    urn: {
                        "licenses": [
                            {"id": "new-license", "primary": true}
                        ]
                    }
                }
            }
        ]
    }))?;

    PatchApplier::new()
        .schema_registry(registry_with_license_extension(urn)?)
        .apply_json(&mut user, patch)?;

    assert_eq!(user[urn]["licenses"].as_array().map(Vec::len), Some(2));
    assert_eq!(user[urn]["licenses"][0]["primary"], false);
    assert_eq!(user[urn]["licenses"][1]["primary"], true);
    assert_eq!(user[urn]["licenses"][1]["id"], "new-license");
    Ok(())
}

#[test]
fn schema_aware_pathless_add_wraps_single_extension_multi_valued_value(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:license:2.0:User";
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA, urn],
        "userName": "bjensen@example.com"
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "add",
                "value": {
                    urn: {
                        "licenses": {"id": "new-license"}
                    }
                }
            }
        ]
    }))?;

    PatchApplier::new()
        .schema_registry(registry_with_license_extension(urn)?)
        .apply_json(&mut user, patch)?;

    assert_eq!(user[urn]["licenses"].as_array().map(Vec::len), Some(1));
    assert_eq!(user[urn]["licenses"][0]["id"], "new-license");
    Ok(())
}

#[test]
fn schema_aware_pathless_replace_extension_attribute_preserves_siblings(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:license:2.0:User";
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA, urn],
        "userName": "bjensen@example.com",
        urn: {
            "status": "active",
            "licenses": [
                {"id": "existing-license", "serial": "EXISTING"}
            ]
        }
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "value": {
                    urn: {
                        "status": "suspended"
                    }
                }
            }
        ]
    }))?;

    PatchApplier::new()
        .schema_registry(registry_with_license_extension(urn)?)
        .apply_json(&mut user, patch)?;

    assert_eq!(user[urn]["status"], "suspended");
    assert_eq!(user[urn]["licenses"][0]["id"], "existing-license");
    Ok(())
}

#[test]
fn schema_aware_pathless_replace_extension_multi_valued_attribute_preserves_siblings(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:license:2.0:User";
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA, urn],
        "userName": "bjensen@example.com",
        urn: {
            "status": "active",
            "licenses": [
                {"id": "old-license", "serial": "OLD"},
                {"id": "second-license", "serial": "SECOND"}
            ]
        }
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "value": {
                    urn: {
                        "licenses": [
                            {"id": "new-license", "serial": "NEW"}
                        ]
                    }
                }
            }
        ]
    }))?;

    PatchApplier::new()
        .schema_registry(registry_with_license_extension(urn)?)
        .apply_json(&mut user, patch)?;

    assert_eq!(user[urn]["status"], "active");
    assert_eq!(user[urn]["licenses"].as_array().map(Vec::len), Some(1));
    assert_eq!(user[urn]["licenses"][0]["id"], "new-license");
    Ok(())
}

#[test]
fn schema_aware_filtered_extension_replace_updates_sub_attribute_and_normalizes_primary(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:license:2.0:User";
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA, urn],
        "userName": "bjensen@example.com",
        urn: {
            "licenses": [
                {"id": "old-license", "serial": "OLD", "primary": true},
                {"id": "new-license", "serial": "NEW"}
            ]
        }
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "path": format!("{urn}:licenses[serial eq \"NEW\"].primary"),
                "value": true
            }
        ]
    }))?;

    PatchApplier::new()
        .schema_registry(registry_with_license_extension(urn)?)
        .apply_json(&mut user, patch)?;

    assert_eq!(user[urn]["licenses"][0]["primary"], false);
    assert_eq!(user[urn]["licenses"][1]["primary"], true);
    Ok(())
}

#[test]
fn schema_aware_filtered_extension_replace_honors_case_exact_sub_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:license:2.0:User";
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA, urn],
        "userName": "bjensen@example.com",
        urn: {
            "licenses": [
                {"id": "new-license", "serial": "NEW", "primary": false}
            ]
        }
    });
    let original = user.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "path": format!("{urn}:licenses[serial eq \"new\"].primary"),
                "value": true
            }
        ]
    }))?;

    let error = PatchApplier::new()
        .schema_registry(registry_with_license_extension(urn)?)
        .apply_json(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected caseExact noTarget error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::NoTarget));
    assert_eq!(user, original);
    Ok(())
}

#[test]
fn schema_aware_filtered_extension_remove_honors_case_exact_sub_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:license:2.0:User";
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA, urn],
        "userName": "bjensen@example.com",
        urn: {
            "licenses": [
                {"id": "new-license", "serial": "NEW"}
            ]
        }
    });
    let original = user.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "remove",
                "path": format!("{urn}:licenses[serial eq \"new\"]")
            }
        ]
    }))?;

    let error = PatchApplier::new()
        .schema_registry(registry_with_license_extension(urn)?)
        .apply_json(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected caseExact noTarget error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::NoTarget));
    assert_eq!(user, original);
    Ok(())
}

#[test]
fn schema_aware_filtered_primary_replace_clears_existing_primary(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com",
        "emails": [
            {"value": "old@example.com", "type": "home", "primary": true},
            {"value": "new@example.com", "type": "work"}
        ]
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "path": "emails[type eq \"work\"].primary",
                "value": true
            }
        ]
    }))?;

    PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut user, patch)?;

    assert_eq!(user["emails"][0]["primary"], false);
    assert_eq!(user["emails"][1]["primary"], true);
    Ok(())
}

#[test]
fn schema_aware_patch_rejects_immutable_extension_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:billing:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_extension(
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("customerId", AttributeType::String)
                    .mutability(Mutability::Immutable)
                    .build(),
            )
            .build()?,
    )?;

    let mut user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User", urn],
        "userName": "sebas@example.com",
        urn: {"customerId": "cus_old"}
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "path": format!("{urn}:customerId"),
                "value": "cus_new"
            }
        ]
    }))?;

    let result = PatchApplier::new()
        .schema_registry(registry)
        .apply_json(&mut user, patch);

    assert!(result.is_err());
    assert_eq!(user[urn]["customerId"], "cus_old");
    Ok(())
}

#[test]
fn schema_aware_patch_rolls_back_invalid_result() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "active": true
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "active", "value": "not-a-boolean"}
        ]
    }))?;

    let result = PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut user, patch);

    assert!(result.is_err());
    assert_eq!(user["active"], true);
    Ok(())
}

#[test]
fn multi_operation_patch_rolls_back_prior_success_when_later_operation_fails(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "sebas@example.com",
        "displayName": "Original",
        "meta": {
            "resourceType": "User",
            "created": "2024-01-01T00:00:00Z"
        }
    });
    let original = user.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "displayName", "value": "Changed"},
            {"op": "replace", "path": "meta.created", "value": "2024-02-01T00:00:00Z"}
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
fn schema_aware_patch_rejects_unknown_resource_schema_entries(
) -> Result<(), Box<dyn std::error::Error>> {
    let missing = "urn:example:params:scim:schemas:extension:missing:2.0:User";
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA, missing],
        "userName": "old@example.com"
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "userName", "value": "new@example.com"}
        ]
    }))?;

    let error = PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected unknown schema error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert_eq!(user["userName"], "old@example.com");
    Ok(())
}

#[test]
fn applies_rfc_add_member_operation() -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:Group"],
        "displayName": "Tour Guides",
        "members": [
            {
                "display": "Existing Member",
                "$ref": "https://example.com/v2/Users/existing",
                "value": "existing"
            }
        ]
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
        "Operations": [
            {
                "op": "add",
                "path": "members",
                "value": [
                    {
                        "display": "Babs Jensen",
                        "$ref": "https://example.com/v2/Users/2819c223-7f76-453a-919d-413861904646",
                        "value": "2819c223-7f76-453a-919d-413861904646"
                    }
                ]
            }
        ]
    }))?;

    PatchApplier::new().apply_json(&mut group, patch)?;

    assert_eq!(group["members"].as_array().map(Vec::len), Some(2));
    assert_eq!(
        group["members"][1]["value"],
        "2819c223-7f76-453a-919d-413861904646"
    );
    Ok(())
}

#[test]
fn applies_add_without_path_as_object_merge() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com"
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "add",
                "value": {
                    "emails": [
                        {
                            "value": "babs@jensen.org",
                            "type": "home"
                        }
                    ],
                    "nickName": "Babs"
                }
            }
        ]
    }))?;

    PatchApplier::new().apply_json(&mut user, patch)?;

    assert_eq!(user["emails"][0]["value"], "babs@jensen.org");
    assert_eq!(user["nickName"], "Babs");
    Ok(())
}

#[test]
fn applies_filtered_member_remove() -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "members": [
            {"value": "2819c223-7f76-453a-919d-413861904646", "display": "Babs Jensen"},
            {"value": "08e1d05d-121c-4561-8b96-473d93df9210", "display": "James Smith"}
        ]
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "remove",
                "path": "members[value eq \"2819c223-7f76-453a-919d-413861904646\"]"
            }
        ]
    }))?;

    PatchApplier::new().apply_json(&mut group, patch)?;

    assert_eq!(group["members"].as_array().map(Vec::len), Some(1));
    assert_eq!(
        group["members"][0]["value"],
        "08e1d05d-121c-4561-8b96-473d93df9210"
    );
    Ok(())
}

#[test]
fn applies_whole_attribute_remove() -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "displayName": "Tour Guides",
        "members": [{"value": "usr_123"}]
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "remove", "path": "members"}
        ]
    }))?;

    PatchApplier::new().apply_json(&mut group, patch)?;

    assert!(group.get("members").is_none());
    Ok(())
}

#[test]
fn applies_filtered_remove_with_compound_filter() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "emails": [
            {"type": "work", "value": "bjensen@example.com"},
            {"type": "home", "value": "babs@jensen.org"}
        ]
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "remove",
                "path": "emails[type eq \"work\" and value ew \"example.com\"]"
            }
        ]
    }))?;

    PatchApplier::new().apply_json(&mut user, patch)?;

    assert_eq!(user["emails"].as_array().map(Vec::len), Some(1));
    assert_eq!(user["emails"][0]["type"], "home");
    Ok(())
}

#[test]
fn applies_remove_then_add_sequence() -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "members": [{"value": "old"}]
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "remove", "path": "members"},
            {
                "op": "add",
                "path": "members",
                "value": [
                    {"display": "Babs Jensen", "value": "2819c223-7f76-453a-919d-413861904646"},
                    {"display": "James Smith", "value": "08e1d05d-121c-4561-8b96-473d93df9210"}
                ]
            }
        ]
    }))?;

    PatchApplier::new().apply_json(&mut group, patch)?;

    assert_eq!(group["members"].as_array().map(Vec::len), Some(2));
    assert_eq!(group["members"][0]["display"], "Babs Jensen");
    Ok(())
}

#[test]
fn applies_whole_attribute_replace() -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "members": [{"value": "old"}]
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "path": "members",
                "value": [
                    {"display": "Babs Jensen", "value": "2819c223-7f76-453a-919d-413861904646"},
                    {"display": "James Smith", "value": "08e1d05d-121c-4561-8b96-473d93df9210"}
                ]
            }
        ]
    }))?;

    PatchApplier::new().apply_json(&mut group, patch)?;

    assert_eq!(group["members"].as_array().map(Vec::len), Some(2));
    assert_eq!(group["members"][1]["display"], "James Smith");
    Ok(())
}

#[test]
fn applies_filtered_complex_value_replace() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "addresses": [
            {"type": "home", "streetAddress": "100 Universal City Plaza"},
            {"type": "work", "streetAddress": "old", "locality": "Old City"}
        ]
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "path": "addresses[type eq \"work\"]",
                "value": {
                    "type": "work",
                    "streetAddress": "911 Universal City Plaza",
                    "locality": "Hollywood",
                    "region": "CA",
                    "postalCode": "91608",
                    "country": "US",
                    "formatted": "911 Universal City Plaza\nHollywood, CA 91608 US",
                    "primary": true
                }
            }
        ]
    }))?;

    PatchApplier::new().apply_json(&mut user, patch)?;

    assert_eq!(
        user["addresses"][1]["streetAddress"],
        "911 Universal City Plaza"
    );
    assert_eq!(user["addresses"][1]["primary"], true);
    Ok(())
}

#[test]
fn applies_filtered_sub_attribute_replace() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "addresses": [
            {"type": "home", "streetAddress": "100 Universal City Plaza"},
            {"type": "work", "streetAddress": "old"}
        ]
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "path": "addresses[type eq \"work\"].streetAddress",
                "value": "1010 Broadway Ave"
            }
        ]
    }))?;

    PatchApplier::new().apply_json(&mut user, patch)?;

    assert_eq!(user["addresses"][1]["streetAddress"], "1010 Broadway Ave");
    Ok(())
}

#[test]
fn applies_replace_without_path_as_object_merge() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com",
        "emails": [{"value": "old@example.com", "type": "work"}]
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "value": {
                    "emails": [
                        {
                            "value": "bjensen@example.com",
                            "type": "work",
                            "primary": true
                        },
                        {
                            "value": "babs@jensen.org",
                            "type": "home"
                        }
                    ],
                    "nickName": "Babs"
                }
            }
        ]
    }))?;

    PatchApplier::new().apply_json(&mut user, patch)?;

    assert_eq!(user["emails"].as_array().map(Vec::len), Some(2));
    assert_eq!(user["emails"][0]["primary"], true);
    assert_eq!(user["nickName"], "Babs");
    Ok(())
}

#[test]
fn rejects_pathless_patch_of_read_only_groups() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com"
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "value": {
                    "groups": [{"value": "grp_123"}]
                }
            }
        ]
    }))?;

    let result = PatchApplier::new().apply_json(&mut user, patch);

    assert!(result.is_err());
    assert!(user.get("groups").is_none());
    Ok(())
}

#[test]
fn schema_aware_pathless_patch_rejects_immutable_extension_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:billing:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_extension(
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("customerId", AttributeType::String)
                    .mutability(Mutability::Immutable)
                    .build(),
            )
            .build()?,
    )?;

    let mut user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User", urn],
        "userName": "bjensen@example.com",
        urn: {
            "customerId": "cus_old"
        }
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "value": {
                    urn: {
                        "customerId": "cus_new"
                    }
                }
            }
        ]
    }))?;

    let result = PatchApplier::new()
        .schema_registry(registry)
        .apply_json(&mut user, patch);

    assert!(result.is_err());
    assert_eq!(user[urn]["customerId"], "cus_old");
    Ok(())
}
