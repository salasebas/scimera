use scimera::v2::error::ProtocolError;
use scimera::v2::security_event::{
    SCIM_EVENT_URI_MISC_ASYNC_RESPONSE, SCIM_EVENT_URI_PROVISIONING_CREATE_FULL,
    SCIM_EVENT_URI_PROVISIONING_PATCH_NOTICE,
};
use scimera::v2::{
    decode_unvalidated, AttributeType, AuthenticationScheme, BulkConfig, ErrorResponse,
    FilterConfig, Group, ListResponse, Meta, PaginationConfig, PaginationMethod, ResourceKind,
    ResourceOperation, ResourceType, Schema, SchemaRegistry, Scim, ScimError, ScimLimits,
    SecurityEventsAsyncRequest, SecurityEventsConfig, ServiceProviderConfig, Supported, User,
    CORE_GROUP_SCHEMA, CORE_USER_SCHEMA, LIST_RESPONSE_SCHEMA, RESOURCE_TYPE_SCHEMA, SCHEMA_SCHEMA,
    SERVICE_PROVIDER_CONFIG_SCHEMA,
};
use serde_json::json;
use std::num::NonZeroUsize;

#[test]
fn patch_request_matches_scim_shape() -> Result<(), Box<dyn std::error::Error>> {
    let patch = Scim::default().patch(
        json!({
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
            "Operations": [
                {"op": "replace", "path": "name.givenName", "value": "Sebastian"}
            ]
        })
        .to_string(),
    )?;

    assert_eq!(patch.operations().len(), 1);
    Ok(())
}

#[test]
fn search_request_parses() -> Result<(), Box<dyn std::error::Error>> {
    let search = Scim::default().search(
        json!({
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:SearchRequest"],
            "attributes": ["userName"],
            "filter": "active eq true",
            "startIndex": 1,
            "count": 10
        })
        .to_string(),
    )?;

    assert_eq!(search.projection().attributes(), ["userName"]);
    let page = search.index_page(25);
    assert_eq!((page.start_index(), page.count()), (1, 10));
    assert_eq!(
        search.filter().map(ToString::to_string),
        Some("active eq true".to_owned())
    );
    Ok(())
}

#[test]
fn error_response_shape_matches_scim() -> Result<(), Box<dyn std::error::Error>> {
    let error = ScimError::from(ProtocolError::UnknownScimType {
        actual: "not-a-type".to_owned(),
    });
    assert!(matches!(
        error,
        ScimError::Protocol(ProtocolError::UnknownScimType { ref actual })
            if actual == "not-a-type"
    ));
    let response: ErrorResponse = error.to_error_response();
    let value = serde_json::to_value(response)?;

    assert_eq!(
        value["schemas"][0],
        "urn:ietf:params:scim:api:messages:2.0:Error"
    );
    assert_eq!(value["status"], "400");
    assert_eq!(value["scimType"], "invalidValue");
    assert!(!value["detail"]
        .as_str()
        .unwrap_or_default()
        .contains("not-a-type"));
    Ok(())
}

#[test]
fn list_response_shape_matches_scim() -> Result<(), Box<dyn std::error::Error>> {
    let response = ListResponse {
        schemas: vec![LIST_RESPONSE_SCHEMA.to_owned()],
        total_results: Some(0),
        start_index: Some(1),
        items_per_page: 0,
        resources: Vec::<serde_json::Value>::new(),
        next_cursor: None,
        previous_cursor: None,
    };
    let value = serde_json::to_value(response)?;

    assert_eq!(value["Resources"], json!([]));
    assert_eq!(value["startIndex"], 1);
    Ok(())
}

#[test]
fn service_provider_config_serializes() -> Result<(), Box<dyn std::error::Error>> {
    let value = serde_json::to_value(ServiceProviderConfig::default())?;

    assert_eq!(
        value["schemas"][0],
        "urn:ietf:params:scim:schemas:core:2.0:ServiceProviderConfig"
    );
    assert_eq!(value["bulk"]["maxPayloadSize"], 0);
    assert_eq!(value["authenticationSchemes"], json!([]));
    Ok(())
}

#[test]
fn service_provider_config_builder_sets_capabilities() -> Result<(), Box<dyn std::error::Error>> {
    let limits = ScimLimits {
        max_bulk_operations: 50,
        max_bulk_payload_size: 512 * 1024,
        max_search_results: 100,
        ..ScimLimits::default()
    };
    let config = Scim::default()
        .with_limits(limits)
        .service_provider_config()
        .documentation_uri("https://example.com/scim/docs")
        .patch_supported()
        .bulk_supported()
        .filter_supported()
        .change_password_unsupported()
        .sort_unsupported()
        .etag_supported()
        .authentication_scheme(
            AuthenticationScheme::oauth_bearer()
                .documentation_uri("https://example.com/scim/auth")
                .primary(true),
        )
        .meta(Meta::for_kind(ResourceKind::ServiceProviderConfig))
        .build();

    let value = serde_json::to_value(config)?;

    assert_eq!(value["documentationUri"], "https://example.com/scim/docs");
    assert_eq!(value["patch"]["supported"], true);
    assert_eq!(value["bulk"]["supported"], true);
    assert_eq!(value["bulk"]["maxOperations"], 50);
    assert_eq!(value["bulk"]["maxPayloadSize"], 512 * 1024);
    assert_eq!(value["filter"]["maxResults"], 100);
    assert_eq!(value["sort"]["supported"], false);
    assert_eq!(
        value["authenticationSchemes"][0]["type"],
        "oauthbearertoken"
    );
    assert_eq!(
        value["authenticationSchemes"][0]["specUri"],
        "http://www.rfc-editor.org/info/rfc6750"
    );
    assert_eq!(value["authenticationSchemes"][0]["primary"], true);
    assert_eq!(value["meta"]["resourceType"], "ServiceProviderConfig");
    Ok(())
}

#[test]
fn service_provider_config_named_constructors_are_self_documenting() {
    assert!(Supported::enabled().supported);
    assert!(!Supported::disabled().supported);

    let bulk = BulkConfig::enabled(10, 4096);
    assert_eq!(bulk.max_operations, 10);
    assert!(!BulkConfig::disabled().supported);

    let filter = FilterConfig::enabled(50);
    assert_eq!(filter.max_results, 50);
    assert!(!FilterConfig::disabled().supported);

    let cursor = PaginationConfig::cursor_only();
    assert!(cursor.cursor);
    assert!(!cursor.index);

    let index = PaginationConfig::index_only();
    assert!(!index.cursor);
    assert!(index.index);

    let both = PaginationConfig::cursor_and_index();
    assert!(both.cursor);
    assert!(both.index);
}

#[test]
fn service_provider_config_builder_enables_cursor_pagination(
) -> Result<(), Box<dyn std::error::Error>> {
    let config = Scim::default()
        .service_provider_config()
        .pagination(
            PaginationConfig::cursor_and_index()
                .default_pagination_method(PaginationMethod::Cursor)
                .default_page_size(NonZeroUsize::new(25).ok_or("zero page size")?)
                .max_page_size(NonZeroUsize::new(200).ok_or("zero page size")?)
                .cursor_timeout(NonZeroUsize::new(600).ok_or("zero timeout")?),
        )
        .build();

    let value = serde_json::to_value(config)?;

    assert_eq!(value["pagination"]["cursor"], true);
    assert_eq!(value["pagination"]["index"], true);
    assert_eq!(value["pagination"]["defaultPaginationMethod"], "cursor");
    assert_eq!(value["pagination"]["defaultPageSize"], 25);
    assert_eq!(value["pagination"]["maxPageSize"], 200);
    assert_eq!(value["pagination"]["cursorTimeout"], 600);
    Ok(())
}

#[test]
fn service_provider_config_builder_enables_security_events(
) -> Result<(), Box<dyn std::error::Error>> {
    let config = Scim::default()
        .service_provider_config()
        .security_events(
            SecurityEventsConfig::new(SecurityEventsAsyncRequest::Request).event_uris([
                SCIM_EVENT_URI_PROVISIONING_CREATE_FULL,
                SCIM_EVENT_URI_PROVISIONING_PATCH_NOTICE,
                SCIM_EVENT_URI_MISC_ASYNC_RESPONSE,
            ]),
        )
        .build();

    let value = serde_json::to_value(&config)?;

    assert_eq!(value["securityEvents"]["asyncRequest"], "request");
    assert_eq!(
        value["securityEvents"]["eventUris"],
        json!([
            "urn:ietf:params:scim:event:prov:create:full",
            "urn:ietf:params:scim:event:prov:patch:notice",
            "urn:ietf:params:scim:event:misc:asyncresp"
        ])
    );

    let roundtrip: ServiceProviderConfig = serde_json::from_value(value.clone())?;
    assert_eq!(
        roundtrip
            .security_events
            .as_ref()
            .and_then(|security_events| security_events.async_request),
        Some(SecurityEventsAsyncRequest::Request)
    );

    let mixed_case: SecurityEventsConfig = serde_json::from_value(json!({
        "asyncRequest": "REQUEST",
        "eventUris": [SCIM_EVENT_URI_PROVISIONING_CREATE_FULL]
    }))?;
    assert_eq!(
        mixed_case.async_request,
        Some(SecurityEventsAsyncRequest::Request)
    );

    let scim = Scim::default();
    scim.validate(&value, ResourceOperation::Response)?;

    let raw_mixed_case = json!({
        "schemas": [SERVICE_PROVIDER_CONFIG_SCHEMA],
        "patch": {"supported": true},
        "bulk": {"supported": true, "maxOperations": 1000, "maxPayloadSize": 1048576},
        "filter": {"supported": true, "maxResults": 200},
        "changePassword": {"supported": false},
        "sort": {"supported": true},
        "etag": {"supported": true},
        "securityEvents": {
            "asyncRequest": "REQUEST",
            "eventUris": [SCIM_EVENT_URI_MISC_ASYNC_RESPONSE]
        },
        "authenticationSchemes": []
    });
    scim.validate(&raw_mixed_case, ResourceOperation::Response)?;
    Ok(())
}

#[test]
fn service_provider_config_schema_includes_pagination_and_security_events_metadata(
) -> Result<(), Box<dyn std::error::Error>> {
    let registry = SchemaRegistry::scim_v2();
    let schema = registry
        .get(SERVICE_PROVIDER_CONFIG_SCHEMA)
        .ok_or_else(|| std::io::Error::other("missing ServiceProviderConfig schema"))?;
    let pagination = schema
        .attributes
        .iter()
        .find(|attribute| attribute.name == "pagination")
        .ok_or_else(|| std::io::Error::other("missing pagination metadata"))?;

    assert_eq!(pagination.attribute_type, AttributeType::Complex);
    assert!(pagination
        .sub_attributes
        .iter()
        .any(|attribute| attribute.name == "cursor" && attribute.required));
    assert!(pagination
        .sub_attributes
        .iter()
        .any(|attribute| attribute.name == "index" && attribute.required));

    let security_events = schema
        .attributes
        .iter()
        .find(|attribute| attribute.name == "securityEvents")
        .ok_or_else(|| std::io::Error::other("missing securityEvents metadata"))?;
    assert_eq!(security_events.attribute_type, AttributeType::Complex);
    assert!(security_events
        .sub_attributes
        .iter()
        .any(|attribute| attribute.name == "asyncRequest"
            && !attribute.required
            && attribute.canonical_values == ["none", "long", "request"]));
    assert!(security_events
        .sub_attributes
        .iter()
        .any(|attribute| attribute.name == "eventUris"
            && attribute.multi_valued
            && !attribute.required
            && attribute.case_exact));
    Ok(())
}

#[test]
fn service_provider_config_from_scim_limits_sets_search_limit(
) -> Result<(), Box<dyn std::error::Error>> {
    let limits = ScimLimits {
        max_search_results: 75,
        ..ScimLimits::default()
    };
    let value = serde_json::to_value(
        Scim::default()
            .with_limits(limits)
            .service_provider_config()
            .filter_supported()
            .build(),
    )?;

    assert_eq!(value["filter"]["maxResults"], 75);
    Ok(())
}

#[test]
fn resource_type_serializes() -> Result<(), Box<dyn std::error::Error>> {
    let value = serde_json::to_value(ResourceType::user())?;

    assert_eq!(value["id"], "User");
    assert_eq!(value["endpoint"], "/Users");
    assert_eq!(value["meta"]["resourceType"], "ResourceType");
    assert_eq!(
        value["schemaExtensions"][0]["schema"],
        "urn:ietf:params:scim:schemas:extension:enterprise:2.0:User"
    );
    Ok(())
}

#[test]
fn discovery_resource_meta_roundtrips() -> Result<(), Box<dyn std::error::Error>> {
    let schema: Schema = serde_json::from_value(json!({
        "schemas": [SCHEMA_SCHEMA],
        "id": CORE_USER_SCHEMA,
        "name": "User",
        "meta": {
            "resourceType": "Schema",
            "location": "https://example.com/scim/v2/Schemas/User",
            "version": "W/\"schema-user\""
        },
        "attributes": []
    }))?;
    assert_eq!(
        schema
            .meta
            .as_ref()
            .and_then(|meta| meta.location.as_deref()),
        Some("https://example.com/scim/v2/Schemas/User")
    );
    assert_eq!(
        serde_json::to_value(&schema)?["meta"]["version"],
        "W/\"schema-user\""
    );

    let resource_type: ResourceType = serde_json::from_value(json!({
        "schemas": [RESOURCE_TYPE_SCHEMA],
        "id": "User",
        "name": "User",
        "endpoint": "/Users",
        "schema": CORE_USER_SCHEMA,
        "meta": {
            "resourceType": "ResourceType",
            "location": "https://example.com/scim/v2/ResourceTypes/User",
            "version": "W/\"resource-type-user\""
        },
        "schemaExtensions": []
    }))?;
    assert_eq!(
        resource_type
            .meta
            .as_ref()
            .and_then(|meta| meta.version.as_deref()),
        Some("W/\"resource-type-user\"")
    );
    assert_eq!(
        serde_json::to_value(&resource_type)?["meta"]["location"],
        "https://example.com/scim/v2/ResourceTypes/User"
    );

    Ok(())
}

#[test]
fn discovery_list_helpers_return_valid_list_responses() -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let schema_list = scim.schemas_response();
    schema_list.validate()?;
    assert!(schema_list
        .resources
        .iter()
        .any(|schema| schema.id == CORE_USER_SCHEMA));
    assert!(schema_list
        .resources
        .iter()
        .any(|schema| schema.id == CORE_GROUP_SCHEMA));
    assert!(schema_list.resources.iter().all(|schema| schema
        .meta
        .as_ref()
        .and_then(|meta| meta.resource_type.as_deref())
        == Some("Schema")));

    let resource_types = scim.resource_types_response();
    resource_types.validate()?;
    assert_eq!(resource_types.total_results, Some(2));
    assert_eq!(resource_types.resources[0].name, "User");
    assert_eq!(resource_types.resources[1].name, "Group");
    assert!(resource_types
        .resources
        .iter()
        .all(|resource_type| resource_type
            .meta
            .as_ref()
            .and_then(|meta| meta.resource_type.as_deref())
            == Some("ResourceType")));
    Ok(())
}

#[test]
fn rfc7643_resource_fixtures_validate_strictly() -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let response = ResourceOperation::Response;

    let user: User = serde_json::from_str(include_str!("../fixtures/rfc7643/user.json"))?;
    scim.validate(&user, response)?;

    let enterprise_user: User =
        serde_json::from_str(include_str!("../fixtures/rfc7643/enterprise_user.json"))?;
    scim.validate(&enterprise_user, response)?;

    let group: Group = serde_json::from_str(include_str!("../fixtures/rfc7643/group.json"))?;
    scim.validate(&group, response)?;

    let schema: Schema = serde_json::from_str(include_str!("../fixtures/rfc7643/schemas.json"))?;
    scim.validate(&serde_json::to_value(schema)?, response)?;

    let resource_type: ResourceType =
        serde_json::from_str(include_str!("../fixtures/rfc7643/resource_types.json"))?;
    scim.validate(&serde_json::to_value(resource_type)?, response)?;

    let service_provider_config: ServiceProviderConfig = serde_json::from_str(include_str!(
        "../fixtures/rfc7643/service_provider_config.json"
    ))?;
    scim.validate(&serde_json::to_value(service_provider_config)?, response)?;

    Ok(())
}

#[test]
fn rfc7644_message_fixtures_validate() -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    scim.bulk(include_str!("../fixtures/rfc7644/bulk_request.json"))?;

    let error: ErrorResponse =
        decode_unvalidated(include_str!("../fixtures/rfc7644/error_response.json"))?;
    error.validate()?;

    let list: ListResponse<serde_json::Value> =
        decode_unvalidated(include_str!("../fixtures/rfc7644/list_response.json"))?;
    list.validate()?;

    scim.patch(include_str!("../fixtures/rfc7644/patch_request.json"))?;

    scim.search(include_str!("../fixtures/rfc7644/search_request.json"))?;

    Ok(())
}
