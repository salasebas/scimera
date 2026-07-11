#![cfg(feature = "http")]

use scim_rs::v2::{
    http::{
        bulk_async_transaction_id, validate_request_content_type, validate_scim_accept,
        validate_scim_json_content_type, ScimAsyncAcceptedResponse, ScimAsyncPreference,
        ScimHttpMethod, ScimHttpRequest, ScimRequestTarget, ScimResourceEndpoint,
        PREFERENCE_APPLIED_HEADER, RESPOND_ASYNC_PREFERENCE, SET_TXN_HEADER,
    },
    ScimLimits, ScimType,
};

#[test]
fn parses_collection_get_with_list_query() -> Result<(), Box<dyn std::error::Error>> {
    let request = ScimHttpRequest::from_parts(
        ScimHttpMethod::Get,
        "/Users",
        Some("attributes=userName,emails&startIndex=2&count=10".to_owned()),
    )?;

    assert_eq!(
        request.target,
        ScimRequestTarget::Collection(ScimResourceEndpoint::Users)
    );
    let list_query = request.list_query.ok_or("missing list query")?;
    assert_eq!(list_query.attributes, ["userName", "emails"]);
    assert_eq!(list_query.start_index, Some(2));
    assert_eq!(list_query.count, Some(10));
    Ok(())
}

#[test]
fn rejects_too_many_projection_paths_during_collection_get_parse(
) -> Result<(), Box<dyn std::error::Error>> {
    let attributes = (0..=ScimLimits::default().max_projection_paths)
        .map(|index| format!("attr{index}"))
        .collect::<Vec<_>>()
        .join(",");
    let query = format!("attributes={attributes}");

    let error = ScimHttpRequest::from_parts(ScimHttpMethod::Get, "/Users", Some(query))
        .err()
        .ok_or_else(|| std::io::Error::other("expected projection path limit error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::TooMany));
    Ok(())
}

#[test]
fn rejects_invalid_collection_get_sort_by() -> Result<(), Box<dyn std::error::Error>> {
    let error = ScimHttpRequest::from_parts(
        ScimHttpMethod::Get,
        "/Users",
        Some("sortBy=name.family.given".to_owned()),
    )
    .err()
    .ok_or_else(|| std::io::Error::other("expected invalid sortBy error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidPath));
    Ok(())
}

#[test]
fn parses_resource_id_without_percent_decoding() -> Result<(), Box<dyn std::error::Error>> {
    let request = ScimHttpRequest::from_parts(ScimHttpMethod::Get, "/Users/abc%2Fdef", None)?;

    assert_eq!(
        request.target,
        ScimRequestTarget::Resource {
            kind: ScimResourceEndpoint::Users,
            id: "abc%2Fdef".to_owned(),
        }
    );
    assert_eq!(request.list_query, None);
    Ok(())
}

#[test]
fn parses_search_bulk_and_discovery_targets() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(
        ScimHttpRequest::from_parts(ScimHttpMethod::Post, "/.search", None)?.target,
        ScimRequestTarget::Search { kind: None }
    );
    assert_eq!(
        ScimHttpRequest::from_parts(ScimHttpMethod::Post, "/Users/.search", None)?.target,
        ScimRequestTarget::Search {
            kind: Some(ScimResourceEndpoint::Users)
        }
    );
    assert_eq!(
        ScimHttpRequest::from_parts(ScimHttpMethod::Post, "/Bulk", None)?.target,
        ScimRequestTarget::Bulk
    );
    assert_eq!(
        ScimHttpRequest::from_parts(ScimHttpMethod::Get, "/Schemas", None)?.target,
        ScimRequestTarget::Discovery(ScimResourceEndpoint::Schemas)
    );
    assert_eq!(
        ScimHttpRequest::from_parts(ScimHttpMethod::Get, "/ResourceTypes", None)?.target,
        ScimRequestTarget::Discovery(ScimResourceEndpoint::ResourceTypes)
    );
    assert_eq!(
        ScimHttpRequest::from_parts(ScimHttpMethod::Get, "/ServiceProviderConfig", None)?.target,
        ScimRequestTarget::Discovery(ScimResourceEndpoint::ServiceProviderConfig)
    );
    Ok(())
}

#[test]
fn rejects_invalid_path_and_query_shapes() {
    for (path, query) in [
        ("Users", None),
        ("/Users#fragment", None),
        ("/Users?count=1", None),
        ("/Users/", None),
        ("/Users", Some("filter=userName eq \"bjensen\"#fragment")),
    ] {
        assert!(
            ScimHttpRequest::from_parts(ScimHttpMethod::Get, path, query.map(str::to_owned))
                .is_err()
        );
    }
}

#[test]
fn validates_request_content_type_by_method() -> Result<(), Box<dyn std::error::Error>> {
    validate_request_content_type(ScimHttpMethod::Get, None)?;
    validate_request_content_type(ScimHttpMethod::Get, Some("application/scim+json"))?;
    validate_request_content_type(ScimHttpMethod::Head, None)?;
    validate_request_content_type(
        ScimHttpMethod::Post,
        Some("application/scim+json; charset=utf-8"),
    )?;

    let missing = validate_request_content_type(ScimHttpMethod::Patch, None)
        .err()
        .ok_or("expected missing content type error")?;
    assert_eq!(missing.scim_type(), Some(ScimType::InvalidValue));
    assert!(validate_request_content_type(ScimHttpMethod::Put, Some("application/json")).is_err());
    Ok(())
}

#[test]
fn validates_scim_json_content_type_parameters() {
    assert!(validate_scim_json_content_type("application/scim+json").is_ok());
    assert!(validate_scim_json_content_type("application/scim+json; charset=utf-8").is_ok());
    assert!(validate_scim_json_content_type("application/scim+json; boundary=x").is_err());
    assert!(validate_scim_json_content_type("text/plain").is_err());
}

#[test]
fn validates_accept_header_compatibility() {
    assert!(validate_scim_accept("application/scim+json").is_ok());
    assert!(validate_scim_accept("application/json; q=0.5").is_ok());
    assert!(validate_scim_accept("application/*; q=0.5").is_ok());
    assert!(validate_scim_accept("text/plain, */*").is_ok());
    assert!(validate_scim_accept("application/json; charset=utf-8; q=0.5").is_ok());
    assert!(validate_scim_accept("application/json; q=0.5; charset=utf-8").is_ok());
    assert!(validate_scim_accept("application/scim+json; q=0").is_err());
    assert!(validate_scim_accept("application/json; q=0, text/plain; q=1").is_err());
    assert!(validate_scim_accept("application/scim+json; q=soon").is_err());
    assert!(validate_scim_accept("application/scim+json; q=1.5").is_err());
    assert!(validate_scim_accept("text/plain").is_err());
}

#[test]
fn parses_async_prefer_header_values() -> Result<(), Box<dyn std::error::Error>> {
    let absent = ScimAsyncPreference::parse(None)?;
    assert!(!absent.is_async_requested());

    let preference = ScimAsyncPreference::parse(Some("respond-async, wait=30, handling=lenient"))?;
    assert!(preference.is_async_requested());
    assert_eq!(preference.wait, Some(30));
    assert_eq!(preference.extensions, ["handling=lenient"]);
    Ok(())
}

#[test]
fn parses_async_prefer_values_from_header_map() -> Result<(), Box<dyn std::error::Error>> {
    let mut headers = http::HeaderMap::new();
    headers.append(
        http::HeaderName::from_static("prefer"),
        http::HeaderValue::from_static("RESPOND-ASYNC"),
    );
    headers.append(
        http::HeaderName::from_static("prefer"),
        http::HeaderValue::from_static("wait=5"),
    );

    let preference = ScimAsyncPreference::from_headers(&headers)?;

    assert!(preference.is_async_requested());
    assert_eq!(preference.wait, Some(5));
    Ok(())
}

#[test]
fn rejects_invalid_async_prefer_headers() {
    assert!(ScimAsyncPreference::parse(Some("wait=soon")).is_err());
    assert!(ScimAsyncPreference::parse(Some("respond-async\r\nSet-Txn: bad")).is_err());
    assert!(ScimAsyncPreference::parse(Some("handling=lenient\u{0000}")).is_err());
}

#[test]
fn builds_async_accepted_response_metadata() -> Result<(), Box<dyn std::error::Error>> {
    let response = ScimAsyncAcceptedResponse::new(
        "734f0614e3274f288f93ac74119dcf78",
        "/Users/2819c223-7f76-453a-919d-413861904646",
    )?;
    let headers = response.headers()?;

    assert_eq!(response.status, http::StatusCode::ACCEPTED);
    assert_eq!(response.body(), b"");
    assert_eq!(
        headers
            .get(SET_TXN_HEADER)
            .and_then(|value| value.to_str().ok()),
        Some("734f0614e3274f288f93ac74119dcf78")
    );
    assert_eq!(
        headers
            .get(PREFERENCE_APPLIED_HEADER)
            .and_then(|value| value.to_str().ok()),
        Some(RESPOND_ASYNC_PREFERENCE)
    );
    assert_eq!(
        headers
            .get(http::header::LOCATION)
            .and_then(|value| value.to_str().ok()),
        Some("/Users/2819c223-7f76-453a-919d-413861904646")
    );
    Ok(())
}

#[test]
fn rejects_invalid_async_accepted_response_metadata() {
    assert!(ScimAsyncAcceptedResponse::new("", "/Users/123").is_err());
    assert!(ScimAsyncAcceptedResponse::new("txn", "").is_err());
    assert!(ScimAsyncAcceptedResponse::new("txn\r\nbad", "/Users/123").is_err());
}

#[test]
fn builds_bulk_async_transaction_suffixes() -> Result<(), Box<dyn std::error::Error>> {
    let first = bulk_async_transaction_id("2d80e537a3f64622b0347b641ebc8f44", 0)?;
    let third = bulk_async_transaction_id("2d80e537a3f64622b0347b641ebc8f44", 2)?;

    assert_eq!(first, "2d80e537a3f64622b0347b641ebc8f44:0");
    assert_eq!(third, "2d80e537a3f64622b0347b641ebc8f44:2");
    assert!(bulk_async_transaction_id("", 0).is_err());
    Ok(())
}
