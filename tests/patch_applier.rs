use scim_rs::v2::{PatchRequest, ScimLimits, ScimType, PATCH_OP_SCHEMA};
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
