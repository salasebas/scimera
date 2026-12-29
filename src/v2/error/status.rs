//! HTTP status code wrapper for SCIM errors.

use super::{ProtocolError, ScimError};

/// HTTP status associated with a SCIM response.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct ScimStatus(u16);

impl ScimStatus {
    /// 400 Bad Request.
    pub const BAD_REQUEST: Self = Self(400);
    /// 401 Unauthorized.
    pub const UNAUTHORIZED: Self = Self(401);
    /// 403 Forbidden.
    pub const FORBIDDEN: Self = Self(403);
    /// 404 Not Found.
    pub const NOT_FOUND: Self = Self(404);
    /// 406 Not Acceptable.
    pub const NOT_ACCEPTABLE: Self = Self(406);
    /// 409 Conflict.
    pub const CONFLICT: Self = Self(409);
    /// 412 Precondition Failed.
    pub const PRECONDITION_FAILED: Self = Self(412);
    /// 413 Content Too Large.
    pub const PAYLOAD_TOO_LARGE: Self = Self(413);
    /// 415 Unsupported Media Type.
    pub const UNSUPPORTED_MEDIA_TYPE: Self = Self(415);
    /// 500 Internal Server Error.
    pub const INTERNAL_SERVER_ERROR: Self = Self(500);

    /// Returns the numeric status code.
    #[must_use]
    pub const fn as_u16(self) -> u16 {
        self.0
    }
}

impl TryFrom<u16> for ScimStatus {
    type Error = ScimError;

    /// Accepts the HTTP error statuses, 400 to 599.
    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if (400..=599).contains(&value) {
            Ok(Self(value))
        } else {
            Err(ProtocolError::InvalidStatusCode { actual: value }.into())
        }
    }
}

impl std::fmt::Display for ScimStatus {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

/// Converts to the same numeric status. Requires the `http` feature.
#[cfg(feature = "http")]
impl From<ScimStatus> for http::StatusCode {
    fn from(value: ScimStatus) -> Self {
        Self::from_u16(value.0).unwrap_or(Self::INTERNAL_SERVER_ERROR)
    }
}
