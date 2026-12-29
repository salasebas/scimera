#[cfg(feature = "http")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use scimera::v2::{
        http::{
            bulk_async_transaction_id, negotiate_scim_media_type, validate_request_content_type,
            BodyPresence, ConditionalHeaders, ConditionalRequestDecision, CurrentResource,
            ScimAsyncAcceptedResponse, ScimAsyncPreference, ScimHttpMethod,
        },
        ETag, Scim, ScimError,
    };

    let request = Scim::default().http_request(
        ScimHttpMethod::Get,
        "/Users",
        Some("attributes=userName&startIndex=1&count=10"),
    )?;
    assert!(request.list_query.is_some());

    validate_request_content_type(BodyPresence::Absent, Some("text/plain"))?;
    let selected = negotiate_scim_media_type(Some("application/scim+json;q=0, */*"))?;
    let response = http::Response::builder()
        .header(http::header::CONTENT_TYPE, selected)
        .header(http::header::VARY, "Accept")
        .body("{}")?;
    assert_eq!(
        response.headers()[http::header::CONTENT_TYPE],
        "application/json"
    );

    let headers = ConditionalHeaders {
        if_match: Some(r#""v1""#),
        ..ConditionalHeaders::default()
    };
    let current = ETag::strong("v1")?;
    assert_eq!(
        headers.evaluate(ScimHttpMethod::Put, CurrentResource::Tagged(&current))?,
        ConditionalRequestDecision::Proceed
    );

    let changed = ETag::strong("v2")?;
    let decision = headers.evaluate(ScimHttpMethod::Put, CurrentResource::Tagged(&changed))?;
    assert_eq!(decision, ConditionalRequestDecision::PreconditionFailed);
    let (parts, body) = ScimError::precondition_failed()
        .to_http_response()
        .into_parts();
    assert_eq!(parts.status, http::StatusCode::PRECONDITION_FAILED);
    assert_eq!(body.status, "412");
    println!("HTTP {}\n{}", parts.status, body.to_json_string()?);

    let preference = ScimAsyncPreference::parse(Some("respond-async, wait=10"))?;
    assert!(preference.respond_async);

    let accepted = ScimAsyncAcceptedResponse::new(
        "734f0614e3274f288f93ac74119dcf78",
        "/Users/2819c223-7f76-453a-919d-413861904646",
    )?;
    assert_eq!(accepted.status, http::StatusCode::ACCEPTED);
    assert!(accepted.body().is_empty());

    let bulk_operation_txn = bulk_async_transaction_id("734f0614e3274f288f93ac74119dcf78", 0)?;
    assert_eq!(bulk_operation_txn, "734f0614e3274f288f93ac74119dcf78:0");
    Ok(())
}

#[cfg(not(feature = "http"))]
fn main() {}
