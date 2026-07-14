//! Framework-neutral SCIM HTTP response shape.

use crate::v2::{
    error::{HttpError, HttpField, HttpOrigin, HttpPhase},
    ScimError,
};

/// Minimal HTTP response data for adapters.
#[derive(Debug, Clone, PartialEq)]
pub struct ScimHttpResponse<T> {
    /// Status code.
    pub status: http::StatusCode,
    /// Content type.
    pub content_type: &'static str,
    /// Response body.
    pub body: T,
}

impl<T> ScimHttpResponse<T> {
    /// Creates a JSON SCIM response.
    #[must_use]
    pub fn json(body: T) -> Self {
        Self {
            status: http::StatusCode::OK,
            content_type: crate::v2::SCIM_JSON_CONTENT_TYPE,
            body,
        }
    }

    /// Sets status.
    #[must_use]
    pub fn status(mut self, status: http::StatusCode) -> Self {
        self.status = status;
        self
    }

    /// Sets status from a numeric code.
    pub fn try_status(mut self, status: u16) -> Result<Self, ScimError> {
        self.status =
            http::StatusCode::from_u16(status).map_err(|source| HttpError::StatusCode {
                field: HttpField::ResponseStatus,
                phase: HttpPhase::Build,
                origin: HttpOrigin::Output,
                source,
            })?;
        Ok(self)
    }

    /// Sets SCIM JSON content type.
    #[must_use]
    pub fn content_type_scim_json(mut self) -> Self {
        self.content_type = crate::v2::SCIM_JSON_CONTENT_TYPE;
        self
    }
}
