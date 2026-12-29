//! Semantic SCIM errors and their protocol projection.

use std::borrow::Cow;

use crate::v2::{ErrorResponse, ScimStatus, ScimType};

use super::reasons::{
    BulkError, ETagError, FilterError, InternalError, JsonError, PatchError, PathError,
    ProjectionError, ProtocolError, ResourceError, SchemaError, SearchError, SecurityEventError,
    ServiceError, UniquenessScope,
};
#[cfg(feature = "http")]
use super::reasons::{HttpError, HttpOrigin};

/// A semantic failure produced by SCIM protocol helpers.
///
/// Protocol status, `scimType`, and public detail are derived centrally from
/// the structured reason. Diagnostic [`std::fmt::Display`] output and source
/// chains are never used implicitly as wire detail.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ScimError {
    /// Protocol status, type, or raw ErrorResponse validation failed.
    #[error(transparent)]
    Protocol(#[from] ProtocolError),
    /// Filter parsing or evaluation failed.
    #[error(transparent)]
    Filter(#[from] FilterError),
    /// A standalone path failed validation.
    #[error(transparent)]
    Path(#[from] PathError),
    /// Projection parsing or application failed.
    #[error(transparent)]
    Projection(#[from] ProjectionError),
    /// Search, pagination, cursor, or sort processing failed.
    #[error(transparent)]
    Search(#[from] SearchError),
    /// Schema validation failed.
    #[error(transparent)]
    Schema(#[from] SchemaError),
    /// Resource validation failed.
    #[error(transparent)]
    Resource(#[from] ResourceError),
    /// A PATCH request or operation failed.
    #[error(transparent)]
    Patch(#[from] PatchError),
    /// A Bulk request, plan, or response failed.
    #[error(transparent)]
    Bulk(#[from] BulkError),
    /// An HTTP request or response boundary failed.
    #[cfg(feature = "http")]
    #[error(transparent)]
    Http(#[from] HttpError),
    /// ETag parsing or generation failed.
    #[error(transparent)]
    ETag(#[from] ETagError),
    /// Security-event processing failed.
    #[error(transparent)]
    SecurityEvent(#[from] SecurityEventError),
    /// A JSON input or output boundary failed.
    #[error(transparent)]
    Json(#[from] JsonError),
    /// The service refused the request.
    #[error(transparent)]
    Service(#[from] ServiceError),
    /// Server-owned state, output, or an invariant failed.
    #[error(transparent)]
    Internal(#[from] InternalError),
}

impl ScimError {
    /// Reports that a resource does not exist. The status is 404.
    ///
    /// `resource` is a resource type name such as `User`. It appears in logs
    /// and not in the response.
    #[must_use]
    pub fn not_found(resource: impl Into<String>) -> Self {
        ServiceError::NotFound {
            resource: resource.into(),
        }
        .into()
    }

    /// Reports that an attribute value is already taken within the service.
    /// The status is 409 and the `scimType` is `uniqueness`, for create,
    /// replace, and PATCH alike.
    ///
    /// `attribute` is an attribute path such as `userName`. It appears in logs
    /// and not in the response.
    #[must_use]
    pub fn not_unique(attribute: impl Into<String>) -> Self {
        ServiceError::Uniqueness {
            attribute: attribute.into(),
            scope: UniquenessScope::Server,
        }
        .into()
    }

    /// Reports that a request precondition such as `If-Match` failed. The
    /// status is 412.
    #[must_use]
    pub fn precondition_failed() -> Self {
        ServiceError::PreconditionFailed.into()
    }

    /// Reports that a query matches more results than the service is willing
    /// to process. The status is 400 and the `scimType` is `tooMany`.
    #[must_use]
    pub fn too_many_results() -> Self {
        ServiceError::TooManyResults.into()
    }

    /// Reports that a request URI, such as one with a GET filter, carries
    /// sensitive information. The status is 403 and the `scimType` is
    /// `sensitive`, which tells the client to query with POST.
    #[must_use]
    pub fn sensitive_uri() -> Self {
        ServiceError::SensitiveUri.into()
    }

    /// Returns the centrally classified HTTP status.
    #[must_use]
    pub fn status(&self) -> ScimStatus {
        match self {
            Self::Protocol(reason) => match reason {
                ProtocolError::VersionMismatch { .. } => ScimStatus::BAD_REQUEST,
                ProtocolError::InvalidStatusCode { .. }
                | ProtocolError::InvalidErrorResponseStatus { .. }
                | ProtocolError::InvalidErrorResponseSchema { .. }
                | ProtocolError::InvalidErrorResponseShape { .. }
                | ProtocolError::UnknownScimType { .. }
                | ProtocolError::ContradictoryStatusType { .. } => {
                    ScimStatus::INTERNAL_SERVER_ERROR
                }
            },
            Self::Path(_) => ScimStatus::BAD_REQUEST,
            Self::Filter(reason) => match reason {
                FilterError::ResourceDateTime { .. }
                | FilterError::ResourceFault { .. }
                | FilterError::Output { .. } => ScimStatus::INTERNAL_SERVER_ERROR,
                FilterError::Malformed { .. }
                | FilterError::Lexical { .. }
                | FilterError::Grammar { .. }
                | FilterError::LimitExceeded { .. }
                | FilterError::LengthLimit { .. }
                | FilterError::DepthLimit { .. }
                | FilterError::Path { .. }
                | FilterError::UnsupportedOperator { .. }
                | FilterError::UnknownAttribute { .. }
                | FilterError::LiteralTypeMismatch { .. }
                | FilterError::AttributeTypeMismatch { .. }
                | FilterError::DateTime { .. } => ScimStatus::BAD_REQUEST,
            },
            Self::Projection(reason) => match reason {
                ProjectionError::InvalidSelector { .. }
                | ProjectionError::Path { .. }
                | ProjectionError::ConflictingSelectors
                | ProjectionError::LimitExceeded { .. }
                | ProjectionError::UnknownAttribute { .. } => ScimStatus::BAD_REQUEST,
                ProjectionError::InvalidResourceType { .. }
                | ProjectionError::ResourceFault { .. }
                | ProjectionError::RegistryFault { .. }
                | ProjectionError::Output { .. } => ScimStatus::INTERNAL_SERVER_ERROR,
            },
            Self::Search(reason) => match reason {
                SearchError::InvalidValue { .. }
                | SearchError::FieldParse { .. }
                | SearchError::InvalidStartIndex
                | SearchError::InvalidCursor
                | SearchError::ExpiredCursor
                | SearchError::InvalidCount { .. }
                | SearchError::SortPath { .. }
                | SearchError::UnknownSortAttribute { .. } => ScimStatus::BAD_REQUEST,
                SearchError::SortValueType { .. }
                | SearchError::ResourceDateTime { .. }
                | SearchError::MissingResourceSchemas
                | SearchError::ResourceFault { .. }
                | SearchError::OutputInvariant { .. } => ScimStatus::INTERNAL_SERVER_ERROR,
            },
            Self::Schema(reason) => match reason {
                SchemaError::SchemaSet(_)
                | SchemaError::Extension(_)
                | SchemaError::Attribute(_)
                | SchemaError::InvalidValue { .. }
                | SchemaError::ResourceShape { .. }
                | SchemaError::Definition { .. }
                | SchemaError::Mutability(_) => ScimStatus::BAD_REQUEST,
                SchemaError::Sensitive(_)
                | SchemaError::Serialization { .. }
                | SchemaError::RegistryFault { .. }
                | SchemaError::ServerResource { .. }
                | SchemaError::Invariant { .. } => ScimStatus::INTERNAL_SERVER_ERROR,
            },
            Self::Resource(reason) => match reason {
                ResourceError::InvalidValue { .. }
                | ResourceError::Shape { .. }
                | ResourceError::Dispatch { .. }
                | ResourceError::Decode { .. }
                | ResourceError::Mutability(_) => ScimStatus::BAD_REQUEST,
                ResourceError::Sensitive(_)
                | ResourceError::Serialization { .. }
                | ResourceError::ServerState { .. } => ScimStatus::INTERNAL_SERVER_ERROR,
            },
            Self::Patch(reason) => match reason {
                PatchError::RequestShape { source }
                | PatchError::OperationValidation { source, .. }
                | PatchError::Path { source, .. }
                | PatchError::Filter { source, .. }
                | PatchError::Mutability { source, .. }
                | PatchError::Apply { source, .. }
                | PatchError::ResultValidation { source }
                | PatchError::Operation { source, .. } => source.status(),
                PatchError::InvalidValue { .. }
                | PatchError::LimitExceeded { .. }
                | PatchError::NoTarget { .. } => ScimStatus::BAD_REQUEST,
                PatchError::TypedEncode { .. }
                | PatchError::TypedDecode { .. }
                | PatchError::ExistingTarget { .. }
                | PatchError::ExistingResource { .. }
                | PatchError::Invariant { .. } => ScimStatus::INTERNAL_SERVER_ERROR,
            },
            Self::Bulk(reason) => match reason {
                BulkError::Syntax { source }
                | BulkError::OperationValidation { source, .. }
                | BulkError::PathRule { source, .. }
                | BulkError::DataRule { source, .. }
                | BulkError::VersionRule { source, .. }
                | BulkError::BulkIdRule { source, .. }
                | BulkError::Operation { source, .. } => source.status(),
                BulkError::DependencyCycle { .. } => ScimStatus::CONFLICT,
                BulkError::DuplicateBulkId { .. }
                | BulkError::UnknownBulkId { .. }
                | BulkError::InvalidValue { .. } => ScimStatus::BAD_REQUEST,
                BulkError::OperationLimit { .. } | BulkError::PayloadLimit { .. } => {
                    ScimStatus::PAYLOAD_TOO_LARGE
                }
                BulkError::ResponseValidation { .. } | BulkError::Invariant { .. } => {
                    ScimStatus::INTERNAL_SERVER_ERROR
                }
            },
            #[cfg(feature = "http")]
            Self::Http(reason) => match reason {
                HttpError::UnsupportedMediaType => ScimStatus::UNSUPPORTED_MEDIA_TYPE,
                HttpError::NotAcceptable => ScimStatus::NOT_ACCEPTABLE,
                HttpError::HeaderToStr { origin, .. }
                | HttpError::HeaderValue { origin, .. }
                | HttpError::StatusCode { origin, .. }
                | HttpError::Integer { origin, .. }
                | HttpError::Float { origin, .. }
                | HttpError::InvalidField { origin, .. } => match origin {
                    HttpOrigin::Request => ScimStatus::BAD_REQUEST,
                    HttpOrigin::Output => ScimStatus::INTERNAL_SERVER_ERROR,
                },
            },
            Self::ETag(reason) => match reason {
                ETagError::Syntax | ETagError::InvalidOpaque | ETagError::StrengthConstraint => {
                    ScimStatus::BAD_REQUEST
                }
                ETagError::Hash { .. } => ScimStatus::INTERNAL_SERVER_ERROR,
                #[cfg(feature = "http")]
                ETagError::HeaderEmission { .. } => ScimStatus::INTERNAL_SERVER_ERROR,
            },
            Self::SecurityEvent(reason) => match reason {
                SecurityEventError::InvalidValue { .. }
                | SecurityEventError::PayloadDecode { .. } => ScimStatus::BAD_REQUEST,
                SecurityEventError::Output { .. } => ScimStatus::INTERNAL_SERVER_ERROR,
            },
            Self::Json(reason) => match reason {
                JsonError::Decode { .. } => ScimStatus::BAD_REQUEST,
                JsonError::Encode { .. } => ScimStatus::INTERNAL_SERVER_ERROR,
            },
            Self::Service(reason) => match reason {
                ServiceError::NotFound { .. } => ScimStatus::NOT_FOUND,
                ServiceError::Conflict { .. } | ServiceError::Uniqueness { .. } => {
                    ScimStatus::CONFLICT
                }
                ServiceError::PreconditionFailed => ScimStatus::PRECONDITION_FAILED,
                ServiceError::TooManyResults => ScimStatus::BAD_REQUEST,
                ServiceError::SensitiveUri => ScimStatus::FORBIDDEN,
            },
            Self::Internal(_) => ScimStatus::INTERNAL_SERVER_ERROR,
        }
    }

    /// Returns the centrally classified standard SCIM error type, when any.
    #[must_use]
    pub fn scim_type(&self) -> Option<ScimType> {
        match self {
            Self::Protocol(reason) => match reason {
                ProtocolError::VersionMismatch { .. } => Some(ScimType::InvalidVers),
                ProtocolError::InvalidStatusCode { .. }
                | ProtocolError::InvalidErrorResponseStatus { .. }
                | ProtocolError::InvalidErrorResponseSchema { .. }
                | ProtocolError::InvalidErrorResponseShape { .. }
                | ProtocolError::UnknownScimType { .. }
                | ProtocolError::ContradictoryStatusType { .. } => None,
            },
            Self::Filter(reason) => match reason {
                FilterError::Malformed { .. }
                | FilterError::Lexical { .. }
                | FilterError::Grammar { .. }
                | FilterError::Path { .. }
                | FilterError::UnsupportedOperator { .. }
                | FilterError::UnknownAttribute { .. }
                | FilterError::LiteralTypeMismatch { .. }
                | FilterError::AttributeTypeMismatch { .. }
                | FilterError::DateTime { .. } => Some(ScimType::InvalidFilter),
                FilterError::LimitExceeded { .. }
                | FilterError::LengthLimit { .. }
                | FilterError::DepthLimit { .. }
                | FilterError::ResourceDateTime { .. }
                | FilterError::ResourceFault { .. }
                | FilterError::Output { .. } => None,
            },
            Self::Path(_) => Some(ScimType::InvalidPath),
            Self::Projection(reason) => match reason {
                ProjectionError::InvalidSelector { .. }
                | ProjectionError::Path { .. }
                | ProjectionError::ConflictingSelectors
                | ProjectionError::UnknownAttribute { .. } => Some(ScimType::InvalidValue),
                ProjectionError::LimitExceeded { .. }
                | ProjectionError::InvalidResourceType { .. }
                | ProjectionError::ResourceFault { .. }
                | ProjectionError::RegistryFault { .. }
                | ProjectionError::Output { .. } => None,
            },
            Self::Search(reason) => match reason {
                SearchError::InvalidValue { .. }
                | SearchError::FieldParse { .. }
                | SearchError::InvalidStartIndex
                | SearchError::SortPath { .. }
                | SearchError::UnknownSortAttribute { .. } => Some(ScimType::InvalidValue),
                SearchError::InvalidCursor => Some(ScimType::InvalidCursor),
                SearchError::ExpiredCursor => Some(ScimType::ExpiredCursor),
                SearchError::InvalidCount { .. } => Some(ScimType::InvalidCount),
                SearchError::SortValueType { .. }
                | SearchError::ResourceDateTime { .. }
                | SearchError::MissingResourceSchemas
                | SearchError::ResourceFault { .. }
                | SearchError::OutputInvariant { .. } => None,
            },
            Self::Schema(reason) => match reason {
                SchemaError::SchemaSet(_)
                | SchemaError::Extension(_)
                | SchemaError::Attribute(_)
                | SchemaError::InvalidValue { .. }
                | SchemaError::ResourceShape { .. }
                | SchemaError::Definition { .. } => Some(ScimType::InvalidValue),
                SchemaError::Mutability(_) => Some(ScimType::Mutability),
                SchemaError::Sensitive(_)
                | SchemaError::Serialization { .. }
                | SchemaError::RegistryFault { .. }
                | SchemaError::ServerResource { .. }
                | SchemaError::Invariant { .. } => None,
            },
            Self::Resource(reason) => match reason {
                ResourceError::InvalidValue { .. }
                | ResourceError::Shape { .. }
                | ResourceError::Dispatch { .. } => Some(ScimType::InvalidValue),
                ResourceError::Decode { .. } => Some(ScimType::InvalidSyntax),
                ResourceError::Mutability(_) => Some(ScimType::Mutability),
                ResourceError::Sensitive(_)
                | ResourceError::Serialization { .. }
                | ResourceError::ServerState { .. } => None,
            },
            Self::Patch(reason) => match reason {
                PatchError::RequestShape { source }
                | PatchError::OperationValidation { source, .. }
                | PatchError::Path { source, .. }
                | PatchError::Filter { source, .. }
                | PatchError::Mutability { source, .. }
                | PatchError::Apply { source, .. }
                | PatchError::ResultValidation { source }
                | PatchError::Operation { source, .. } => source.scim_type(),
                PatchError::InvalidValue { .. } => Some(ScimType::InvalidValue),
                PatchError::NoTarget { .. } => Some(ScimType::NoTarget),
                PatchError::LimitExceeded { .. }
                | PatchError::TypedEncode { .. }
                | PatchError::TypedDecode { .. }
                | PatchError::ExistingTarget { .. }
                | PatchError::ExistingResource { .. }
                | PatchError::Invariant { .. } => None,
            },
            Self::Bulk(reason) => match reason {
                BulkError::Syntax { source }
                | BulkError::OperationValidation { source, .. }
                | BulkError::PathRule { source, .. }
                | BulkError::DataRule { source, .. }
                | BulkError::VersionRule { source, .. }
                | BulkError::BulkIdRule { source, .. }
                | BulkError::Operation { source, .. } => source.scim_type(),
                BulkError::DependencyCycle { .. } => None,
                BulkError::DuplicateBulkId { .. }
                | BulkError::UnknownBulkId { .. }
                | BulkError::InvalidValue { .. } => Some(ScimType::InvalidValue),
                BulkError::OperationLimit { .. } | BulkError::PayloadLimit { .. } => None,
                BulkError::ResponseValidation { .. } | BulkError::Invariant { .. } => None,
            },
            #[cfg(feature = "http")]
            Self::Http(reason) => match reason {
                HttpError::UnsupportedMediaType | HttpError::NotAcceptable => None,
                HttpError::HeaderToStr { origin, .. }
                | HttpError::HeaderValue { origin, .. }
                | HttpError::StatusCode { origin, .. }
                | HttpError::Integer { origin, .. }
                | HttpError::Float { origin, .. }
                | HttpError::InvalidField { origin, .. } => match origin {
                    HttpOrigin::Request => Some(ScimType::InvalidValue),
                    HttpOrigin::Output => None,
                },
            },
            Self::ETag(reason) => match reason {
                ETagError::Syntax | ETagError::InvalidOpaque | ETagError::StrengthConstraint => {
                    Some(ScimType::InvalidValue)
                }
                ETagError::Hash { .. } => None,
                #[cfg(feature = "http")]
                ETagError::HeaderEmission { .. } => None,
            },
            Self::SecurityEvent(reason) => match reason {
                SecurityEventError::InvalidValue { .. }
                | SecurityEventError::PayloadDecode { .. } => Some(ScimType::InvalidValue),
                SecurityEventError::Output { .. } => None,
            },
            Self::Json(reason) => match reason {
                JsonError::Decode { .. } => Some(ScimType::InvalidSyntax),
                JsonError::Encode { .. } => None,
            },
            Self::Service(reason) => match reason {
                ServiceError::Uniqueness { .. } => Some(ScimType::Uniqueness),
                ServiceError::TooManyResults => Some(ScimType::TooMany),
                ServiceError::SensitiveUri => Some(ScimType::Sensitive),
                ServiceError::NotFound { .. }
                | ServiceError::Conflict { .. }
                | ServiceError::PreconditionFailed => None,
            },
            Self::Internal(_) => None,
        }
    }

    /// Returns allowlisted, client-safe protocol detail.
    #[must_use]
    pub fn public_detail(&self) -> Cow<'static, str> {
        let detail = match self {
            Self::Protocol(reason) => match reason {
                ProtocolError::VersionMismatch { .. } => "The protocol version is not supported.",
                ProtocolError::InvalidStatusCode { .. }
                | ProtocolError::InvalidErrorResponseStatus { .. }
                | ProtocolError::InvalidErrorResponseSchema { .. }
                | ProtocolError::InvalidErrorResponseShape { .. }
                | ProtocolError::UnknownScimType { .. }
                | ProtocolError::ContradictoryStatusType { .. } => {
                    "An internal server error occurred."
                }
            },
            Self::Filter(reason) => match reason {
                FilterError::Malformed { .. }
                | FilterError::Lexical { .. }
                | FilterError::Grammar { .. }
                | FilterError::Path { .. }
                | FilterError::UnknownAttribute { .. }
                | FilterError::LiteralTypeMismatch { .. }
                | FilterError::AttributeTypeMismatch { .. }
                | FilterError::DateTime { .. } => "The filter is invalid.",
                FilterError::UnsupportedOperator { .. } => {
                    "The filter uses an unsupported operator."
                }
                FilterError::LimitExceeded { .. }
                | FilterError::LengthLimit { .. }
                | FilterError::DepthLimit { .. } => "The request exceeds a configured limit.",
                FilterError::ResourceDateTime { .. }
                | FilterError::ResourceFault { .. }
                | FilterError::Output { .. } => "An internal server error occurred.",
            },
            Self::Path(_) => "The path is invalid.",
            Self::Projection(reason) => match reason {
                ProjectionError::InvalidSelector { .. }
                | ProjectionError::Path { .. }
                | ProjectionError::ConflictingSelectors
                | ProjectionError::UnknownAttribute { .. } => {
                    "The request contains an invalid value."
                }
                ProjectionError::LimitExceeded { .. } => "The request exceeds a configured limit.",
                ProjectionError::InvalidResourceType { .. }
                | ProjectionError::ResourceFault { .. }
                | ProjectionError::RegistryFault { .. }
                | ProjectionError::Output { .. } => "An internal server error occurred.",
            },
            Self::Search(reason) => match reason {
                SearchError::InvalidValue { .. }
                | SearchError::FieldParse { .. }
                | SearchError::InvalidStartIndex
                | SearchError::SortPath { .. }
                | SearchError::UnknownSortAttribute { .. } => {
                    "The request contains an invalid value."
                }
                SearchError::InvalidCursor => "The cursor is invalid.",
                SearchError::ExpiredCursor => "The cursor has expired.",
                SearchError::InvalidCount { .. } => "The requested count is invalid.",
                SearchError::SortValueType { .. }
                | SearchError::ResourceDateTime { .. }
                | SearchError::MissingResourceSchemas
                | SearchError::ResourceFault { .. }
                | SearchError::OutputInvariant { .. } => "An internal server error occurred.",
            },
            Self::Schema(reason) => match reason {
                SchemaError::SchemaSet(_)
                | SchemaError::Extension(_)
                | SchemaError::Attribute(_)
                | SchemaError::InvalidValue { .. }
                | SchemaError::ResourceShape { .. }
                | SchemaError::Definition { .. } => "The request contains an invalid value.",
                SchemaError::Mutability(_) => "The operation violates attribute mutability.",
                SchemaError::Sensitive(_)
                | SchemaError::Serialization { .. }
                | SchemaError::RegistryFault { .. }
                | SchemaError::ServerResource { .. }
                | SchemaError::Invariant { .. } => "An internal server error occurred.",
            },
            Self::Resource(reason) => match reason {
                ResourceError::InvalidValue { .. }
                | ResourceError::Shape { .. }
                | ResourceError::Dispatch { .. } => "The request contains an invalid value.",
                ResourceError::Decode { .. } => "The request document is malformed.",
                ResourceError::Mutability(_) => "The operation violates attribute mutability.",
                ResourceError::Sensitive(_)
                | ResourceError::Serialization { .. }
                | ResourceError::ServerState { .. } => "An internal server error occurred.",
            },
            Self::Patch(reason) => match reason {
                PatchError::RequestShape { source }
                | PatchError::OperationValidation { source, .. }
                | PatchError::Path { source, .. }
                | PatchError::Filter { source, .. }
                | PatchError::Mutability { source, .. }
                | PatchError::Apply { source, .. }
                | PatchError::ResultValidation { source }
                | PatchError::Operation { source, .. } => return source.public_detail(),
                PatchError::InvalidValue { .. } => "The request contains an invalid value.",
                PatchError::LimitExceeded { .. } => "The request exceeds a configured limit.",
                PatchError::NoTarget { .. } => "The PATCH target does not exist.",
                PatchError::TypedEncode { .. }
                | PatchError::TypedDecode { .. }
                | PatchError::ExistingTarget { .. }
                | PatchError::ExistingResource { .. }
                | PatchError::Invariant { .. } => "An internal server error occurred.",
            },
            Self::Bulk(reason) => match reason {
                BulkError::Syntax { source }
                | BulkError::OperationValidation { source, .. }
                | BulkError::PathRule { source, .. }
                | BulkError::DataRule { source, .. }
                | BulkError::VersionRule { source, .. }
                | BulkError::BulkIdRule { source, .. }
                | BulkError::Operation { source, .. } => return source.public_detail(),
                BulkError::DependencyCycle { .. } => {
                    "The service could not resolve circular Bulk references."
                }
                BulkError::DuplicateBulkId { .. }
                | BulkError::UnknownBulkId { .. }
                | BulkError::InvalidValue { .. } => "The request contains an invalid value.",
                BulkError::OperationLimit { .. } => {
                    "The request exceeds the configured Bulk operation limit."
                }
                BulkError::PayloadLimit { .. } => {
                    "The request exceeds the configured Bulk payload limit."
                }
                BulkError::ResponseValidation { .. } | BulkError::Invariant { .. } => {
                    "An internal server error occurred."
                }
            },
            #[cfg(feature = "http")]
            Self::Http(reason) => match reason {
                HttpError::UnsupportedMediaType => "The request media type is not supported.",
                HttpError::NotAcceptable => "No acceptable response representation is available.",
                HttpError::HeaderToStr { origin, .. }
                | HttpError::HeaderValue { origin, .. }
                | HttpError::StatusCode { origin, .. }
                | HttpError::Integer { origin, .. }
                | HttpError::Float { origin, .. }
                | HttpError::InvalidField { origin, .. } => match origin {
                    HttpOrigin::Request => "The request contains an invalid value.",
                    HttpOrigin::Output => "An internal server error occurred.",
                },
            },
            Self::ETag(reason) => match reason {
                ETagError::Syntax | ETagError::InvalidOpaque | ETagError::StrengthConstraint => {
                    "The ETag is invalid."
                }
                ETagError::Hash { .. } => "An internal server error occurred.",
                #[cfg(feature = "http")]
                ETagError::HeaderEmission { .. } => "An internal server error occurred.",
            },
            Self::SecurityEvent(reason) => match reason {
                SecurityEventError::InvalidValue { .. }
                | SecurityEventError::PayloadDecode { .. } => {
                    "The request contains an invalid value."
                }
                SecurityEventError::Output { .. } => "An internal server error occurred.",
            },
            Self::Json(reason) => match reason {
                JsonError::Decode { .. } => "The request document is malformed.",
                JsonError::Encode { .. } => "An internal server error occurred.",
            },
            Self::Service(reason) => match reason {
                ServiceError::NotFound { .. } => "The requested resource was not found.",
                ServiceError::Conflict { .. } => {
                    "The requested resource conflicts with existing state."
                }
                ServiceError::Uniqueness { .. } => "The request violates a uniqueness constraint.",
                ServiceError::PreconditionFailed => {
                    "The resource does not match the request precondition."
                }
                ServiceError::TooManyResults => "The query matches too many results.",
                ServiceError::SensitiveUri => {
                    "The request URI contains sensitive information. Send the query with POST."
                }
            },
            Self::Internal(_) => "An internal server error occurred.",
        };
        Cow::Borrowed(detail)
    }

    /// Converts this semantic error to a SCIM ErrorResponse body.
    ///
    /// Send it with the HTTP status from [`Self::status`]. With the `http`
    /// feature, `to_http_response` sets both.
    #[must_use]
    pub fn to_error_response(&self) -> ErrorResponse {
        ErrorResponse::new(self.status(), self.scim_type(), self.public_detail())
    }

    /// Builds the HTTP response for this error, with the same status in the
    /// status line and in the body.
    ///
    /// The `Content-Type` is `application/scim+json`. Replace it if
    /// [`negotiate_scim_media_type`](crate::v2::http::negotiate_scim_media_type)
    /// selected `application/json`.
    ///
    /// Requires the `http` feature.
    ///
    /// ```
    /// use scimera::v2::ScimError;
    ///
    /// let response = ScimError::not_found("User").to_http_response();
    /// assert_eq!(response.status(), http::StatusCode::NOT_FOUND);
    /// assert_eq!(response.body().status, "404");
    /// ```
    #[cfg(feature = "http")]
    #[must_use]
    pub fn to_http_response(&self) -> http::Response<ErrorResponse> {
        let mut response = http::Response::new(self.to_error_response());
        *response.status_mut() = self.status().into();
        response.headers_mut().insert(
            http::header::CONTENT_TYPE,
            http::HeaderValue::from_static(crate::v2::SCIM_JSON_CONTENT_TYPE),
        );
        response
    }
}
