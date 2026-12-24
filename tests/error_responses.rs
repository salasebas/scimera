use std::error::Error as _;

#[cfg(feature = "http")]
use scimera::v2::error::HttpError;
use scimera::v2::error::{
    BulkError, FilterError, InternalError, JsonError, MutabilityError, OperationContext,
    PatchError, PathError, ProtocolError, RedactedJsonError, ResourceError, SchemaError,
    SearchError, SensitiveError, ServiceError, UniquenessScope,
};
use scimera::v2::{ErrorResponse, ScimError, ScimStatus, ScimType, ERROR_SCHEMA};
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
        assert_eq!(wire_value.parse::<ScimType>()?, expected);
    }
    Ok(())
}

#[test]
fn core_semantic_errors_follow_the_protocol_matrix() -> Result<(), Box<dyn std::error::Error>> {
    let context = || OperationContext::new(0, "replace");
    let decode_source = serde_json::from_str::<serde_json::Value>("{")
        .err()
        .ok_or_else(|| std::io::Error::other("expected malformed JSON"))?;
    let cases: Vec<(&str, ScimError, u16, Option<ScimType>)> = vec![
        (
            "filter",
            FilterError::Malformed {
                position: 4,
                diagnostic: "raw-filter-sentinel".to_owned(),
            }
            .into(),
            400,
            Some(ScimType::InvalidFilter),
        ),
        (
            "path",
            PathError::Empty.into(),
            400,
            Some(ScimType::InvalidPath),
        ),
        (
            "invalid value",
            SchemaError::InvalidValue {
                path: "userName".to_owned(),
            }
            .into(),
            400,
            Some(ScimType::InvalidValue),
        ),
        (
            "malformed JSON",
            JsonError::Decode {
                target: "SearchRequest".to_owned(),
                source: decode_source.into(),
            }
            .into(),
            400,
            Some(ScimType::InvalidSyntax),
        ),
        (
            "version mismatch",
            ProtocolError::VersionMismatch {
                actual: "sentinel-version".to_owned(),
            }
            .into(),
            400,
            Some(ScimType::InvalidVers),
        ),
        (
            "mutability",
            SchemaError::Mutability(MutabilityError::ReadOnly {
                path: "id".to_owned(),
            })
            .into(),
            400,
            Some(ScimType::Mutability),
        ),
        (
            "uniqueness",
            ServiceError::Uniqueness {
                attribute: "userName".to_owned(),
                scope: UniquenessScope::Server,
            }
            .into(),
            409,
            Some(ScimType::Uniqueness),
        ),
        (
            "bounded parser",
            FilterError::LimitExceeded {
                actual: 11,
                maximum: 10,
            }
            .into(),
            400,
            Some(ScimType::TooMany),
        ),
        (
            "bulk operations",
            BulkError::OperationLimit {
                actual: 11,
                maximum: 10,
            }
            .into(),
            413,
            None,
        ),
        (
            "bulk payload",
            BulkError::PayloadLimit {
                actual: 1025,
                maximum: 1024,
            }
            .into(),
            413,
            None,
        ),
        (
            "PATCH target",
            PatchError::NoTarget { context: context() }.into(),
            400,
            Some(ScimType::NoTarget),
        ),
        (
            "invalid cursor",
            SearchError::InvalidCursor.into(),
            400,
            Some(ScimType::InvalidCursor),
        ),
        (
            "expired cursor",
            SearchError::ExpiredCursor.into(),
            400,
            Some(ScimType::ExpiredCursor),
        ),
        (
            "invalid count",
            SearchError::InvalidCount {
                actual: 201,
                maximum: 200,
            }
            .into(),
            400,
            Some(ScimType::InvalidCount),
        ),
        (
            "sensitive output",
            ResourceError::Sensitive(SensitiveError::Output {
                path: "password".to_owned(),
            })
            .into(),
            403,
            Some(ScimType::Sensitive),
        ),
        (
            "missing resource",
            ServiceError::NotFound {
                resource: "User".to_owned(),
            }
            .into(),
            404,
            None,
        ),
        (
            "resource conflict",
            ServiceError::Conflict {
                resource: "User".to_owned(),
            }
            .into(),
            409,
            None,
        ),
        (
            "internal",
            InternalError::Invariant {
                diagnostic: "backend-message-sentinel".to_owned(),
            }
            .into(),
            500,
            None,
        ),
    ];

    for (name, error, expected_status, expected_type) in cases {
        assert_eq!(error.status().as_u16(), expected_status, "{name}");
        assert_eq!(error.scim_type(), expected_type, "{name}");
        let response = ErrorResponse::from(&error);
        assert_eq!(response.status, expected_status.to_string(), "{name}");
        assert_eq!(
            response.scim_type.as_deref(),
            expected_type.map(ScimType::as_str),
            "{name}"
        );
        response.validate()?;
    }
    Ok(())
}

#[cfg(feature = "http")]
#[test]
fn http_media_errors_follow_the_protocol_matrix() {
    let cases = [
        (ScimError::from(HttpError::NotAcceptable), 406),
        (ScimError::from(HttpError::UnsupportedMediaType), 415),
    ];

    for (error, status) in cases {
        assert_eq!(error.status().as_u16(), status);
        assert_eq!(error.scim_type(), None);
    }
}

#[test]
fn protocol_reason_preserves_structure_but_redacts_wire_detail() {
    let error = ScimError::from(ProtocolError::UnknownScimType {
        actual: "token-sentinel".to_owned(),
    });

    assert!(matches!(
        error,
        ScimError::Protocol(ProtocolError::UnknownScimType { ref actual })
            if actual == "token-sentinel"
    ));
    assert!(!error.public_detail().contains("token-sentinel"));
    assert!(!error
        .to_error_response()
        .detail
        .as_deref()
        .unwrap_or_default()
        .contains("token-sentinel"));
}

#[test]
fn json_source_keeps_category_and_position_but_not_the_serde_error(
) -> Result<(), Box<dyn std::error::Error>> {
    let source = serde_json::from_str::<serde_json::Value>("{source-sentinel")
        .err()
        .ok_or_else(|| std::io::Error::other("expected malformed JSON"))?;
    let (line, column) = (source.line(), source.column());
    let error = ScimError::from(JsonError::Decode {
        target: "Resource".to_owned(),
        source: source.into(),
    });

    let mut source = error.source();
    let mut found_redacted_source = false;
    while let Some(current) = source {
        assert!(!current.is::<serde_json::Error>());
        found_redacted_source |= current.is::<RedactedJsonError>();
        source = current.source();
    }
    assert!(found_redacted_source);
    assert!(matches!(
        &error,
        ScimError::Json(JsonError::Decode { target, source })
            if target == "Resource"
                && source.category() == serde_json::error::Category::Syntax
                && source.line() == Some(line)
                && source.column() == Some(column)
    ));
    assert_eq!(error.public_detail(), "The request document is malformed.");
    let wire = serde_json::to_string(&ErrorResponse::from(&error))?;
    assert!(!wire.contains("Resource"));
    Ok(())
}

#[test]
fn try_new_keeps_raw_adapter_escape_hatch_but_rejects_success_status(
) -> Result<(), Box<dyn std::error::Error>> {
    let response = ErrorResponse::try_new(401, None, "authenticate")?;

    assert_eq!(response.status, "401");
    assert!(matches!(
        ErrorResponse::try_new(200, None, "not an error"),
        Err(ScimError::Protocol(ProtocolError::InvalidStatusCode {
            actual: 200
        }))
    ));
    Ok(())
}

#[test]
fn internal_diagnostics_are_always_redacted() -> Result<(), Box<dyn std::error::Error>> {
    let error = ScimError::from(InternalError::Resource {
        diagnostic: "backend-message-sentinel".to_owned(),
    });

    assert!(matches!(
        &error,
        ScimError::Internal(InternalError::Resource { diagnostic })
            if diagnostic == "backend-message-sentinel"
    ));
    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(error.public_detail(), "An internal server error occurred.");
    assert!(
        !serde_json::to_string(&error.to_error_response())?.contains("backend-message-sentinel")
    );
    Ok(())
}

#[test]
fn server_context_overrides_nested_request_classification() {
    let nested = ScimError::from(FilterError::Malformed {
        position: 0,
        diagnostic: "raw-filter-sentinel".to_owned(),
    });
    let delegated = ScimError::from(PatchError::Operation {
        context: OperationContext::new(1, "replace"),
        source: Box::new(nested),
    });
    assert_eq!(delegated.status(), ScimStatus::BAD_REQUEST);
    assert_eq!(delegated.scim_type(), Some(ScimType::InvalidFilter));

    let nested = ScimError::from(FilterError::Malformed {
        position: 0,
        diagnostic: "raw-filter-sentinel".to_owned(),
    });
    let output_owned = ScimError::from(PatchError::ExistingResource {
        context: OperationContext::new(1, "replace"),
        source: Box::new(nested),
    });
    assert_eq!(output_owned.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(output_owned.scim_type(), None);
    assert_eq!(
        output_owned.public_detail(),
        "An internal server error occurred."
    );
}

#[test]
fn patch_typed_encode_and_invariant_failures_are_internal_and_redacted(
) -> Result<(), Box<dyn std::error::Error>> {
    let serde_source = serde_json::from_str::<serde_json::Value>("{typed-encode-sentinel")
        .err()
        .ok_or_else(|| std::io::Error::other("expected malformed JSON"))?;
    let typed_encode = ScimError::from(PatchError::TypedEncode {
        source: Box::new(
            JsonError::Decode {
                target: "typed-encode-sentinel".to_owned(),
                source: serde_source.into(),
            }
            .into(),
        ),
    });
    assert_eq!(typed_encode.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(typed_encode.scim_type(), None);
    assert!(!serde_json::to_string(&typed_encode.to_error_response())?
        .contains("typed-encode-sentinel"));

    let invariant = ScimError::from(PatchError::Invariant {
        context: OperationContext::new(2, "add"),
        source: Box::new(
            InternalError::Invariant {
                diagnostic: "patch-invariant-sentinel".to_owned(),
            }
            .into(),
        ),
    });
    assert_eq!(invariant.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(invariant.scim_type(), None);
    assert!(!serde_json::to_string(&invariant.to_error_response())?
        .contains("patch-invariant-sentinel"));
    Ok(())
}

#[test]
fn schema_registry_fault_is_internal() {
    let error = ScimError::from(SchemaError::RegistryFault {
        subject: "registry-sentinel".to_owned(),
    });

    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(error.scim_type(), None);
    assert!(!error.public_detail().contains("registry-sentinel"));
}

#[test]
fn raw_error_response_rejects_invalid_and_contradictory_protocol_fields() {
    let cases = [
        ErrorResponse {
            schemas: vec![ERROR_SCHEMA.to_owned()],
            status: "200".to_owned(),
            scim_type: None,
            detail: None,
        },
        ErrorResponse {
            schemas: vec![ERROR_SCHEMA.to_owned()],
            status: "500".to_owned(),
            scim_type: Some("invalidFilter".to_owned()),
            detail: None,
        },
        ErrorResponse {
            schemas: vec!["urn:example:wrong".to_owned()],
            status: "400".to_owned(),
            scim_type: None,
            detail: None,
        },
        ErrorResponse {
            schemas: vec![ERROR_SCHEMA.to_owned()],
            status: "not-a-status".to_owned(),
            scim_type: None,
            detail: None,
        },
        ErrorResponse {
            schemas: vec![ERROR_SCHEMA.to_owned()],
            status: "400".to_owned(),
            scim_type: Some("not-a-type".to_owned()),
            detail: None,
        },
    ];

    for response in cases {
        assert!(response.validate().is_err());
    }
}

#[test]
fn contradictory_standard_type_has_typed_protocol_reason() -> Result<(), Box<dyn std::error::Error>>
{
    let response = ErrorResponse {
        schemas: vec![ERROR_SCHEMA.to_owned()],
        status: "500".to_owned(),
        scim_type: Some("invalidFilter".to_owned()),
        detail: None,
    };
    let error = response
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected contradiction"))?;

    assert!(matches!(
        error,
        ScimError::Protocol(ProtocolError::ContradictoryStatusType {
            status: 500,
            scim_type: ScimType::InvalidFilter,
        })
    ));
    Ok(())
}

#[test]
fn error_response_wire_shape_is_unchanged() -> Result<(), Box<dyn std::error::Error>> {
    let response = ErrorResponse::from(&ScimError::from(FilterError::Malformed {
        position: 1,
        diagnostic: "sentinel".to_owned(),
    }));
    let value = serde_json::to_value(response)?;

    assert_eq!(
        value,
        json!({
            "schemas": [ERROR_SCHEMA],
            "status": "400",
            "scimType": "invalidFilter",
            "detail": "The filter is invalid."
        })
    );
    Ok(())
}

#[test]
fn raw_error_response_still_allows_adapter_owned_status_without_type(
) -> Result<(), Box<dyn std::error::Error>> {
    let response = ErrorResponse::new(ScimStatus::UNAUTHORIZED, None, "authenticate");

    response.validate()?;
    assert_eq!(response.status, "401");
    assert_eq!(response.detail.as_deref(), Some("authenticate"));
    Ok(())
}
