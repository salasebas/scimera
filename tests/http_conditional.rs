#![cfg(feature = "http")]

use scimera::v2::{
    error::{HttpError, HttpField, HttpOrigin, HttpPhase},
    http::{ConditionalHeaders, ConditionalRequestDecision, ScimHttpMethod},
    ETag, ScimError, ScimType,
};

fn evaluate(
    method: ScimHttpMethod,
    if_match: Option<&str>,
    if_none_match: Option<&str>,
    current: Option<&ETag>,
) -> Result<ConditionalRequestDecision, ScimError> {
    ConditionalHeaders {
        if_match,
        if_none_match,
    }
    .evaluate(method, current)
}

#[test]
fn if_match_with_strong_current_etag_allows_request() -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::strong("v1")?;
    let decision = evaluate(ScimHttpMethod::Get, Some(r#""v1""#), None, Some(&current))?;

    assert_eq!(decision, ConditionalRequestDecision::Proceed);
    assert_eq!(decision.status(), None);
    Ok(())
}

#[test]
fn if_match_weak_etag_fails_precondition() -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::weak("v1")?;
    let decision = evaluate(ScimHttpMethod::Get, Some(r#"W/"v1""#), None, Some(&current))?;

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
    let decision = evaluate(ScimHttpMethod::Get, Some(r#"W/"v1""#), None, Some(&current))?;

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
    let decision = evaluate(ScimHttpMethod::Get, Some(r#"W/"v1""#), None, Some(&current))?;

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
        evaluate(ScimHttpMethod::Get, Some("*"), None, Some(&current))?,
        ConditionalRequestDecision::Proceed
    );
    assert_eq!(
        evaluate(ScimHttpMethod::Get, Some("*"), None, None)?,
        ConditionalRequestDecision::PreconditionFailed
    );
    Ok(())
}

#[test]
fn if_none_match_with_current_etag_returns_not_modified() -> Result<(), Box<dyn std::error::Error>>
{
    let current = ETag::weak("v1")?;
    let decision = evaluate(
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
    let decision = evaluate(ScimHttpMethod::Get, None, Some(r#"W/"v1""#), Some(&current))?;

    assert_eq!(decision, ConditionalRequestDecision::NotModified);
    assert_eq!(decision.status(), Some(http::StatusCode::NOT_MODIFIED));
    Ok(())
}

#[test]
fn if_none_match_matching_head_returns_not_modified() -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::strong("v1")?;
    let decision = evaluate(ScimHttpMethod::Head, None, Some(r#""v1""#), Some(&current))?;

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
            evaluate(method, None, Some(r#""v1""#), Some(&current))?,
            ConditionalRequestDecision::PreconditionFailed,
            "{method:?}"
        );
    }
    Ok(())
}

#[test]
fn malformed_conditional_header_is_rejected() -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::weak("v1")?;
    let result = evaluate(
        ScimHttpMethod::Get,
        Some("not-an-etag"),
        None,
        Some(&current),
    );

    assert!(result.is_err());
    let headers = ConditionalHeaders {
        if_match: Some("not-an-etag"),
        if_none_match: None,
    };
    assert_eq!(
        format!("{headers:?}"),
        "ConditionalHeaders { if_match: Some([REDACTED]), if_none_match: None }"
    );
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
            evaluate(ScimHttpMethod::Get, Some(value), None, Some(&current)).is_err(),
            "{value:?} should be rejected"
        );
        assert!(
            evaluate(ScimHttpMethod::Get, None, Some(value), Some(&current)).is_err(),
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
fn empty_conditional_header_is_a_typed_request_error() -> Result<(), Box<dyn std::error::Error>> {
    let error = evaluate(ScimHttpMethod::Get, Some(" , "), None, None)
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
