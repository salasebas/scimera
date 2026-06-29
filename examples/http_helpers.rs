#[cfg(feature = "http")]
fn main() {
    use scim_rs::v2::{
        http::{evaluate_conditional_headers, ConditionalRequestDecision, ScimHttpResponse},
        ETag,
    };

    let response = scim_rs::v2::http::ScimHttpResponse::json(serde_json::json!({"ok": true}))
        .status(http::StatusCode::OK)
        .content_type_scim_json();

    assert_eq!(response.content_type, scim_rs::v2::SCIM_JSON_CONTENT_TYPE);

    let current = ETag::weak("v1");
    let decision = evaluate_conditional_headers(Some(r#"W/"v1""#), None, Some(&current))
        .unwrap_or(ConditionalRequestDecision::PreconditionFailed);
    assert_eq!(decision, ConditionalRequestDecision::Proceed);

    let conflict =
        ScimHttpResponse::json(serde_json::json!({})).status(http::StatusCode::PRECONDITION_FAILED);
    assert_eq!(conflict.status, http::StatusCode::PRECONDITION_FAILED);
}

#[cfg(not(feature = "http"))]
fn main() {}
