use scim_rs::{ResourceKind, CORE_GROUP_SCHEMA, CORE_USER_SCHEMA};

#[test]
fn maps_resource_kinds_to_core_schema_urns() {
    assert_eq!(ResourceKind::User.schema_urn(), CORE_USER_SCHEMA);
    assert_eq!(ResourceKind::Group.schema_urn(), CORE_GROUP_SCHEMA);
}

#[test]
fn maps_resource_kinds_to_collection_endpoints() {
    assert_eq!(ResourceKind::User.endpoint(), "/Users");
    assert_eq!(ResourceKind::Group.endpoint(), "/Groups");
}
