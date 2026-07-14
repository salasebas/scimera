//! Standard SCIM ErrorResponse body.

use crate::v2::{constants::ERROR_SCHEMA, ScimError, ScimStatus, ScimType};

use super::ProtocolError;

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
    /// Creates an adapter-owned raw error response.
    ///
    /// Library semantic errors should use [`Self::from`] with a
    /// [`ScimError`] so protocol classification and redaction remain central.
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
        if self.schemas.as_slice() != [ERROR_SCHEMA] {
            return Err(ProtocolError::InvalidErrorResponseSchema {
                actual: self.schemas.clone(),
            }
            .into());
        }

        let status = validate_error_status_string(&self.status)?;
        if let Some(scim_type) = self
            .scim_type
            .as_deref()
            .map(str::parse::<ScimType>)
            .transpose()?
        {
            validate_status_type(status, scim_type)?;
        }
        Ok(())
    }
}

impl From<&ScimError> for ErrorResponse {
    fn from(error: &ScimError) -> Self {
        Self::new(error.status(), error.scim_type(), error.public_detail())
    }
}

impl From<ScimError> for ErrorResponse {
    fn from(error: ScimError) -> Self {
        Self::from(&error)
    }
}

fn validate_error_status_string(status: &str) -> Result<ScimStatus, ScimError> {
    let value = parse_status_string(status)?;
    ScimStatus::try_from_u16(value)
}

pub(crate) fn validate_status_string(status: &str) -> Result<(), ScimError> {
    let value = parse_status_string(status)?;
    if !(100..=599).contains(&value) {
        return Err(ProtocolError::InvalidStatusCode { actual: value }.into());
    }
    Ok(())
}

fn parse_status_string(status: &str) -> Result<u16, ScimError> {
    status.parse::<u16>().map_err(|_| {
        ProtocolError::InvalidErrorResponseStatus {
            actual: status.to_owned(),
        }
        .into()
    })
}

fn validate_status_type(status: ScimStatus, scim_type: ScimType) -> Result<(), ScimError> {
    let expected = match scim_type {
        ScimType::Uniqueness => ScimStatus::CONFLICT,
        ScimType::Sensitive => ScimStatus::FORBIDDEN,
        ScimType::InvalidFilter
        | ScimType::InvalidPath
        | ScimType::InvalidValue
        | ScimType::InvalidVers
        | ScimType::InvalidSyntax
        | ScimType::Mutability
        | ScimType::TooMany
        | ScimType::NoTarget
        | ScimType::InvalidCursor
        | ScimType::ExpiredCursor
        | ScimType::InvalidCount => ScimStatus::BAD_REQUEST,
    };

    if status == expected {
        Ok(())
    } else {
        Err(ProtocolError::ContradictoryStatusType {
            status: status.as_u16(),
            scim_type,
        }
        .into())
    }
}
