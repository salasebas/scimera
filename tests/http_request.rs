#![cfg(feature = "http")]

use scimera::v2::{
    error::{
        HttpError, HttpField, HttpHeader, HttpOrigin, HttpPhase, PathBoundary, PathError,
        SearchError,
    },
    http::{
        bulk_async_transaction_id, negotiate_scim_media_type, validate_request_content_type,
        BodyPresence, ScimAsyncAcceptedResponse, ScimAsyncPreference, ScimHttpMethod,
        ScimHttpRequest, ScimRequestTarget, ScimResourceEndpoint,
    },
    ResourceType, Schema, SchemaRegistry, Scim, ScimError, ScimLimits, ScimType,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn request(
    method: ScimHttpMethod,
    path: &str,
    query: Option<&str>,
) -> Result<ScimHttpRequest, ScimError> {
    Scim::default().http_request(method, path, query)
}

fn validate_content_type(value: &str) -> Result<(), ScimError> {
    validate_request_content_type(BodyPresence::Present, Some(value))
}

#[test]
fn parses_collection_get_with_list_query() -> Result<(), Box<dyn std::error::Error>> {
    let parsed = request(
        ScimHttpMethod::Get,
        "/Users",
        Some("attributes=userName,emails&startIndex=2&count=10"),
    )?;

    assert_eq!(
        parsed.target,
        ScimRequestTarget::Collection(ScimResourceEndpoint::Users)
    );
    let list_query = parsed.list_query.ok_or("missing list query")?;
    assert_eq!(list_query.projection().attributes(), ["userName", "emails"]);
    let page = list_query.index_page(100);
    assert_eq!(page.start_index(), 2);
    assert_eq!(page.count(), 10);
    Ok(())
}

#[test]
fn debug_output_redacts_the_raw_query() -> Result<(), Box<dyn std::error::Error>> {
    let secret = "s3cret-sentinel";
    let parsed = request(
        ScimHttpMethod::Get,
        "/Users",
        Some(&format!(r#"filter=password eq "{secret}""#)),
    )?;

    for output in [format!("{parsed:?}"), format!("{parsed:#?}")] {
        assert!(!output.contains(secret), "{output}");
        assert!(output.contains("[REDACTED]"), "{output}");
        assert!(output.contains("/Users"), "{output}");
        assert!(output.contains("password"), "{output}");
    }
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

    let error = request(ScimHttpMethod::Get, "/Users", Some(&query))
        .err()
        .ok_or_else(|| std::io::Error::other("expected projection path limit error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::TooMany));
    Ok(())
}

#[test]
fn rejects_invalid_collection_get_sort_by() -> Result<(), Box<dyn std::error::Error>> {
    let error = request(
        ScimHttpMethod::Get,
        "/Users",
        Some("sortBy=name.family.given"),
    )
    .err()
    .ok_or_else(|| std::io::Error::other("expected invalid sortBy error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Search(SearchError::SortPath {
            source: PathError::UnsupportedNesting {
                boundary: PathBoundary::Sort,
                actual: 3,
                maximum: 2,
            },
        })
    ));
    Ok(())
}

#[test]
fn parses_resource_id_without_percent_decoding() -> Result<(), Box<dyn std::error::Error>> {
    let parsed = request(ScimHttpMethod::Get, "/Users/abc%2Fdef", None)?;

    assert_eq!(
        parsed.target,
        ScimRequestTarget::Resource {
            kind: ScimResourceEndpoint::Users,
            id: "abc%2Fdef".to_owned(),
        }
    );
    assert!(parsed.list_query.is_none());
    Ok(())
}

#[test]
fn decodes_each_query_part_once_after_splitting() -> TestResult {
    let filter = |query: &str| -> Result<String, Box<dyn std::error::Error>> {
        let parsed = request(ScimHttpMethod::Get, "/Users", Some(query))?;
        let query = parsed.list_query.ok_or("missing list query")?;
        Ok(query.filter().ok_or("missing filter")?.to_string())
    };
    for (raw, decoded) in [
        ("userName%20eq%20%22a%22", r#"userName eq "a""#),
        ("userName+eq+%22a%2Bb%22", r#"userName eq "a+b""#),
        ("displayName%20eq%20%22R%26D%22", r#"displayName eq "R&D""#),
        ("displayName%20eq%20%22C%23%22", r#"displayName eq "C#""#),
        (
            "displayName%20eq%20%22a%3Db=c%22",
            r#"displayName eq "a=b=c""#,
        ),
        ("displayName%20eq%20%22%2525%22", r#"displayName eq "%25""#),
        ("displayName%20eq%20%22%C3%A9%22", r#"displayName eq "é""#),
    ] {
        assert_eq!(filter(&format!("filter={raw}"))?, decoded, "{raw}");
    }
    assert!(filter("filter=displayName%20eq%20%22R%22%26count%3D0").is_err());

    let parsed = request(
        ScimHttpMethod::Get,
        "/Users",
        Some("attributes=userName%2Cemails&start%49ndex=5"),
    )?;
    let query = parsed.list_query.ok_or("missing list query")?;
    assert_eq!(query.projection().attributes(), ["userName", "emails"]);
    assert_eq!(query.index_page(10).start_index(), 5);
    Ok(())
}

#[test]
fn rejects_malformed_query_encoding() -> TestResult {
    for query in [
        "cursor=%zz",
        "cursor=%2",
        "cursor=%",
        "cursor=%%20",
        "cursor=%FF",
        "unknown%zz=1",
    ] {
        let error = request(ScimHttpMethod::Get, "/Users", Some(query))
            .err()
            .ok_or(query)?;
        assert_eq!(error.status().as_u16(), 400, "{query}");
    }
    for (method, path) in [
        (ScimHttpMethod::Delete, "/Users/1"),
        (ScimHttpMethod::Post, "/Bulk"),
        (ScimHttpMethod::Get, "/Schemas"),
    ] {
        let error = request(method, path, Some("count=%zz")).err().ok_or(path)?;
        assert_eq!(error.status().as_u16(), 400, "{path}");
    }
    Ok(())
}

#[test]
fn parses_a_query_against_the_service_root() -> TestResult {
    for path in ["/", ""] {
        let parsed = request(ScimHttpMethod::Get, path, Some("count=3"))?;
        assert_eq!(parsed.target, ScimRequestTarget::Root);
        let query = parsed.list_query.ok_or("missing list query")?;
        assert_eq!(query.count(), Some(3));
    }
    Ok(())
}

#[test]
fn me_is_one_resource() -> TestResult {
    let query = Some("startIndex=x&filter=bad%20(&attributes=userName%2Cemails");
    let parsed = request(ScimHttpMethod::Get, "/Me", query)?;
    assert_eq!(parsed.target, ScimRequestTarget::Me);
    assert!(parsed.list_query.is_none());
    let projection = parsed.projection.ok_or("missing projection")?;
    assert_eq!(projection.attributes(), ["userName", "emails"]);

    let twice = Some("attributes=userName&attributes=emails");
    let error = request(ScimHttpMethod::Get, "/Me", twice).err();
    assert_eq!(
        error.ok_or("repeated selector")?.scim_type(),
        Some(ScimType::InvalidValue)
    );
    Ok(())
}

#[test]
fn parses_selectors_when_the_response_is_one_resource() -> TestResult {
    use ScimHttpMethod::{Delete, Get, Patch, Post, Put};
    for (method, path, returns_one) in [
        (Get, "/Users/1", true),
        (Put, "/Users/1", true),
        (Patch, "/Users/1", true),
        (Delete, "/Users/1", false),
        (Post, "/Users", true),
        (Get, "/Users", false),
        (Post, "/Me", true),
        (Put, "/Me", true),
        (Patch, "/Me", true),
        (Delete, "/Me", false),
        (Post, "/Bulk", false),
        (Get, "/ServiceProviderConfig", true),
        (Get, "/Schemas", false),
    ] {
        let parsed = request(method, path, Some("excludedAttributes=name%2Eformatted"))?;
        let excluded = parsed
            .projection
            .map(|projection| projection.excluded_attributes().to_vec());
        let expected = returns_one.then(|| vec!["name.formatted".to_owned()]);
        assert_eq!(excluded, expected, "{method:?} {path}");
    }
    Ok(())
}

#[test]
fn resource_endpoints_come_from_the_registry() -> TestResult {
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(Schema::builder("urn:example:Device").build()?)?;
    let mut device = ResourceType::user();
    device.schema = "urn:example:Device".to_owned();
    device.endpoint = "/iot/Devices".to_owned();
    registry.register_resource_type(device)?;
    let scim = Scim::new(registry);

    let kind = ScimResourceEndpoint::Custom("iot/Devices".to_owned());
    for (path, target) in [
        ("/iot/Devices", ScimRequestTarget::Collection(kind.clone())),
        (
            "/iot/Devices/7",
            ScimRequestTarget::Resource {
                kind: kind.clone(),
                id: "7".to_owned(),
            },
        ),
        (
            "/iot/Devices/.search",
            ScimRequestTarget::Search { kind: Some(kind) },
        ),
    ] {
        let parsed = scim.http_request(ScimHttpMethod::Get, path, None)?;
        assert_eq!(parsed.target, target, "{path}");
    }
    let parent = scim.http_request(ScimHttpMethod::Get, "/iot", None);
    assert_eq!(parent.err().ok_or("/iot")?.status().as_u16(), 404);

    let no_types = Scim::new(SchemaRegistry::empty());
    let groups = no_types.http_request(ScimHttpMethod::Get, "/Groups", None);
    assert_eq!(groups.err().ok_or("/Groups")?.status().as_u16(), 404);
    Ok(())
}

#[test]
fn unknown_paths_are_not_found() -> TestResult {
    for path in [
        "/Devices",
        "/v2",
        "/v2/Users",
        "/v2/Bulk",
        "/v2/.search",
        "/v2/Users/1",
        "/Users/",
        "/Users/1/x",
        "/Me/x",
        "/Me/.search",
        "/Bulk/x",
        "/ServiceProviderConfig/x",
        "//Users",
        "Users",
    ] {
        let error = request(ScimHttpMethod::Get, path, None).err().ok_or(path)?;
        assert_eq!(error.status().as_u16(), 404, "{path}");
        assert_eq!(error.scim_type(), None, "{path}");
    }
    Ok(())
}

#[test]
fn parses_search_bulk_and_discovery_targets() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(
        request(ScimHttpMethod::Post, "/.search", None)?.target,
        ScimRequestTarget::Search { kind: None }
    );
    assert_eq!(
        request(ScimHttpMethod::Post, "/Users/.search", None)?.target,
        ScimRequestTarget::Search {
            kind: Some(ScimResourceEndpoint::Users)
        }
    );
    assert_eq!(
        request(ScimHttpMethod::Post, "/Bulk", None)?.target,
        ScimRequestTarget::Bulk
    );
    assert_eq!(
        request(ScimHttpMethod::Get, "/Schemas", None)?.target,
        ScimRequestTarget::Discovery(ScimResourceEndpoint::Schemas)
    );
    assert_eq!(
        request(ScimHttpMethod::Get, "/ResourceTypes", None)?.target,
        ScimRequestTarget::Discovery(ScimResourceEndpoint::ResourceTypes)
    );
    assert_eq!(
        request(ScimHttpMethod::Get, "/ServiceProviderConfig", None)?.target,
        ScimRequestTarget::Discovery(ScimResourceEndpoint::ServiceProviderConfig)
    );
    Ok(())
}

#[test]
fn rejects_a_path_and_query_that_were_not_separated() -> TestResult {
    for (path, query) in [
        ("/Users#fragment", None),
        ("/Users?count=1", None),
        ("/Users/1?attributes=userName", None),
        ("/Users", Some("filter=userName eq \"bjensen\"#fragment")),
    ] {
        let error = request(ScimHttpMethod::Get, path, query)
            .err()
            .ok_or(path)?;
        assert_eq!(error.status().as_u16(), 400, "{path}");
        assert_eq!(error.scim_type(), Some(ScimType::InvalidValue), "{path}");
    }
    Ok(())
}

#[test]
fn validates_content_type_only_for_a_body() -> Result<(), Box<dyn std::error::Error>> {
    validate_request_content_type(BodyPresence::Absent, None)?;
    validate_request_content_type(BodyPresence::Absent, Some("text/plain"))?;
    validate_request_content_type(BodyPresence::Present, None)?;
    let unsupported = validate_request_content_type(BodyPresence::Present, Some("text/plain"))
        .err()
        .ok_or("expected unsupported content type error")?;
    assert_eq!(unsupported.status().as_u16(), 415);
    assert_eq!(unsupported.scim_type(), None);
    Ok(())
}

#[test]
fn validates_scim_json_content_type_parameters() -> Result<(), Box<dyn std::error::Error>> {
    assert!(validate_content_type("application/scim+json").is_ok());
    assert!(validate_content_type("application/scim+json; charset=utf-8").is_ok());
    let unsupported = validate_content_type("application/scim+json; boundary=x")
        .err()
        .ok_or("expected unsupported Content-Type parameter")?;
    assert_eq!(unsupported.status().as_u16(), 415);

    let malformed = validate_content_type("application/scim+json; charset")
        .err()
        .ok_or("expected malformed Content-Type parameter")?;
    assert_eq!(malformed.status().as_u16(), 400);
    assert_eq!(malformed.scim_type(), Some(ScimType::InvalidValue));

    let invalid_header = validate_content_type("application/scim+json\r\nX: secret")
        .err()
        .ok_or("expected invalid Content-Type header")?;
    assert!(matches!(
        invalid_header,
        ScimError::Http(HttpError::HeaderValue {
            header: HttpHeader::ContentType,
            phase: HttpPhase::Parse,
            origin: HttpOrigin::Request,
            ..
        })
    ));
    Ok(())
}

#[test]
fn selects_response_type_by_precedence_then_quality() -> Result<(), ScimError> {
    let scim = "application/scim+json";
    let json = "application/json";
    assert_eq!(negotiate_scim_media_type(None)?, scim);
    for (header, expected) in [
        ("*/*", scim),
        (
            "application/json;q=0.1, application/json;q=0.9, */*;q=0.5",
            json,
        ),
        (
            r#"application/scim+json;charset="utf-8";q=0, application/scim+json, */*"#,
            json,
        ),
        ("application/json", json),
        ("application/scim+json;q=0, application/json", json),
        ("application/scim+json;q=0, */*", json),
        ("application/*;q=0, */*, application/json;q=0.1", json),
        ("application/json;q=0.9, application/scim+json;q=0.2", json),
        ("application/json, APPLICATION/SCIM+JSON", scim),
        ("application/json;q=0, application/*", scim),
        ("application/*;q=0.5, application/scim+json;q=0.1", json),
        (r#"text/plain;note="a,application/json,b", */*;q=0.1"#, scim),
        (
            "application/scim+json;charset=latin1, application/json;q=0.5",
            json,
        ),
        ("application/json;profile=custom, */*;q=0.2", scim),
        ("application/json; charset=utf-8; q=0.5", json),
        ("application/json; q=0.5; charset=utf-8", json),
    ] {
        assert_eq!(
            negotiate_scim_media_type(Some(header))?,
            expected,
            "{header}"
        );
    }
    Ok(())
}

#[test]
fn rejects_invalid_accept_syntax_even_after_a_match() -> Result<(), Box<dyn std::error::Error>> {
    for parameter in ["q=soon", "q=1.5", "q", "q=0;q=1", "note=\"open"] {
        let header = format!("application/json, application/scim+json;{parameter}");
        let error = negotiate_scim_media_type(Some(&header))
            .err()
            .ok_or("expected malformed Accept")?;
        assert_eq!(error.status().as_u16(), 400, "{header}");
    }
    Ok(())
}

#[test]
fn explicit_refusals_override_wildcards() -> Result<(), Box<dyn std::error::Error>> {
    for header in [
        "application/scim+json;q=0, application/json;q=0, */*",
        "*/*, application/*;q=0",
        "",
        "application/scim+json;q=0",
        "application/json;q=0, text/plain;q=1",
    ] {
        assert_eq!(
            negotiate_scim_media_type(Some(header))
                .err()
                .ok_or("expected refusal")?
                .status()
                .as_u16(),
            406,
            "{header}"
        );
    }
    Ok(())
}

#[test]
fn accepts_utf8_json_bodies() -> Result<(), Box<dyn std::error::Error>> {
    validate_content_type(r#"application/scim+json; charset="UTF-8""#)?;
    validate_content_type("application/json")?;
    validate_content_type(r#"application/json;charset="utf\-8""#)?;
    assert_eq!(
        validate_content_type(r#"application/json; charset="latin1""#)
            .err()
            .ok_or("expected unsupported charset")?
            .status()
            .as_u16(),
        415
    );
    Ok(())
}

#[test]
fn classifies_accept_syntax_separately_from_valid_incompatibility(
) -> Result<(), Box<dyn std::error::Error>> {
    let incompatible = negotiate_scim_media_type(Some("text/plain"))
        .err()
        .ok_or("expected incompatible Accept error")?;
    assert_eq!(incompatible.status().as_u16(), 406);
    assert_eq!(incompatible.scim_type(), None);

    let malformed = negotiate_scim_media_type(Some("application/scim+json; q=not-a-number"))
        .err()
        .ok_or("expected malformed Accept error")?;
    assert_eq!(malformed.status().as_u16(), 400);
    assert_eq!(malformed.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        malformed,
        ScimError::Http(HttpError::Float {
            field: HttpField::AcceptQuality,
            phase: HttpPhase::Parse,
            origin: HttpOrigin::Request,
            ..
        })
    ));

    let invalid_header = negotiate_scim_media_type(Some("text/plain\r\nX: secret"))
        .err()
        .ok_or("expected invalid Accept header")?;
    assert_eq!(invalid_header.status().as_u16(), 400);
    assert!(matches!(
        invalid_header,
        ScimError::Http(HttpError::HeaderValue {
            header: HttpHeader::Accept,
            phase: HttpPhase::Parse,
            origin: HttpOrigin::Request,
            ..
        })
    ));
    Ok(())
}

#[test]
fn parses_async_prefer_header_values() -> Result<(), Box<dyn std::error::Error>> {
    let absent = ScimAsyncPreference::parse(None)?;
    assert!(!absent.respond_async);

    let preference = ScimAsyncPreference::parse(Some("respond-async, wait=30, handling=lenient"))?;
    assert!(preference.respond_async);
    assert_eq!(preference.wait, Some(30));
    assert_eq!(preference.extensions, ["handling=lenient"]);
    Ok(())
}

#[test]
fn prefer_keeps_the_first_value_per_name() -> Result<(), ScimError> {
    let preference = ScimAsyncPreference::parse(Some("wait=10, wait=20, Foo=a, foo=b"))?;
    assert_eq!(preference.wait, Some(10));
    assert_eq!(preference.extensions, ["Foo=a"]);
    Ok(())
}

#[test]
fn prefer_keeps_quoted_delimiters_inside_extensions() -> Result<(), ScimError> {
    let extension = r#"foo="a, respond-async, b"; note="c\", wait=1, d""#;
    let header = format!(r#"{extension}, wait=10; priority=high"#);
    let preference = ScimAsyncPreference::parse(Some(&header))?;
    assert!(!preference.respond_async);
    assert_eq!(preference.extensions, [extension]);
    assert_eq!(preference.wait, Some(10));
    Ok(())
}

#[test]
fn prefer_ignores_unsupported_async_values_across_lines() -> Result<(), ScimError> {
    let mut headers = http::HeaderMap::new();
    headers.append(
        "prefer",
        http::HeaderValue::from_static("respond-async=false, wait=soon"),
    );
    headers.append(
        "prefer",
        http::HeaderValue::from_static("respond-async, wait=5"),
    );
    assert_eq!(
        ScimAsyncPreference::from_headers(&headers)?,
        ScimAsyncPreference::default()
    );

    let empty = ScimAsyncPreference::parse(Some(r#"respond-async="""#))?;
    assert!(empty.respond_async);
    Ok(())
}

#[test]
fn parses_async_prefer_values_from_header_map() -> Result<(), Box<dyn std::error::Error>> {
    let mut headers = http::HeaderMap::new();
    headers.append(
        http::HeaderName::from_static("prefer"),
        http::HeaderValue::from_static("RESPOND-ASYNC, WAIT=5, Foo=a"),
    );
    headers.append(
        http::HeaderName::from_static("prefer"),
        http::HeaderValue::from_static("wait=6, foo=b, bar"),
    );

    let preference = ScimAsyncPreference::from_headers(&headers)?;

    assert!(preference.respond_async);
    assert_eq!(preference.wait, Some(5));
    assert_eq!(preference.extensions, ["Foo=a", "bar"]);
    Ok(())
}

#[test]
fn preserves_prefer_header_sources_and_redacts_wire_detail(
) -> Result<(), Box<dyn std::error::Error>> {
    let binary = http::HeaderValue::from_bytes(b"\xff")?;
    let mut headers = http::HeaderMap::new();
    headers.append(http::HeaderName::from_static("prefer"), binary);
    let error = ScimAsyncPreference::from_headers(&headers)
        .err()
        .ok_or("expected non-text Prefer header error")?;
    assert!(matches!(
        error,
        ScimError::Http(HttpError::HeaderToStr {
            header: HttpHeader::Prefer,
            phase: HttpPhase::Parse,
            origin: HttpOrigin::Request,
            ..
        })
    ));

    let sentinel = "respond-async\r\nX-Sentinel: secret";
    let error = ScimAsyncPreference::parse(Some(sentinel))
        .err()
        .ok_or("expected malformed Prefer header error")?;
    let wire = serde_json::to_string(&error.to_error_response())?;
    assert_eq!(error.status().as_u16(), 400);
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(!wire.contains("X-Sentinel"));
    assert!(!wire.contains("secret"));
    Ok(())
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
        headers.get("set-txn").and_then(|value| value.to_str().ok()),
        Some("734f0614e3274f288f93ac74119dcf78")
    );
    assert_eq!(
        headers
            .get("preference-applied")
            .and_then(|value| value.to_str().ok()),
        Some("respond-async")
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
fn rejects_invalid_async_accepted_response_metadata() -> Result<(), Box<dyn std::error::Error>> {
    for result in [
        ScimAsyncAcceptedResponse::new("", "/Users/123"),
        ScimAsyncAcceptedResponse::new("txn", ""),
        ScimAsyncAcceptedResponse::new("txn\r\nbad", "/Users/123"),
    ] {
        let error = result.err().ok_or("expected invalid output metadata")?;
        assert_eq!(error.status().as_u16(), 500);
        assert_eq!(error.scim_type(), None);
    }
    Ok(())
}

#[test]
fn builds_bulk_async_transaction_suffixes() -> Result<(), Box<dyn std::error::Error>> {
    let first = bulk_async_transaction_id("2d80e537a3f64622b0347b641ebc8f44", 0)?;
    let third = bulk_async_transaction_id("2d80e537a3f64622b0347b641ebc8f44", 2)?;

    assert_eq!(first, "2d80e537a3f64622b0347b641ebc8f44:0");
    assert_eq!(third, "2d80e537a3f64622b0347b641ebc8f44:2");
    let error = bulk_async_transaction_id("", 0)
        .err()
        .ok_or("expected invalid output transaction id")?;
    assert_eq!(error.status().as_u16(), 500);
    assert_eq!(error.scim_type(), None);
    Ok(())
}
