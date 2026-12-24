use scimera::v2::{
    ErrorResponse, Filter, Group, PatchPath, Projection, Scim, ScimError, ScimPath, ScimStatus,
    ScimType, User, ENTERPRISE_USER_SCHEMA, PATCH_OP_SCHEMA,
};

/// Compile check: every public item at its one path. The crate root exports
/// only `v2`.
#[allow(unused_imports)]
mod public_paths {
    use scimera::v2::{
        canonical_email_identity, decode_unvalidated, is_usable_email_address, Address,
        AnyResource, AttributeType, AuthenticationScheme, Bulk, BulkConfig, BulkFailure,
        BulkMethod, BulkOperation, BulkOperationResponse, BulkRequest, BulkResponse, BulkStep,
        BulkSuccess, CompareOp, CompatibilityProfile, Document, ETag, ETagStrength, Email,
        EnterpriseUser, EnterpriseUserBuilder, Entitlement, ErrorResponse, ExternalId, Filter,
        FilterConfig, Group, GroupBuilder, GroupMembership, Im, InvalidFilter, ListResponse,
        LogicalOperands, Manager, MappedQueryFilter, Member, Meta, Mutability, Name, PageCursors,
        Pagination, PaginationConfig, PaginationMethod, Paging, Patch, PatchOp, PatchOperation,
        PatchPath, PatchRequest, PhoneNumber, Photo, Projection, Query, QueryFieldMapping,
        Resource, ResourceKind, ResourceOperation, ResourceType, ResourceTypeExtension, Returned,
        Role, Schema, SchemaAttribute, SchemaAttributeBuilder, SchemaBuilder, SchemaRegistry, Scim,
        ScimDateTime, ScimError, ScimId, ScimLimits, ScimPath, ScimStatus, ScimType, ScimValue,
        SearchRequest, SecurityEventsAsyncRequest, SecurityEventsConfig, ServiceProviderConfig,
        ServiceProviderConfigBuilder, SortOrder, SortSpec, Supported, TolerantQuery, Uniqueness,
        User, UserBuilder, X509Certificate, BULK_REQUEST_SCHEMA, BULK_RESPONSE_SCHEMA,
        CORE_GROUP_SCHEMA, CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA, ERROR_SCHEMA,
        LIST_RESPONSE_SCHEMA, PATCH_OP_SCHEMA, RESOURCE_TYPE_SCHEMA, SCHEMA_SCHEMA,
        SCIM_JSON_CONTENT_TYPE, SEARCH_REQUEST_SCHEMA, SERVICE_PROVIDER_CONFIG_SCHEMA,
    };
    #[cfg(feature = "json-schema")]
    use scimera::v2::{json_schema_for_schema, JSON_SCHEMA_DIALECT};

    use scimera::v2::error::{
        AttributeError, BulkError, BulkOperationMethod, ETagError, ExtensionError, FilterError,
        InternalError, JsonBoundary, JsonError, JsonOperation, JsonValueKind, MutabilityError,
        MutabilityRule, OperationContext, OperationKind, OperationPhase, PatchError,
        PatchOperationKind, PathBoundary, PathError, ProjectionError, ProjectionSelector,
        ProtocolError, RedactedJsonError, ResourceError, SchemaError, SchemaSetError, SearchError,
        SecurityEventError, SecurityEventPayloadKind, SensitiveError, SensitiveRule, ServiceError,
        UniquenessScope,
    };
    #[cfg(feature = "http")]
    use scimera::v2::error::{HttpError, HttpField, HttpHeader, HttpOrigin, HttpPhase};

    #[cfg(feature = "http")]
    use scimera::v2::http::{
        bulk_async_transaction_id, validate_request_content_type, validate_scim_accept,
        ConditionalHeaders, ConditionalRequestDecision, ScimAsyncAcceptedResponse,
        ScimAsyncPreference, ScimHttpMethod, ScimHttpRequest, ScimRequestTarget,
        ScimResourceEndpoint,
    };

    use scimera::v2::security_event::{
        EmptyEventPayload, ProvisioningEventPayload, ScimSubjectId, SecurityEventAudience,
        SecurityEventClaims, SecurityEventMap, SecurityEventPayload, SCIM_EVENT_URI_FEED_ADD,
        SCIM_EVENT_URI_FEED_REMOVE, SCIM_EVENT_URI_MISC_ASYNC_RESPONSE,
        SCIM_EVENT_URI_PROVISIONING_ACTIVATE, SCIM_EVENT_URI_PROVISIONING_CREATE_FULL,
        SCIM_EVENT_URI_PROVISIONING_CREATE_NOTICE, SCIM_EVENT_URI_PROVISIONING_DEACTIVATE,
        SCIM_EVENT_URI_PROVISIONING_DELETE, SCIM_EVENT_URI_PROVISIONING_PATCH_FULL,
        SCIM_EVENT_URI_PROVISIONING_PATCH_NOTICE, SCIM_EVENT_URI_PROVISIONING_PUT_FULL,
        SCIM_EVENT_URI_PROVISIONING_PUT_NOTICE,
    };

    use scimera::v2::schema_free::{apply_patch, matches, project, sort};

    #[cfg(feature = "testkit")]
    use scimera::v2::testkit::{ConformanceCase, ConformanceCaseKind};
}

#[test]
fn user_builder_build_returns_user() {
    let user: User = User::builder()
        .id("usr_123")
        .user_name("sebas@example.com")
        .active(true)
        .build();

    assert_eq!(user.user_name(), Some("sebas@example.com"));
}

#[test]
fn group_builder_build_returns_group() {
    let group: Group = Group::builder()
        .id("grp_123")
        .display_name("Admins")
        .user_member("usr_123")
        .build();

    assert_eq!(group.display_name(), Some("Admins"));
}

#[test]
fn user_builder_try_extension_adds_valid_extension() -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:billing:2.0:User";
    let user = User::builder()
        .user_name("sebas@example.com")
        .try_extension(
            urn,
            serde_json::json!({
                "plan": "enterprise"
            }),
        )?
        .build();

    assert_eq!(
        user.extension(urn),
        Some(&serde_json::json!({"plan": "enterprise"}))
    );
    assert!(user.schemas.iter().any(|schema| schema == urn));
    Ok(())
}

#[test]
fn user_builder_try_extension_reports_invalid_enterprise_extension(
) -> Result<(), Box<dyn std::error::Error>> {
    let error = User::builder()
        .try_extension(ENTERPRISE_USER_SCHEMA, serde_json::json!("not an object"))
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid EnterpriseUser extension"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn group_builder_try_extension_adds_valid_extension() -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:billing:2.0:Group";
    let mut group = Group::builder()
        .display_name("Billing")
        .try_extension(
            urn,
            serde_json::json!({
                "plan": "enterprise"
            }),
        )?
        .build();

    assert_eq!(
        group.extension(urn),
        Some(&serde_json::json!({"plan": "enterprise"}))
    );
    assert!(group.schemas.iter().any(|schema| schema == urn));

    let removed = group
        .remove_extension(urn)
        .ok_or_else(|| std::io::Error::other("expected extension to be removed"))?;
    assert_eq!(removed, serde_json::json!({"plan": "enterprise"}));
    assert!(group.extension(urn).is_none());
    assert!(!group.schemas.iter().any(|schema| schema == urn));
    Ok(())
}

#[test]
fn parsers_are_available_from_public_facade() -> Result<(), Box<dyn std::error::Error>> {
    let filter = r#"userName eq "sebas@example.com""#.parse::<Filter>()?;
    assert!(matches!(filter, Filter::Compare { .. }));

    let path = "userName".parse::<ScimPath>()?;
    assert_eq!(path.as_str(), "userName");

    let patch_path = r#"members[value eq "usr_123"].display"#.parse::<PatchPath>()?;
    assert_eq!(
        patch_path.to_string(),
        r#"members[value eq "usr_123"].display"#
    );

    Ok(())
}

#[test]
fn projection_limits_and_strict_conflicts_are_public() -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let projection = scim.projection([("attributes", "userName,displayName")])?;

    assert_eq!(projection.attributes().len(), 2);
    assert_eq!(projection.attributes()[0], "userName");
    assert_eq!(projection.attributes()[1], "displayName");
    assert!(scim
        .projection([
            ("attributes", "userName"),
            ("excludedAttributes", "displayName")
        ])
        .and_then(Projection::deny_conflicting_selectors)
        .is_err());

    Ok(())
}

#[test]
fn patch_request_json_boundary_validates_patch_schema() -> Result<(), Box<dyn std::error::Error>> {
    Scim::default().patch(
        serde_json::json!({
            "schemas": [PATCH_OP_SCHEMA],
            "Operations": [
                {
                    "op": "replace",
                    "path": "displayName",
                    "value": "Admins"
                }
            ]
        })
        .to_string(),
    )?;
    Ok(())
}

#[test]
fn error_protocol_helpers_are_available_from_public_facade(
) -> Result<(), Box<dyn std::error::Error>> {
    use scimera::v2::error::ProtocolError;

    assert_eq!(ScimStatus::try_from(400_u16)?, ScimStatus::BAD_REQUEST);

    ErrorResponse::new(ScimStatus::BAD_REQUEST, Some(ScimType::InvalidValue), "bad").validate()?;
    let error = ScimError::from(ProtocolError::InvalidStatusCode { actual: 200 });
    assert!(matches!(
        error,
        ScimError::Protocol(ProtocolError::InvalidStatusCode { actual: 200 })
    ));
    let response = error.to_error_response();
    assert_eq!(response.status, "400");
    assert_eq!(response.scim_type.as_deref(), Some("invalidValue"));
    assert!(!response
        .detail
        .as_deref()
        .unwrap_or_default()
        .contains("200"));
    response.validate()?;

    Ok(())
}

#[test]
fn bulk_request_strict_and_tolerant_boundaries_are_distinct(
) -> Result<(), Box<dyn std::error::Error>> {
    let request_without_schemas = serde_json::json!({
        "Operations": [
            {
                "method": "POST",
                "bulkId": "user1",
                "path": "/Users",
                "data": {
                    "userName": "sebas@example.com"
                }
            }
        ]
    });

    let scim = Scim::default();
    let body = request_without_schemas.to_string();
    assert!(scim.bulk(&body).is_err());
    scim.bulk_tolerant(&body)?;

    Ok(())
}
