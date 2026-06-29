use scim_rs::v2::{ErrorResponse, ScimError, ScimType, ERROR_SCHEMA};

#[test]
fn serializes_status_as_string() -> Result<(), Box<dyn std::error::Error>> {
    let response = ScimError::invalid_filter("Invalid filter syntax").to_error_response();
    let value = serde_json::to_value(response)?;

    assert_eq!(value["status"], "400");
    assert_eq!(value["scimType"], "invalidFilter");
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
        detail: "bad filter".to_owned(),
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
        detail: "bad status".to_owned(),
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
        detail: "bad type".to_owned(),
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
