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
    /// Use [`ScimError::to_error_response`] for a [`ScimError`], so that
    /// classification and redaction stay central. Send this body with the same
    /// `status` as the HTTP response.
    #[must_use]
    pub fn new(status: ScimStatus, scim_type: Option<ScimType>, detail: impl Into<String>) -> Self {
        Self {
            schemas: vec![ERROR_SCHEMA.to_owned()],
            status: status.to_string(),
            scim_type: scim_type.map(|value| value.as_str().to_owned()),
            detail: Some(detail.into()),
        }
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
    ///
    /// The status is three digits from 400 to 599. A `scimType` needs status
    /// 400, and `uniqueness` also accepts 409 and `sensitive` also accepts 403.
    ///
    /// # Errors
    ///
    /// Returns a [`ProtocolError`] with HTTP status 500, because the service
    /// builds this body and no SCIM request carries one.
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

fn validate_error_status_string(status: &str) -> Result<ScimStatus, ScimError> {
    let value = parse_status_string(status)?;
    ScimStatus::try_from(value)
}

pub(crate) fn validate_status_string(status: &str) -> Result<(), ScimError> {
    let value = parse_status_string(status)?;
    if !(100..=599).contains(&value) {
        return Err(ProtocolError::InvalidStatusCode { actual: value }.into());
    }
    Ok(())
}

fn parse_status_string(status: &str) -> Result<u16, ScimError> {
    status
        .parse()
        .ok()
        .filter(|_| status.len() == 3 && status.bytes().all(|byte| byte.is_ascii_digit()))
        .ok_or_else(|| {
            ProtocolError::InvalidErrorResponseStatus {
                actual: status.to_owned(),
            }
            .into()
        })
}

fn validate_status_type(status: ScimStatus, scim_type: ScimType) -> Result<(), ScimError> {
    let alternate_status = match scim_type {
        ScimType::Uniqueness => Some(ScimStatus::CONFLICT),
        ScimType::Sensitive => Some(ScimStatus::FORBIDDEN),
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
        | ScimType::InvalidCount => None,
    };

    if status == ScimStatus::BAD_REQUEST || Some(status) == alternate_status {
        Ok(())
    } else {
        Err(ProtocolError::ContradictoryStatusType {
            status: status.as_u16(),
            scim_type,
        }
        .into())
    }
}
