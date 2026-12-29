//! Validation reasons for protocol status, type, and raw error responses.

use crate::v2::ScimType;

/// A protocol-level error value is invalid or internally contradictory.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ProtocolError {
    /// A numeric status is not in the HTTP error range `400..=599`.
    #[error("SCIM error status must be in range 400..=599, got {actual}")]
    InvalidStatusCode {
        /// The rejected numeric status.
        actual: u16,
    },
    /// A raw error response contains a status that is not three digits.
    #[error("invalid ErrorResponse status {actual:?}")]
    InvalidErrorResponseStatus {
        /// The rejected status string.
        actual: String,
    },
    /// A raw error response does not contain exactly the SCIM error schema.
    #[error("invalid ErrorResponse schemas: {actual:?}")]
    InvalidErrorResponseSchema {
        /// The rejected schema list.
        actual: Vec<String>,
    },
    /// A required raw error-response field has an invalid shape.
    #[error("invalid ErrorResponse field shape for {field}")]
    InvalidErrorResponseShape {
        /// Stable field name whose shape is invalid.
        field: String,
    },
    /// A `scimType` string is not one of the standard values.
    #[error("unknown SCIM error type {actual:?}")]
    UnknownScimType {
        /// The rejected wire value.
        actual: String,
    },
    /// A standard `scimType` is paired with a status it cannot use.
    #[error("status {status} contradicts SCIM error type {scim_type}")]
    ContradictoryStatusType {
        /// The rejected numeric status.
        status: u16,
        /// The parsed standard error type.
        scim_type: ScimType,
    },
    /// A request names an unsupported SCIM protocol version.
    #[error("unsupported SCIM protocol version {actual:?}")]
    VersionMismatch {
        /// The rejected version value.
        actual: String,
    },
}
