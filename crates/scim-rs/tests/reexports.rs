use scim_rs::v2::ResourceKind;

#[test]
fn compatibility_types_are_canonical_types() {
    let _: scimera::v2::ResourceKind = ResourceKind::User;
}

#[cfg(feature = "http")]
#[test]
fn http_feature_reexports_canonical_surface() {
    let _: scimera::v2::http::ScimHttpMethod = scim_rs::v2::http::ScimHttpMethod::Get;
}

#[cfg(feature = "testkit")]
#[test]
fn testkit_feature_reexports_canonical_surface() {
    let _: scimera::v2::testkit::ConformanceCaseKind =
        scim_rs::v2::testkit::ConformanceCaseKind::FilterParse;
}

#[cfg(feature = "json-schema")]
#[test]
fn json_schema_feature_reexports_canonical_surface() -> Result<(), Box<dyn std::error::Error>> {
    let schema = scim_rs::v2::Schema::builder("urn:example:schemas:Widget").build()?;
    let _ = scim_rs::v2::json_schema_for_schema(&schema);
    Ok(())
}
