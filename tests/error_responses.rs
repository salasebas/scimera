use scim_rs::v2::{ErrorResponse, ScimError, ScimStatus, ScimType, ERROR_SCHEMA};
use serde_json::json;

#[test]
fn scim_type_wire_strings_roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        ("invalidFilter", ScimType::InvalidFilter),
        ("invalidPath", ScimType::InvalidPath),
        ("invalidValue", ScimType::InvalidValue),
        ("invalidVers", ScimType::InvalidVers),
        ("invalidSyntax", ScimType::InvalidSyntax),
        ("mutability", ScimType::Mutability),
        ("uniqueness", ScimType::Uniqueness),
        ("tooMany", ScimType::TooMany),
        ("noTarget", ScimType::NoTarget),
        ("invalidCursor", ScimType::InvalidCursor),
        ("expiredCursor", ScimType::ExpiredCursor),
        ("invalidCount", ScimType::InvalidCount),
        ("sensitive", ScimType::Sensitive),
    ];

    for (wire_value, expected) in cases {
        let actual = ScimType::parse(wire_value)
            .ok_or_else(|| std::io::Error::other(format!("missing scimType {wire_value}")))?;
        assert_eq!(actual, expected);
        assert_eq!(actual.as_str(), wire_value);
    }
    Ok(())
}

#[test]
fn serializes_status_as_string() -> Result<(), Box<dyn std::error::Error>> {
    let response = ScimError::invalid_filter("Invalid filter syntax").to_error_response();
    let value = serde_json::to_value(response)?;

    assert_eq!(value["status"], "400");
    assert_eq!(value["scimType"], "invalidFilter");
    assert_eq!(value["detail"], "Invalid filter syntax");
    Ok(())
}

#[test]
fn error_response_validation_rejects_bad_shape() -> Result<(), Box<dyn std::error::Error>> {
    ScimError::invalid_filter("Invalid filter syntax")
        .to_error_response()
        .validate()?;

    let extra_schema = ErrorResponse {
        schemas: vec![ERROR_SCHEMA.to_owned(), "urn:example:extra".to_owned()],
        status: "400".to_owned(),
        scim_type: Some(ScimType::InvalidFilter.as_str().to_owned()),
        detail: Some("bad filter".to_owned()),
    };
    assert_eq!(
        extra_schema
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected extra schema error"))?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let bad_status = ErrorResponse {
        schemas: vec![ERROR_SCHEMA.to_owned()],
        status: "not-a-status".to_owned(),
        scim_type: None,
        detail: Some("bad status".to_owned()),
    };
    assert_eq!(
        bad_status
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected bad status error"))?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let bad_type = ErrorResponse {
        schemas: vec![ERROR_SCHEMA.to_owned()],
        status: "400".to_owned(),
        scim_type: Some("notAType".to_owned()),
        detail: Some("bad type".to_owned()),
    };
    assert_eq!(
        bad_type
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected bad scimType error"))?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );
    Ok(())
}

#[test]
fn error_response_allows_missing_detail() -> Result<(), Box<dyn std::error::Error>> {
    let response: ErrorResponse = serde_json::from_value(json!({
        "schemas": [ERROR_SCHEMA],
        "status": "400",
        "scimType": "invalidFilter"
    }))?;

    response.validate()?;
    assert_eq!(response.detail, None);
    Ok(())
}

#[test]
fn error_response_skips_missing_detail_when_serializing() -> Result<(), Box<dyn std::error::Error>>
{
    let response = ErrorResponse {
        schemas: vec![ERROR_SCHEMA.to_owned()],
        status: "400".to_owned(),
        scim_type: Some(ScimType::InvalidFilter.as_str().to_owned()),
        detail: None,
    };

    let value = serde_json::to_value(response)?;

    assert!(value.get("detail").is_none());
    Ok(())
}

#[test]
fn cursor_scim_types_map_to_error_response() -> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        (ScimType::InvalidCursor, "cursor has invalid characters"),
        (ScimType::ExpiredCursor, "cursor has expired"),
    ];

    for (scim_type, detail) in cases {
        let response =
            ScimError::new(ScimStatus::BAD_REQUEST, Some(scim_type), detail).to_error_response();

        assert_eq!(response.status, "400");
        assert_eq!(response.scim_type.as_deref(), Some(scim_type.as_str()));
        assert_eq!(response.detail.as_deref(), Some(detail));
        response.validate()?;
    }
    Ok(())
}

#[test]
fn scim_error_constructors_map_to_status_type_and_detail() -> Result<(), Box<dyn std::error::Error>>
{
    let cases = [
        (
            "new",
            ScimError::new(ScimStatus::UNAUTHORIZED, None, "custom detail"),
            ScimStatus::UNAUTHORIZED,
            None,
        ),
        (
            "invalid_filter",
            ScimError::invalid_filter("invalid filter detail"),
            ScimStatus::BAD_REQUEST,
            Some(ScimType::InvalidFilter),
        ),
        (
            "invalid_path",
            ScimError::invalid_path("invalid path detail"),
            ScimStatus::BAD_REQUEST,
            Some(ScimType::InvalidPath),
        ),
        (
            "invalid_value",
            ScimError::invalid_value("invalid value detail"),
            ScimStatus::BAD_REQUEST,
            Some(ScimType::InvalidValue),
        ),
        (
            "invalid_syntax",
            ScimError::invalid_syntax("invalid syntax detail"),
            ScimStatus::BAD_REQUEST,
            Some(ScimType::InvalidSyntax),
        ),
        (
            "mutability",
            ScimError::mutability("mutability detail"),
            ScimStatus::BAD_REQUEST,
            Some(ScimType::Mutability),
        ),
        (
            "uniqueness",
            ScimError::uniqueness("uniqueness detail"),
            ScimStatus::CONFLICT,
            Some(ScimType::Uniqueness),
        ),
        (
            "too_many",
            ScimError::too_many("too many detail"),
            ScimStatus::BAD_REQUEST,
            Some(ScimType::TooMany),
        ),
        (
            "not_found",
            ScimError::not_found("not found detail"),
            ScimStatus::NOT_FOUND,
            None,
        ),
        (
            "conflict",
            ScimError::conflict("conflict detail"),
            ScimStatus::CONFLICT,
            None,
        ),
        (
            "no_target",
            ScimError::no_target("no target detail"),
            ScimStatus::BAD_REQUEST,
            Some(ScimType::NoTarget),
        ),
        (
            "sensitive",
            ScimError::sensitive("sensitive detail"),
            ScimStatus::FORBIDDEN,
            Some(ScimType::Sensitive),
        ),
        (
            "internal",
            ScimError::internal("internal detail"),
            ScimStatus::INTERNAL_SERVER_ERROR,
            None,
        ),
    ];

    for (name, error, expected_status, expected_type) in cases {
        assert_eq!(error.status(), expected_status, "{name}");
        assert_eq!(error.scim_type(), expected_type, "{name}");

        let response = error.to_error_response();
        assert_eq!(response.status, expected_status.to_string(), "{name}");
        assert_eq!(
            response.scim_type.as_deref(),
            expected_type.map(ScimType::as_str),
            "{name}"
        );
        assert_eq!(response.detail.as_deref(), Some(error.detail()), "{name}");
        response.validate()?;
    }
    Ok(())
}
