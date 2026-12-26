#![cfg(feature = "http")]

use scimera::v2::http::CurrentResource::Tagged;
use scimera::v2::{
    error::{HttpError, HttpField, HttpOrigin, HttpPhase},
    http::{
        ConditionalHeaders, ConditionalRequestDecision, CurrentResource, IfMatchPolicy,
        ScimHttpMethod,
    },
    ETag, ScimError, ScimType,
};

fn evaluate(
    method: ScimHttpMethod,
    if_match: Option<&str>,
    if_none_match: Option<&str>,
    current: CurrentResource<'_>,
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
    let decision = evaluate(ScimHttpMethod::Get, Some(r#""v1""#), None, Tagged(&current))?;

    assert_eq!(decision, ConditionalRequestDecision::Proceed);
    assert_eq!(decision.status(), None);
    Ok(())
}

#[test]
fn if_match_weak_etag_fails_precondition() -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::weak("v1")?;
    let decision = evaluate(
        ScimHttpMethod::Get,
        Some(r#"W/"v1""#),
        None,
        Tagged(&current),
    )?;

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
    let decision = evaluate(
        ScimHttpMethod::Get,
        Some(r#"W/"v1""#),
        None,
        Tagged(&current),
    )?;

    assert_eq!(decision, ConditionalRequestDecision::PreconditionFailed);
    assert_eq!(
        decision.status(),
        Some(http::StatusCode::PRECONDITION_FAILED)
    );
    Ok(())
}

#[test]
fn if_match_mismatch_fails_precondition() -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::strong("v2")?;
    let decision = evaluate(ScimHttpMethod::Get, Some(r#""v1""#), None, Tagged(&current))?;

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
        evaluate(ScimHttpMethod::Get, Some("*"), None, Tagged(&current))?,
        ConditionalRequestDecision::Proceed
    );
    assert_eq!(
        evaluate(
            ScimHttpMethod::Get,
            Some("*"),
            None,
            CurrentResource::Missing
        )?,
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
        Tagged(&current),
    )?;

    assert_eq!(decision, ConditionalRequestDecision::NotModified);
    assert_eq!(decision.status(), Some(http::StatusCode::NOT_MODIFIED));
    Ok(())
}

#[test]
fn if_none_match_uses_weak_etag_comparison() -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::strong("v1")?;
    let decision = evaluate(
        ScimHttpMethod::Get,
        None,
        Some(r#"W/"v1""#),
        Tagged(&current),
    )?;

    assert_eq!(decision, ConditionalRequestDecision::NotModified);
    assert_eq!(decision.status(), Some(http::StatusCode::NOT_MODIFIED));
    Ok(())
}

#[test]
fn if_none_match_matching_head_returns_not_modified() -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::strong("v1")?;
    let decision = evaluate(
        ScimHttpMethod::Head,
        None,
        Some(r#""v1""#),
        Tagged(&current),
    )?;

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
            evaluate(method, None, Some(r#""v1""#), Tagged(&current))?,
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
        Tagged(&current),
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
fn etag_builds_header_value() -> Result<(), Box<dyn std::error::Error>> {
    let etag = ETag::weak("v1")?;
    let header = etag.to_header_value()?;

    assert_eq!(header, http::HeaderValue::from_static(r#"W/"v1""#));
    Ok(())
}

#[test]
fn empty_conditional_header_is_a_typed_request_error() -> Result<(), Box<dyn std::error::Error>> {
    let error = evaluate(
        ScimHttpMethod::Get,
        Some(" , "),
        None,
        CurrentResource::Missing,
    )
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

#[test]
fn commas_inside_tags_are_data() -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::strong("a,b")?;
    for value in [r#""a,b""#, r#""old", "a,b", "other""#] {
        assert_eq!(
            evaluate(ScimHttpMethod::Put, Some(value), None, Tagged(&current))?,
            ConditionalRequestDecision::Proceed
        );
        assert_eq!(
            evaluate(ScimHttpMethod::Get, None, Some(value), Tagged(&current))?,
            ConditionalRequestDecision::NotModified
        );
    }
    Ok(())
}

#[test]
fn wildcard_must_stand_alone() -> Result<(), Box<dyn std::error::Error>> {
    let current = ETag::strong("v1")?;
    for value in [r#""v1", *"#, r#"*, "v1""#, "*, *", "*,"] {
        for (if_match, if_none_match) in [(Some(value), None), (None, Some(value))] {
            let error = evaluate(
                ScimHttpMethod::Put,
                if_match,
                if_none_match,
                Tagged(&current),
            )
            .err()
            .ok_or("accepted a wildcard in a list")?;
            assert_eq!(error.status().as_u16(), 400);
        }
    }
    Ok(())
}

#[test]
fn untagged_resources_match_only_the_wildcard() -> Result<(), Box<dyn std::error::Error>> {
    use ConditionalRequestDecision::{NotModified, PreconditionFailed, Proceed};
    use CurrentResource::{Missing, Untagged};
    use ScimHttpMethod::{Get, Put};

    assert_eq!(evaluate(Put, Some(" *\t"), None, Untagged)?, Proceed);
    assert_eq!(evaluate(Get, None, Some("*"), Untagged)?, NotModified);
    assert_eq!(
        evaluate(Put, None, Some("*"), Untagged)?,
        PreconditionFailed
    );
    assert_eq!(evaluate(Put, None, Some("*"), Missing)?, Proceed);
    assert_eq!(
        evaluate(Put, Some(r#""*""#), None, Untagged)?,
        PreconditionFailed
    );
    assert_eq!(evaluate(Get, None, Some(r#""""#), Untagged)?, Proceed);
    Ok(())
}

#[test]
fn weak_if_match_opt_in_requires_identical_tags() -> Result<(), Box<dyn std::error::Error>> {
    use ConditionalRequestDecision::{PreconditionFailed, Proceed};

    let weak = ETag::weak_sha256(&"revision")?;
    let strong = ETag::strong(weak.value())?;
    let stale = ETag::weak("stale")?;
    for (supplied, current, expected) in [
        (&weak, &weak, Proceed),
        (&strong, &strong, Proceed),
        (&weak, &strong, PreconditionFailed),
        (&strong, &weak, PreconditionFailed),
        (&stale, &weak, PreconditionFailed),
    ] {
        let headers = ConditionalHeaders {
            if_match: Some(&supplied.to_string()),
            if_none_match: None,
        };
        assert_eq!(
            headers.evaluate_with_policy(
                ScimHttpMethod::Patch,
                Tagged(current),
                IfMatchPolicy::AllowIdenticalWeak
            )?,
            expected
        );
    }
    Ok(())
}

#[test]
fn malformed_lists_fail_even_after_a_match() -> Result<(), Box<dyn std::error::Error>> {
    let tag = ETag::strong("a,b")?;
    for value in [r#""a,b", *"#, r#""a,b", "open"#, r#""a,b" "next""#] {
        assert_eq!(
            evaluate(ScimHttpMethod::Put, Some(value), None, Tagged(&tag))
                .err()
                .ok_or("accepted malformed list")?
                .status()
                .as_u16(),
            400
        );
    }
    Ok(())
}

#[test]
fn both_headers_must_be_valid_before_preconditions_apply() -> Result<(), Box<dyn std::error::Error>>
{
    let tag = ETag::strong("v1")?;
    let headers = ConditionalHeaders {
        if_match: Some(r#""old""#),
        if_none_match: Some(r#""v1", *"#),
    };
    let error = headers
        .evaluate(ScimHttpMethod::Put, Tagged(&tag))
        .err()
        .ok_or("ignored invalid If-None-Match")?;
    assert_eq!(error.status().as_u16(), 400);
    Ok(())
}
