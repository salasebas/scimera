use scim_rs::v2::{ResourceKind, CORE_USER_SCHEMA};

#[test]
fn compatibility_types_are_canonical_types() -> Result<(), Box<dyn std::error::Error>> {
    let compatibility_type = ResourceKind::User;
    let canonical_type: scimera::v2::ResourceKind = compatibility_type;

    assert_eq!(canonical_type.schema_urn(), CORE_USER_SCHEMA);
    Ok(())
}

#[cfg(feature = "http")]
#[test]
fn http_feature_reexports_canonical_surface() -> Result<(), Box<dyn std::error::Error>> {
    let compatibility_type = scim_rs::v2::http::ScimHttpMethod::Get;
    let canonical_type: scimera::v2::http::ScimHttpMethod = compatibility_type;

    assert_eq!(canonical_type, scimera::v2::http::ScimHttpMethod::Get);
    Ok(())
}

#[cfg(feature = "testkit")]
#[test]
fn testkit_feature_reexports_canonical_surface() -> Result<(), Box<dyn std::error::Error>> {
    let compatibility_type = scim_rs::v2::testkit::ConformanceCaseKind::FilterParse;
    let canonical_type: scimera::v2::testkit::ConformanceCaseKind = compatibility_type;

    assert_eq!(
        canonical_type,
        scimera::v2::testkit::ConformanceCaseKind::FilterParse
    );
    Ok(())
}

#[cfg(feature = "json-schema")]
#[test]
fn json_schema_feature_reexports_canonical_surface() -> Result<(), Box<dyn std::error::Error>> {
    let schema = scim_rs::v2::Schema::builder("urn:example:schemas:Widget").build()?;
    let document = scim_rs::v2::json_schema_for_schema(&schema);

    assert_eq!(
        document["$schema"].as_str(),
        Some(scimera::v2::JSON_SCHEMA_DIALECT)
    );
    Ok(())
}
