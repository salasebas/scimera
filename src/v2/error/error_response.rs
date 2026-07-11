//! Standard SCIM ErrorResponse body.

use crate::v2::{
    constants::ERROR_SCHEMA, resource::schemas::validate_message_schema, ScimError, ScimStatus,
    ScimType,
};

/// Serializable SCIM error response.
#[derive(Debug, Clone, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct ErrorResponse {
    /// SCIM Error schema URN.
    pub schemas: Vec<String>,
    /// HTTP status serialized as a string per RFC 7644.
    pub status: String,
    /// Optional SCIM error type.
    #[serde(rename = "scimType", skip_serializing_if = "Option::is_none")]
    pub scim_type: Option<String>,
    /// Optional human-readable error detail.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl ErrorResponse {
    /// Creates an error response.
    #[must_use]
    pub fn new(status: ScimStatus, scim_type: Option<ScimType>, detail: impl Into<String>) -> Self {
        Self {
            schemas: vec![ERROR_SCHEMA.to_owned()],
            status: status.to_string(),
            scim_type: scim_type.map(|value| value.as_str().to_owned()),
            detail: Some(detail.into()),
        }
    }

    /// Creates an error response from a numeric HTTP status code.
    ///
    /// # Errors
    ///
    /// Returns an error when `status` is not in the HTTP error status range
    /// `400..=599`.
    pub fn try_new(
        status: u16,
        scim_type: Option<ScimType>,
        detail: impl Into<String>,
    ) -> Result<Self, ScimError> {
        Ok(Self::new(
            ScimStatus::try_from_u16(status)?,
            scim_type,
            detail,
        ))
    }

    /// Parses an ErrorResponse from a JSON string without running protocol validation.
    pub fn from_json_str(input: &str) -> Result<Self, ScimError> {
        crate::v2::resource::json::from_json_str(input)
    }

    /// Parses an ErrorResponse from JSON bytes without running protocol validation.
    pub fn from_json_slice(input: &[u8]) -> Result<Self, ScimError> {
        crate::v2::resource::json::from_json_slice(input)
    }

    /// Parses an ErrorResponse from a JSON value without running protocol validation.
    pub fn from_json_value(value: serde_json::Value) -> Result<Self, ScimError> {
        crate::v2::resource::json::from_json_value(value)
    }

    /// Serializes this ErrorResponse to a JSON string.
    pub fn to_json_string(&self) -> Result<String, ScimError> {
        crate::v2::resource::json::to_json_string(self)
    }

    /// Serializes this ErrorResponse to a JSON value.
    pub fn to_json_value(&self) -> Result<serde_json::Value, ScimError> {
        crate::v2::resource::json::to_json_value(self)
    }

    /// Validates protocol-level ErrorResponse shape.
    pub fn validate(&self) -> Result<(), ScimError> {
        validate_message_schema(&self.schemas, ERROR_SCHEMA, "ErrorResponse")?;
        validate_error_status_string(&self.status)?;
        if let Some(scim_type) = &self.scim_type {
            scim_type.parse::<ScimType>()?;
        }
        Ok(())
    }
}

fn validate_error_status_string(status: &str) -> Result<(), ScimError> {
    let value = parse_status_string(status)?;
    ScimStatus::try_from_u16(value)?;
    Ok(())
}

pub(crate) fn validate_status_string(status: &str) -> Result<(), ScimError> {
    let value = parse_status_string(status)?;
    if !(100..=599).contains(&value) {
        return Err(ScimError::invalid_value(format!(
            "invalid status code: {status}"
        )));
    }
    Ok(())
}

fn parse_status_string(status: &str) -> Result<u16, ScimError> {
    let value = status
        .parse::<u16>()
        .map_err(|_| ScimError::invalid_value(format!("invalid status code: {status}")))?;
    Ok(value)
}
