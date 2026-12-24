use scimera::v2::{
    error::{OperationKind, PatchError, PatchOperationKind},
    PatchApplier, PatchRequest, Projection, SchemaRegistry, ScimError, ScimStatus, ScimType,
    CORE_GROUP_SCHEMA, CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA,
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

    PatchApplier::schema_free().apply_json(&mut user, patch)?;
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

    let result = PatchApplier::schema_free().apply_json(&mut user, patch);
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

    let error = PatchApplier::schema_free()
        .apply_json(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected noTarget error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::NoTarget));
    let ScimError::Patch(PatchError::NoTarget { context }) = &error else {
        return Err(std::io::Error::other("expected indexed noTarget error").into());
    };
    assert_eq!(context.index, 0);
    assert_eq!(
        context.operation,
        OperationKind::Patch(PatchOperationKind::Remove)
    );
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

    let error = PatchApplier::schema_free()
        .apply_json(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected noTarget error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::NoTarget));
    let ScimError::Patch(PatchError::NoTarget { context }) = &error else {
        return Err(std::io::Error::other("expected indexed filtered noTarget error").into());
    };
    assert_eq!(context.index, 0);
    assert_eq!(context.path.as_deref(), Some("emails.value"));
    assert_eq!(user, original);
    Ok(())
}

#[test]
fn filtered_path_on_non_array_is_an_existing_target_fault() -> Result<(), Box<dyn std::error::Error>>
{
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

    let error = PatchApplier::schema_free()
        .apply_json(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected existing target error"))?;

    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(error.scim_type(), None);
    assert!(matches!(
        error,
        ScimError::Patch(PatchError::ExistingTarget { .. })
    ));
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
fn default_patch_rejects_schema_protected_group_member_value(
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
        .apply_json(&mut group, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected default mutability error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::Mutability));
    assert_eq!(group, original);
    Ok(())
}

#[test]
fn schema_aware_filtered_group_member_parent_replace_rejects_immutable_descendant(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "schemas": [CORE_GROUP_SCHEMA],
        "displayName": "Admins",
        "members": [
            {"value": "s3cret-sentinel", "type": "User", "display": "Old User"}
        ]
    });
    let original = group.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "path": "members[value eq \"s3cret-sentinel\"]",
                "value": {"value": "new", "type": "User", "display": "New User"}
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
    for output in [
        format!("{error:?}"),
        format!("{error:#?}"),
        error.to_string(),
    ] {
        assert!(!output.contains("s3cret-sentinel"), "{output}");
    }
    assert!(format!("{error:?}").contains("members.value"), "{error:?}");
    Ok(())
}

#[test]
fn schema_aware_group_members_replace_rejects_immutable_descendant_change(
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
            {
                "op": "replace",
                "path": "members",
                "value": [{"value": "new", "type": "User", "display": "New User"}]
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
fn schema_aware_group_members_add_allows_new_immutable_descendants(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "schemas": [CORE_GROUP_SCHEMA],
        "displayName": "Admins",
        "members": [
            {"value": "old", "type": "User", "display": "Old User"}
        ]
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "add",
                "path": "members",
                "value": {"value": "new", "type": "User", "display": "New User"}
            }
        ]
    }))?;

    PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut group, patch)?;

    assert_eq!(group["members"][0]["value"], "old");
    assert_eq!(group["members"][1]["value"], "new");
    assert_eq!(group["members"][1]["display"], "New User");
    Ok(())
}

#[test]
fn schema_aware_filtered_group_member_parent_add_allows_mutable_descendant_merge(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "schemas": [CORE_GROUP_SCHEMA],
        "displayName": "Admins",
        "members": [
            {"value": "old", "type": "User", "display": "Old User"}
        ]
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "add",
                "path": "members[value eq \"old\"]",
                "value": {"display": "New User"}
            }
        ]
    }))?;

    PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut group, patch)?;

    assert_eq!(group["members"][0]["value"], "old");
    assert_eq!(group["members"][0]["type"], "User");
    assert_eq!(group["members"][0]["display"], "New User");
    Ok(())
}

#[test]
fn schema_aware_enterprise_manager_replace_rejects_read_only_descendant(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA],
        "userName": "bjensen@example.com",
        ENTERPRISE_USER_SCHEMA: {
            "manager": {
                "value": "manager-1",
                "$ref": "/Users/manager-1",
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
                    "$ref": "/Users/manager-1",
                    "displayName": "Attacker Controlled"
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
fn schema_free_applier_omits_schema_registry() {
    assert!(PatchApplier::new().registry().is_some());
    assert!(PatchApplier::schema_free().registry().is_none());
}

#[test]
fn rejects_read_only_groups_patch_path() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({"groups": [{"value": "grp_123"}]});
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "remove", "path": "groups"}
        ]
    }))?;

    let result = PatchApplier::schema_free().apply_json(&mut user, patch);
    assert!(result.is_err());
    Ok(())
}

#[test]
fn schema_free_patch_rejects_schema_qualified_protected_paths(
) -> Result<(), Box<dyn std::error::Error>> {
    for (path, value) in [
        (format!("{CORE_USER_SCHEMA}:id"), json!("usr_456")),
        (
            format!("{CORE_USER_SCHEMA}:meta.version"),
            json!("W/\"new\""),
        ),
        (
            format!("{CORE_USER_SCHEMA}:schemas"),
            json!([CORE_USER_SCHEMA]),
        ),
        (format!("{CORE_USER_SCHEMA}:groups"), json!([])),
    ] {
        let mut user = json!({
            "schemas": [CORE_USER_SCHEMA],
            "id": "usr_123",
            "meta": {"version": "W/\"old\""},
            "groups": [{"value": "grp_123"}]
        });
        let original = user.clone();
        let patch: PatchRequest = serde_json::from_value(json!({
            "Operations": [
                {"op": "replace", "path": path, "value": value}
            ]
        }))?;

        let error = PatchApplier::schema_free()
            .apply_json(&mut user, patch)
            .err()
            .ok_or_else(|| std::io::Error::other("expected protected path mutability error"))?;

        assert_eq!(error.scim_type(), Some(ScimType::Mutability));
        assert_eq!(user, original);
    }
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
fn patch_path_allows_closing_bracket_inside_filter_string() -> Result<(), Box<dyn std::error::Error>>
{
    let path = scimera::v2::PatchPath::parse(r#"emails[value eq "a]b"].type"#)?;

    assert_eq!(path.to_string(), r#"emails[value eq "a]b"].type"#);
    Ok(())
}

#[test]
fn patch_path_rejects_nested_value_path_filter() -> Result<(), Box<dyn std::error::Error>> {
    let error = scimera::v2::PatchPath::parse(r#"emails[value[type eq "work"]].value"#)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid nested value filter"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    Ok(())
}

#[test]
fn patch_path_rejects_schema_qualified_value_filter() -> Result<(), Box<dyn std::error::Error>> {
    let error = scimera::v2::PatchPath::parse(&format!(
        r#"emails[{CORE_USER_SCHEMA}:userName eq "bjensen"].value"#
    ))
    .err()
    .ok_or_else(|| std::io::Error::other("expected invalid schema-qualified value filter"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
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
fn schema_aware_core_schema_qualified_patch_path_does_not_create_shadow_attributes(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "bjensen@example.com"
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "path": format!("{CORE_USER_SCHEMA}:password"),
                "value": "secret"
            },
            {
                "op": "replace",
                "path": format!("{CORE_USER_SCHEMA}:displayName"),
                "value": "Barbara Jensen"
            }
        ]
    }))?;

    PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut user, patch)?;

    assert_eq!(user["password"], "secret");
    assert_eq!(user["displayName"], "Barbara Jensen");
    assert!(user.get(CORE_USER_SCHEMA).is_none());

    let projected = Projection::from_query(None, None)?.apply_json(&user)?;

    assert!(projected.get("password").is_none());
    assert_eq!(projected["displayName"], "Barbara Jensen");
    assert!(projected.get(CORE_USER_SCHEMA).is_none());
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

    PatchApplier::schema_free().apply_json(&mut user, patch)?;

    assert_eq!(user["localOnly"], "shadow");
    Ok(())
}

#[test]
fn patch_applier_applies_schema_valid_result() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "bjensen@example.com",
        "active": true
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "active", "value": false}
        ]
    }))?;

    PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut user, patch)?;

    assert_eq!(user["active"], false);
    Ok(())
}

#[test]
fn patch_applier_rejects_schema_invalid_result_and_rolls_back(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "bjensen@example.com",
        "active": true
    });
    let original = user.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "active", "value": "not-a-boolean"}
        ]
    }))?;

    let error = PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected schema validation error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    let ScimError::Patch(PatchError::ResultValidation { source }) = &error else {
        return Err(std::io::Error::other("expected final PATCH result validation error").into());
    };
    assert_eq!(source.scim_type(), Some(ScimType::InvalidValue));
    assert_eq!(user, original);
    Ok(())
}
