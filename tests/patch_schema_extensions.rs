mod patch_support;

use patch_support::registry_with_license_extension;
use scimera::v2::{
    error::{OperationKind, PatchError, PatchOperationKind},
    schema::{Mutability, SchemaAttribute},
    AttributeType, PatchApplier, PatchRequest, Schema, SchemaRegistry, ScimError, ScimStatus,
    ScimType, CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA,
};
use serde_json::json;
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
fn schema_aware_path_adds_missing_extension_schema_urn() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "bjensen@example.com"
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "add",
                "path": format!("{ENTERPRISE_USER_SCHEMA}:department"),
                "value": "Engineering"
            }
        ]
    }))?;

    PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut user, patch)?;

    assert_eq!(user[ENTERPRISE_USER_SCHEMA]["department"], "Engineering");
    assert_eq!(
        user["schemas"].as_array().and_then(|schemas| {
            schemas
                .iter()
                .find(|schema| schema.as_str() == Some(ENTERPRISE_USER_SCHEMA))
        }),
        Some(&json!(ENTERPRISE_USER_SCHEMA))
    );
    Ok(())
}

#[test]
fn schema_aware_pathless_adds_missing_extension_schema_urn(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:license:2.0:User";
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "bjensen@example.com"
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "add",
                "value": {
                    urn: {
                        "status": "active"
                    }
                }
            }
        ]
    }))?;

    PatchApplier::new()
        .schema_registry(registry_with_license_extension(urn)?)
        .apply_json(&mut user, patch)?;

    assert_eq!(user[urn]["status"], "active");
    assert_eq!(
        user["schemas"]
            .as_array()
            .and_then(|schemas| { schemas.iter().find(|schema| schema.as_str() == Some(urn)) }),
        Some(&json!(urn))
    );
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
    let ScimError::Patch(PatchError::Mutability { context, source }) = &error else {
        return Err(std::io::Error::other("expected indexed mutability error").into());
    };
    assert_eq!(context.index, 1);
    assert_eq!(
        context.operation,
        OperationKind::Patch(PatchOperationKind::Replace)
    );
    assert_eq!(source.scim_type(), Some(ScimType::Mutability));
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

    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(error.scim_type(), None);
    assert!(matches!(
        error,
        ScimError::Patch(PatchError::ExistingTarget { .. })
    ));
    assert_eq!(user["userName"], "old@example.com");
    Ok(())
}
