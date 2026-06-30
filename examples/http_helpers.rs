#[cfg(feature = "http")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use scim_rs::v2::{
        http::{
            evaluate_conditional_headers, validate_request_content_type, validate_scim_accept,
            ConditionalRequestDecision, ScimHttpMethod, ScimHttpRequest, ScimHttpResponse,
        },
        ETag,
    };

    let request = ScimHttpRequest::from_parts(
        ScimHttpMethod::Get,
        "/Users",
        Some("attributes=userName&startIndex=1&count=10".to_owned()),
    )?;
    assert!(request.list_query.is_some());

    validate_request_content_type(ScimHttpMethod::Patch, Some("application/scim+json"))?;
    validate_scim_accept("application/scim+json, application/json")?;

    let response = scim_rs::v2::http::ScimHttpResponse::json(serde_json::json!({"ok": true}))
        .status(http::StatusCode::OK)
        .content_type_scim_json();

    assert_eq!(response.content_type, scim_rs::v2::SCIM_JSON_CONTENT_TYPE);

    let current = ETag::weak("v1")?;
    let decision = evaluate_conditional_headers(Some(r#"W/"v1""#), None, Some(&current))
        .unwrap_or(ConditionalRequestDecision::PreconditionFailed);
    assert_eq!(decision, ConditionalRequestDecision::Proceed);

    let conflict =
        ScimHttpResponse::json(serde_json::json!({})).status(http::StatusCode::PRECONDITION_FAILED);
    assert_eq!(conflict.status, http::StatusCode::PRECONDITION_FAILED);
    Ok(())
}

#[cfg(not(feature = "http"))]
fn main() {}
