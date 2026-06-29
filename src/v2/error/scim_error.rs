//! Internal SCIM error type used by protocol operations.

use crate::v2::{ErrorResponse, ScimStatus, ScimType};

/// Error returned by SCIM protocol helpers.
#[derive(Debug, Clone, Eq, PartialEq, thiserror::Error)]
#[error("{detail}")]
pub struct ScimError {
    status: ScimStatus,
    scim_type: Option<ScimType>,
    detail: String,
}

impl ScimError {
    /// Creates an error with explicit status and type.
    #[must_use]
    pub fn new(status: ScimStatus, scim_type: Option<ScimType>, detail: impl Into<String>) -> Self {
        Self {
            status,
            scim_type,
            detail: detail.into(),
        }
    }

    /// Creates an `invalidFilter` error.
    #[must_use]
    pub fn invalid_filter(detail: impl Into<String>) -> Self {
        Self::new(
            ScimStatus::BAD_REQUEST,
            Some(ScimType::InvalidFilter),
            detail,
        )
    }

    /// Creates an `invalidPath` error.
    #[must_use]
    pub fn invalid_path(detail: impl Into<String>) -> Self {
        Self::new(ScimStatus::BAD_REQUEST, Some(ScimType::InvalidPath), detail)
    }

    /// Creates an `invalidValue` error.
    #[must_use]
    pub fn invalid_value(detail: impl Into<String>) -> Self {
        Self::new(
            ScimStatus::BAD_REQUEST,
            Some(ScimType::InvalidValue),
            detail,
        )
    }

    /// Creates an `invalidSyntax` error.
    #[must_use]
    pub fn invalid_syntax(detail: impl Into<String>) -> Self {
        Self::new(
            ScimStatus::BAD_REQUEST,
            Some(ScimType::InvalidSyntax),
            detail,
        )
    }

    /// Creates a `mutability` error.
    #[must_use]
    pub fn mutability(detail: impl Into<String>) -> Self {
        Self::new(ScimStatus::BAD_REQUEST, Some(ScimType::Mutability), detail)
    }

    /// Creates a `uniqueness` error.
    #[must_use]
    pub fn uniqueness(detail: impl Into<String>) -> Self {
        Self::new(ScimStatus::CONFLICT, Some(ScimType::Uniqueness), detail)
    }

    /// Creates a `tooMany` error.
    #[must_use]
    pub fn too_many(detail: impl Into<String>) -> Self {
        Self::new(ScimStatus::BAD_REQUEST, Some(ScimType::TooMany), detail)
    }

    /// Creates a 404 not found error.
    #[must_use]
    pub fn not_found(detail: impl Into<String>) -> Self {
        Self::new(ScimStatus::NOT_FOUND, None, detail)
    }

    /// Creates a 409 conflict error.
    #[must_use]
    pub fn conflict(detail: impl Into<String>) -> Self {
        Self::new(ScimStatus::CONFLICT, None, detail)
    }

    /// Creates a `noTarget` error.
    #[must_use]
    pub fn no_target(detail: impl Into<String>) -> Self {
        Self::new(ScimStatus::BAD_REQUEST, Some(ScimType::NoTarget), detail)
    }

    /// Creates a `sensitive` error.
    #[must_use]
    pub fn sensitive(detail: impl Into<String>) -> Self {
        Self::new(ScimStatus::FORBIDDEN, Some(ScimType::Sensitive), detail)
    }

    /// Creates an internal server error.
    #[must_use]
    pub fn internal(detail: impl Into<String>) -> Self {
        Self::new(ScimStatus::INTERNAL_SERVER_ERROR, None, detail)
    }

    /// Returns the associated status.
    #[must_use]
    pub const fn status(&self) -> ScimStatus {
        self.status
    }

    /// Returns the optional SCIM error type.
    #[must_use]
    pub const fn scim_type(&self) -> Option<ScimType> {
        self.scim_type
    }

    /// Returns the detail message.
    #[must_use]
    pub fn detail(&self) -> &str {
        &self.detail
    }

    /// Converts this error to a SCIM ErrorResponse body.
    #[must_use]
    pub fn to_error_response(&self) -> ErrorResponse {
        ErrorResponse::new(self.status, self.scim_type, self.detail.clone())
    }
}
