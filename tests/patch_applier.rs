use scim_rs::v2::{PatchApplier, PatchRequest, ScimLimits, ScimType, PATCH_OP_SCHEMA};
use serde_json::json;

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
    let missing_schema: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "userName", "value": "new@example.com"}
        ]
    }))?;
    let error = missing_schema
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected missing schema error"))?;
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));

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
        "schemas": [PATCH_OP_SCHEMA],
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
        "schemas": [PATCH_OP_SCHEMA],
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
        "schemas": [PATCH_OP_SCHEMA],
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
fn apply_validated_json_rejects_wrong_message_schema_without_mutating_target(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "old@example.com"
    });
    let original = user.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "Operations": [
            {"op": "replace", "path": "userName", "value": "new@example.com"}
        ]
    }))?;

    let error = PatchApplier::new()
        .apply_validated_json(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid schema error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert_eq!(user, original);
    Ok(())
}

#[test]
fn apply_validated_json_rejects_empty_operations_without_mutating_target(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "old@example.com"
    });
    let original = user.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "schemas": [PATCH_OP_SCHEMA],
        "Operations": []
    }))?;

    let error = PatchApplier::new()
        .apply_validated_json(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected empty Operations error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert_eq!(user, original);
    Ok(())
}

#[test]
fn apply_validated_json_uses_configured_patch_operation_limit(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "old@example.com"
    });
    let original = user.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "schemas": [PATCH_OP_SCHEMA],
        "Operations": [
            {"op": "replace", "path": "userName", "value": "new@example.com"},
            {"op": "replace", "path": "displayName", "value": "New User"}
        ]
    }))?;
    let applier = PatchApplier::new().limits(ScimLimits {
        max_patch_operations: 1,
        ..ScimLimits::default()
    });

    let error = applier
        .apply_validated_json(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected operation limit error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::TooMany));
    assert_eq!(user, original);
    Ok(())
}

#[test]
fn direct_apply_json_remains_tolerant_of_omitted_schemas() -> Result<(), Box<dyn std::error::Error>>
{
    let mut user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "old@example.com"
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {"op": "replace", "path": "userName", "value": "new@example.com"}
        ]
    }))?;

    PatchApplier::new().apply_json(&mut user, patch)?;

    assert_eq!(user["userName"], "new@example.com");
    Ok(())
}
