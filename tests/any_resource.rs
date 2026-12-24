use scimera::v2::{
    decode_unvalidated,
    error::{JsonBoundary, JsonError, JsonOperation, ResourceError},
    AnyResource, ListResponse, ResourceKind, ScimError, ScimStatus, ScimType, CORE_GROUP_SCHEMA,
    CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA, RESOURCE_TYPE_SCHEMA, SCHEMA_SCHEMA,
};
use serde_json::json;

#[test]
fn dispatches_user_and_group_by_schema_urn() -> Result<(), Box<dyn std::error::Error>> {
    let user: AnyResource = serde_json::from_value(json!({
        "schemas": [CORE_USER_SCHEMA],
        "id": "u-1",
        "userName": "alice@example.com"
    }))?;
    let group: AnyResource = serde_json::from_value(json!({
        "schemas": [CORE_GROUP_SCHEMA],
        "id": "g-1",
        "displayName": "Admins"
    }))?;

    assert_eq!(user.kind(), ResourceKind::User);
    assert_eq!(group.kind(), ResourceKind::Group);

    let AnyResource::User(user) = user else {
        return Err(std::io::Error::other("expected User").into());
    };
    assert_eq!(user.user_name(), Some("alice@example.com"));

    let AnyResource::Group(group) = group else {
        return Err(std::io::Error::other("expected Group").into());
    };
    assert_eq!(group.display_name(), Some("Admins"));
    Ok(())
}

#[test]
fn dispatches_user_with_enterprise_extension_by_core_user_schema(
) -> Result<(), Box<dyn std::error::Error>> {
    let resource: AnyResource = serde_json::from_value(json!({
        "schemas": [CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA],
        "id": "u-1",
        "userName": "bob@example.com",
        ENTERPRISE_USER_SCHEMA: {
            "department": "Engineering"
        }
    }))?;

    assert_eq!(resource.kind(), ResourceKind::User);
    Ok(())
}

#[test]
fn user_resource_serialization_omits_write_only_password() -> Result<(), Box<dyn std::error::Error>>
{
    let resource: AnyResource = serde_json::from_value(json!({
        "schemas": [CORE_USER_SCHEMA],
        "id": "u-1",
        "userName": "alice@example.com",
        "password": "secret"
    }))?;

    let value = resource.to_json_value()?;
    assert_eq!(value["userName"], "alice@example.com");
    assert!(value.get("password").is_none());
    Ok(())
}

#[test]
fn dispatches_discovery_resources_without_schemas() -> Result<(), Box<dyn std::error::Error>> {
    let schema: AnyResource = serde_json::from_value(json!({
        "id": CORE_USER_SCHEMA,
        "name": "User",
        "description": "SCIM User schema",
        "attributes": []
    }))?;
    let resource_type: AnyResource = serde_json::from_value(json!({
        "id": "User",
        "name": "User",
        "endpoint": "/Users",
        "schema": CORE_USER_SCHEMA
    }))?;

    assert_eq!(schema.kind(), ResourceKind::Schema);
    assert_eq!(resource_type.kind(), ResourceKind::ResourceType);
    assert_eq!(serde_json::to_value(schema)?["schemas"][0], SCHEMA_SCHEMA);
    assert_eq!(
        serde_json::to_value(resource_type)?["schemas"][0],
        RESOURCE_TYPE_SCHEMA
    );
    Ok(())
}

#[test]
fn list_response_deserializes_heterogeneous_resources() -> Result<(), Box<dyn std::error::Error>> {
    let response: ListResponse<AnyResource> = serde_json::from_value(json!({
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:ListResponse"],
        "totalResults": 2,
        "startIndex": 1,
        "itemsPerPage": 2,
        "Resources": [
            {
                "schemas": [CORE_USER_SCHEMA],
                "id": "u-1",
                "userName": "alice@example.com"
            },
            {
                "schemas": [CORE_GROUP_SCHEMA],
                "id": "g-1",
                "displayName": "Admins"
            }
        ]
    }))?;

    response.validate()?;
    assert_eq!(response.resources[0].kind(), ResourceKind::User);
    assert_eq!(response.resources[1].kind(), ResourceKind::Group);
    Ok(())
}

#[test]
fn rejects_ambiguous_or_missing_resource_discriminators() -> Result<(), Box<dyn std::error::Error>>
{
    let ambiguous = AnyResource::try_from(json!({
        "schemas": [CORE_USER_SCHEMA, CORE_GROUP_SCHEMA],
        "userName": "mallory@example.com",
        "displayName": "Mallory"
    }))
    .err()
    .ok_or_else(|| std::io::Error::other("expected ambiguous schemas error"))?;
    assert!(matches!(
        ambiguous,
        ScimError::Resource(ResourceError::Dispatch { .. })
    ));

    let unknown = AnyResource::try_from(json!({
        "schemas": ["urn:evil:fake"],
        "userName": "eve@example.com"
    }))
    .err()
    .ok_or_else(|| std::io::Error::other("expected unknown schema error"))?;
    assert!(matches!(
        unknown,
        ScimError::Resource(ResourceError::Dispatch { .. })
    ));

    let missing = AnyResource::try_from(json!({
        "id": "x-1",
        "externalId": "ext-1"
    }))
    .err()
    .ok_or_else(|| std::io::Error::other("expected missing discriminator error"))?;
    assert!(matches!(
        missing,
        ScimError::Resource(ResourceError::Dispatch { .. })
    ));
    Ok(())
}

#[test]
fn rejects_enterprise_extension_without_user_schema() -> Result<(), Box<dyn std::error::Error>> {
    let error = AnyResource::try_from(json!({
        "schemas": [ENTERPRISE_USER_SCHEMA],
        "userName": "carol@example.com"
    }))
    .err()
    .ok_or_else(|| std::io::Error::other("expected extension-only schemas error"))?;

    assert!(matches!(
        error,
        ScimError::Resource(ResourceError::Dispatch { .. })
    ));
    Ok(())
}

#[test]
fn canonical_json_helper_preserves_decode_category_and_redacts_detail(
) -> Result<(), Box<dyn std::error::Error>> {
    let input =
        r#"{"schemas":["urn:ietf:params:scim:schemas:core:2.0:User"],"userName":"sentinel-secret"#;
    let error = decode_unvalidated::<AnyResource>(input)
        .err()
        .ok_or_else(|| std::io::Error::other("expected malformed JSON"))?;

    let ScimError::Json(reason) = &error else {
        return Err(std::io::Error::other("expected typed JSON decode error").into());
    };
    assert_eq!(reason.operation(), JsonOperation::Decode);
    assert_eq!(reason.boundary(), JsonBoundary::Request);
    assert_eq!(reason.target(), "AnyResource");
    let JsonError::Decode { source, .. } = reason else {
        return Err(std::io::Error::other("expected typed JSON decode source").into());
    };
    assert_eq!(error.status(), ScimStatus::BAD_REQUEST);
    assert_eq!(error.scim_type(), Some(ScimType::InvalidSyntax));
    assert_eq!(error.public_detail(), "The request document is malformed.");
    assert!(!error
        .to_error_response()
        .detail
        .as_deref()
        .unwrap_or_default()
        .contains("sentinel-secret"));
    assert_eq!(source.category(), serde_json::error::Category::Eof);
    Ok(())
}

#[test]
fn canonical_value_helper_preserves_semantic_dispatch_reason(
) -> Result<(), Box<dyn std::error::Error>> {
    let error = AnyResource::try_from(json!({
        "schemas": ["urn:example:unknown"],
        "userName": "sentinel-secret"
    }))
    .err()
    .ok_or_else(|| std::io::Error::other("expected resource dispatch error"))?;

    assert!(matches!(
        error,
        ScimError::Resource(ResourceError::Dispatch { .. })
    ));
    assert_eq!(error.status(), ScimStatus::BAD_REQUEST);
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(!error
        .to_error_response()
        .detail
        .as_deref()
        .unwrap_or_default()
        .contains("sentinel-secret"));
    Ok(())
}
