#[cfg(feature = "http")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use scim_rs::v2::{
        http::{
            bulk_async_transaction_id, evaluate_conditional_headers, validate_request_content_type,
            validate_scim_accept, ConditionalRequestDecision, ScimAsyncAcceptedResponse,
            ScimAsyncPreference, ScimHttpMethod, ScimHttpRequest, ScimHttpResponse,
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

    let current = ETag::strong("v1")?;
    let decision =
        evaluate_conditional_headers(ScimHttpMethod::Get, Some(r#""v1""#), None, Some(&current))
            .unwrap_or(ConditionalRequestDecision::PreconditionFailed);
    assert_eq!(decision, ConditionalRequestDecision::Proceed);

    let conflict =
        ScimHttpResponse::json(serde_json::json!({})).status(http::StatusCode::PRECONDITION_FAILED);
    assert_eq!(conflict.status, http::StatusCode::PRECONDITION_FAILED);

    let async_preference = ScimAsyncPreference::parse(Some("respond-async, wait=10"))?;
    assert!(async_preference.is_async_requested());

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
