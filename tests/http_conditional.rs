#![cfg(feature = "http")]

use scimera::v2::{
    error::{HttpError, HttpField, HttpOrigin, HttpPhase},
    http::{
        evaluate_conditional_headers, scim_json_content_type, ConditionalRequestDecision,
        ScimHttpMethod, ScimHttpResponse,
    },
    ETag, ScimError, ScimType,
};
use serde_json::json;

#[test]
fn if_match_with_strong_current_etag_allows_request() -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::strong("v1")?;
    let decision =
        evaluate_conditional_headers(ScimHttpMethod::Get, Some(r#""v1""#), None, Some(&current))?;

    assert_eq!(decision, ConditionalRequestDecision::Proceed);
    assert_eq!(decision.status(), None);
    Ok(())
}

#[test]
fn if_match_weak_etag_fails_precondition() -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::weak("v1")?;
    let decision =
        evaluate_conditional_headers(ScimHttpMethod::Get, Some(r#"W/"v1""#), None, Some(&current))?;

    assert_eq!(decision, ConditionalRequestDecision::PreconditionFailed);
    assert_eq!(
        decision.status(),
        Some(http::StatusCode::PRECONDITION_FAILED)
    );
    Ok(())
}

#[test]
fn weak_if_match_with_same_opaque_value_fails_precondition(
) -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::strong("v1")?;
    let decision =
        evaluate_conditional_headers(ScimHttpMethod::Get, Some(r#"W/"v1""#), None, Some(&current))?;

    assert_eq!(decision, ConditionalRequestDecision::PreconditionFailed);
    assert_eq!(
        decision.status(),
        Some(http::StatusCode::PRECONDITION_FAILED)
    );
    Ok(())
}

#[test]
fn if_match_mismatch_fails_precondition() -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::weak("v2")?;
    let decision =
        evaluate_conditional_headers(ScimHttpMethod::Get, Some(r#"W/"v1""#), None, Some(&current))?;

    assert_eq!(decision, ConditionalRequestDecision::PreconditionFailed);
    assert_eq!(
        decision.status(),
        Some(http::StatusCode::PRECONDITION_FAILED)
    );
    Ok(())
}

#[test]
fn if_match_wildcard_requires_existing_resource() -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::strong("v1")?;

    assert_eq!(
        evaluate_conditional_headers(ScimHttpMethod::Get, Some("*"), None, Some(&current))?,
        ConditionalRequestDecision::Proceed
    );
    assert_eq!(
        evaluate_conditional_headers(ScimHttpMethod::Get, Some("*"), None, None)?,
        ConditionalRequestDecision::PreconditionFailed
    );
    Ok(())
}

#[test]
fn if_none_match_with_current_etag_returns_not_modified() -> Result<(), Box<dyn std::error::Error>>
{
    let current = ETag::weak("v1")?;
    let decision = evaluate_conditional_headers(
        ScimHttpMethod::Get,
        None,
        Some(r#""other", W/"v1""#),
        Some(&current),
    )?;

    assert_eq!(decision, ConditionalRequestDecision::NotModified);
    assert_eq!(decision.status(), Some(http::StatusCode::NOT_MODIFIED));
    Ok(())
}

#[test]
fn if_none_match_uses_weak_etag_comparison() -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::strong("v1")?;
    let decision =
        evaluate_conditional_headers(ScimHttpMethod::Get, None, Some(r#"W/"v1""#), Some(&current))?;

    assert_eq!(decision, ConditionalRequestDecision::NotModified);
    assert_eq!(decision.status(), Some(http::StatusCode::NOT_MODIFIED));
    Ok(())
}

#[test]
fn if_none_match_matching_head_returns_not_modified() -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::strong("v1")?;
    let decision =
        evaluate_conditional_headers(ScimHttpMethod::Head, None, Some(r#""v1""#), Some(&current))?;

    assert_eq!(decision, ConditionalRequestDecision::NotModified);
    Ok(())
}

#[test]
fn if_none_match_matching_mutation_methods_fail_precondition(
) -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::strong("v1")?;

    for method in [
        ScimHttpMethod::Post,
        ScimHttpMethod::Put,
        ScimHttpMethod::Patch,
        ScimHttpMethod::Delete,
    ] {
        assert_eq!(
            evaluate_conditional_headers(method, None, Some(r#""v1""#), Some(&current))?,
            ConditionalRequestDecision::PreconditionFailed,
            "{method:?}"
        );
    }
    Ok(())
}

#[test]
fn malformed_conditional_header_is_rejected() -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::weak("v1")?;
    let result = evaluate_conditional_headers(
        ScimHttpMethod::Get,
        Some("not-an-etag"),
        None,
        Some(&current),
    );

    assert!(result.is_err());
    Ok(())
}

#[test]
fn conditional_headers_reject_control_characters() -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::weak("v1")?;

    for value in [
        "W/\"v1\rbad\"",
        "W/\"v1\nbad\"",
        "W/\"v1\r\nX: yes\"",
        "\rW/\"v1\"",
        "W/\"v1\"\n",
    ] {
        assert!(
            evaluate_conditional_headers(ScimHttpMethod::Get, Some(value), None, Some(&current))
                .is_err(),
            "{value:?} should be rejected"
        );
        assert!(
            evaluate_conditional_headers(ScimHttpMethod::Get, None, Some(value), Some(&current))
                .is_err(),
            "{value:?} should be rejected"
        );
    }
    Ok(())
}

#[test]
fn etag_builds_header_value() -> Result<(), Box<dyn std::error::Error>> {
    let etag = ETag::weak("v1")?;
    let header = etag.to_header_value()?;

    assert_eq!(header, http::HeaderValue::from_static(r#"W/"v1""#));
    Ok(())
}

#[test]
fn response_builder_sets_scim_json_shape() {
    let body = json!({"schemas": ["urn:ietf:params:scim:api:messages:2.0:ListResponse"]});
    let response = ScimHttpResponse::json(body.clone())
        .status(http::StatusCode::CREATED)
        .content_type_scim_json();

    assert_eq!(response.status, http::StatusCode::CREATED);
    assert_eq!(response.content_type, scim_json_content_type());
    assert_eq!(response.content_type, scimera::v2::SCIM_JSON_CONTENT_TYPE);
    assert_eq!(response.body, body);
}

#[test]
fn response_builder_rejects_invalid_numeric_status() -> Result<(), Box<dyn std::error::Error>> {
    let response = ScimHttpResponse::json(json!({"ok": true})).try_status(201)?;
    assert_eq!(response.status, http::StatusCode::CREATED);

    let error = ScimHttpResponse::json(json!({"ok": false}))
        .try_status(99)
        .err()
        .ok_or("expected invalid output status")?;
    assert_eq!(error.status().as_u16(), 500);
    assert_eq!(error.scim_type(), None);
    assert!(matches!(
        error,
        ScimError::Http(HttpError::StatusCode {
            field: HttpField::ResponseStatus,
            phase: HttpPhase::Build,
            origin: HttpOrigin::Output,
            ..
        })
    ));
    Ok(())
}

#[test]
fn empty_conditional_header_is_a_typed_request_error() -> Result<(), Box<dyn std::error::Error>> {
    let error = evaluate_conditional_headers(ScimHttpMethod::Get, Some(" , "), None, None)
        .err()
        .ok_or("expected empty If-Match error")?;

    assert_eq!(error.status().as_u16(), 400);
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Http(HttpError::InvalidField {
            field: HttpField::ConditionalHeader(_),
            phase: HttpPhase::Validate,
            origin: HttpOrigin::Request,
        })
    ));
    Ok(())
}
