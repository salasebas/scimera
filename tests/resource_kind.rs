use scimera::v2::{
    ResourceKind, CORE_GROUP_SCHEMA, CORE_USER_SCHEMA, RESOURCE_TYPE_SCHEMA, SCHEMA_SCHEMA,
    SERVICE_PROVIDER_CONFIG_SCHEMA,
};

#[test]
fn maps_resource_kinds_to_core_schema_urns() {
    assert_eq!(ResourceKind::User.schema_urn(), CORE_USER_SCHEMA);
    assert_eq!(ResourceKind::Group.schema_urn(), CORE_GROUP_SCHEMA);
    assert_eq!(
        ResourceKind::ServiceProviderConfig.schema_urn(),
        SERVICE_PROVIDER_CONFIG_SCHEMA
    );
    assert_eq!(
        ResourceKind::ResourceType.schema_urn(),
        RESOURCE_TYPE_SCHEMA
    );
    assert_eq!(ResourceKind::Schema.schema_urn(), SCHEMA_SCHEMA);
}

#[test]
fn maps_resource_kinds_to_collection_endpoints() {
    assert_eq!(ResourceKind::User.endpoint(), "/Users");
    assert_eq!(ResourceKind::Group.endpoint(), "/Groups");
    assert_eq!(
        ResourceKind::ServiceProviderConfig.endpoint(),
        "/ServiceProviderConfig"
    );
    assert_eq!(ResourceKind::ResourceType.endpoint(), "/ResourceTypes");
    assert_eq!(ResourceKind::Schema.endpoint(), "/Schemas");
}
