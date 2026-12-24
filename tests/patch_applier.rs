use scimera::v2::{
    error::{OperationKind, OperationPhase, PatchError, PatchOperationKind},
    PatchPath, Scim, ScimError, ScimLimits, ScimType, PATCH_OP_SCHEMA,
};
use serde_json::json;

#[test]
fn patch_request_validation_accepts_valid_message() -> Result<(), Box<dyn std::error::Error>> {
    Scim::default().patch(
        json!({
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
            "Operations": [
                {"op": "replace", "path": "userName", "value": "new@example.com"}
            ]
        })
        .to_string(),
    )?;
    Ok(())
}

#[test]
fn patch_request_validation_rejects_wrong_schema_and_bad_operation_shape(
) -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let missing_schema = json!({
        "Operations": [
            {"op": "replace", "path": "userName", "value": "new@example.com"}
        ]
    })
    .to_string();
    let error = scim
        .patch(&missing_schema)
        .err()
        .ok_or_else(|| std::io::Error::other("expected missing schema error"))?;
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));

    let wrong_schema = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "Operations": [
            {"op": "replace", "path": "userName", "value": "new@example.com"}
        ]
    })
    .to_string();
    let error = scim
        .patch(&wrong_schema)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid schema error"))?;
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));

    let extra_schema = json!({
        "schemas": [PATCH_OP_SCHEMA, "urn:example:extra"],
        "Operations": [
            {"op": "replace", "path": "userName", "value": "new@example.com"}
        ]
    })
    .to_string();
    let error = scim
        .patch(&extra_schema)
        .err()
        .ok_or_else(|| std::io::Error::other("expected extra schema error"))?;
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));

    let pathless_scalar_add = json!({
        "schemas": [PATCH_OP_SCHEMA],
        "Operations": [
            {"op": "add", "value": "not-an-object"}
        ]
    })
    .to_string();
    assert_eq!(
        scim.patch(&pathless_scalar_add)
            .err()
            .ok_or_else(|| std::io::Error::other("expected invalid value error"))?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let pathless_remove = json!({
        "schemas": [PATCH_OP_SCHEMA],
        "Operations": [
            {"op": "remove"}
        ]
    })
    .to_string();
    assert_eq!(
        scim.patch(&pathless_remove)
            .err()
            .ok_or_else(|| std::io::Error::other("expected invalid path error"))?
            .scim_type(),
        Some(ScimType::InvalidPath)
    );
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
    let patch = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "Operations": [
            {"op": "replace", "path": "userName", "value": "new@example.com"}
        ]
    })
    .to_string();

    let error = Scim::default()
        .patch(&patch)
        .and_then(|patch| patch.apply(&mut user))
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
    let patch = json!({
        "schemas": [PATCH_OP_SCHEMA],
        "Operations": []
    })
    .to_string();

    let error = Scim::default()
        .patch(&patch)
        .and_then(|patch| patch.apply(&mut user))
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
    let patch = json!({
        "schemas": [PATCH_OP_SCHEMA],
        "Operations": [
            {"op": "replace", "path": "userName", "value": "new@example.com"},
            {"op": "replace", "path": "displayName", "value": "New User"}
        ]
    })
    .to_string();
    let scim = Scim::default().with_limits(ScimLimits {
        max_patch_operations: 1,
        ..ScimLimits::default()
    });

    let error = scim
        .patch(&patch)
        .and_then(|patch| patch.apply(&mut user))
        .err()
        .ok_or_else(|| std::io::Error::other("expected operation limit error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::TooMany));
    assert_eq!(user, original);
    Ok(())
}

#[test]
fn canonical_patch_json_helpers_preserve_filter_error_context_and_redact_input(
) -> Result<(), Box<dyn std::error::Error>> {
    let path = "emails[type eq \"raw-filter-sentinel\" and]";
    let direct = path
        .parse::<PatchPath>()
        .err()
        .ok_or_else(|| std::io::Error::other("expected direct filter error"))?;
    assert_eq!(direct.scim_type(), Some(ScimType::InvalidFilter));

    let document = json!({
        "Operations": [
            {"op": "replace", "path": path, "value": "new@example.com"}
        ]
    });
    let error = Scim::default()
        .patch(document.to_string())
        .err()
        .ok_or_else(|| std::io::Error::other("expected filter error"))?;
    assert_eq!(error.scim_type(), direct.scim_type());
    let ScimError::Patch(PatchError::Filter { context, source }) = &error else {
        return Err(std::io::Error::other("expected indexed PATCH filter error").into());
    };
    assert_eq!(context.index, 0);
    assert_eq!(
        context.operation,
        OperationKind::Patch(PatchOperationKind::Replace)
    );
    assert_eq!(context.phase, OperationPhase::FilterEvaluation);
    assert_eq!(source.scim_type(), Some(ScimType::InvalidFilter));
    assert!(!serde_json::to_string(&error.to_error_response())?.contains("raw-filter-sentinel"));
    Ok(())
}

#[test]
fn canonical_patch_json_helpers_preserve_path_error_context(
) -> Result<(), Box<dyn std::error::Error>> {
    let path = "emails[type eq \"work\"]trailing";
    let direct = path
        .parse::<PatchPath>()
        .err()
        .ok_or_else(|| std::io::Error::other("expected direct path error"))?;
    let document = json!({
        "Operations": [
            {"op": "remove", "path": path}
        ]
    });
    let error = Scim::default()
        .patch(document.to_string())
        .err()
        .ok_or_else(|| std::io::Error::other("expected path error"))?;
    assert_eq!(error.scim_type(), direct.scim_type());
    let ScimError::Patch(PatchError::Path { context, source }) = &error else {
        return Err(std::io::Error::other("expected indexed PATCH path error").into());
    };
    assert_eq!(context.index, 0);
    assert_eq!(
        context.operation,
        OperationKind::Patch(PatchOperationKind::Remove)
    );
    assert_eq!(context.phase, OperationPhase::PathResolution);
    assert_eq!(source.scim_type(), Some(ScimType::InvalidPath));
    Ok(())
}

#[test]
fn patch_json_syntax_and_indexed_operation_validation_keep_distinct_causes(
) -> Result<(), Box<dyn std::error::Error>> {
    let syntax = Scim::default()
        .patch("{malformed-patch-sentinel")
        .err()
        .ok_or_else(|| std::io::Error::other("expected PATCH syntax error"))?;
    assert_eq!(syntax.scim_type(), Some(ScimType::InvalidSyntax));
    assert!(matches!(
        syntax,
        ScimError::Patch(PatchError::RequestShape { .. })
    ));

    let request = json!({
        "schemas": [PATCH_OP_SCHEMA],
        "Operations": [
            {"op": "replace", "path": "displayName", "value": "Changed"},
            {"op": "add", "path": "nickName"}
        ]
    })
    .to_string();
    let error = Scim::default()
        .patch(&request)
        .err()
        .ok_or_else(|| std::io::Error::other("expected operation validation error"))?;
    let ScimError::Patch(PatchError::OperationValidation { context, source }) = &error else {
        return Err(std::io::Error::other("expected indexed operation validation error").into());
    };
    assert_eq!(context.index, 1);
    assert_eq!(
        context.operation,
        OperationKind::Patch(PatchOperationKind::Add)
    );
    assert_eq!(context.phase, OperationPhase::RequestValidation);
    assert_eq!(source.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}
