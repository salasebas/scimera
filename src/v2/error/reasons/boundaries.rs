//! JSON, HTTP, ETag, and security-event boundary reasons.

use super::RedactedJsonError;

/// The operation performed at a JSON boundary.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum JsonOperation {
    /// Decode JSON into a typed value.
    Decode,
    /// Encode a typed value as JSON.
    Encode,
}

/// The owner of a JSON boundary value.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum JsonBoundary {
    /// Untrusted request input owned by the caller.
    Request,
    /// Server-owned output produced by the library.
    Output,
}

/// A JSON boundary failed while decoding input or encoding output.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum JsonError {
    /// An inbound JSON document cannot be decoded into the requested target.
    #[error("failed to decode JSON target {target}: {source}")]
    Decode {
        /// Stable target type or domain name.
        target: String,
        /// Redacted JSON failure without the rejected value.
        #[source]
        source: RedactedJsonError,
    },
    /// A server-owned value cannot be encoded as JSON.
    #[error("failed to encode JSON target {target}: {source}")]
    Encode {
        /// Stable target type or domain name.
        target: String,
        /// Redacted JSON failure without the rejected value.
        #[source]
        source: RedactedJsonError,
    },
}

impl JsonError {
    /// Returns the operation that failed.
    #[must_use]
    pub const fn operation(&self) -> JsonOperation {
        match self {
            Self::Decode { .. } => JsonOperation::Decode,
            Self::Encode { .. } => JsonOperation::Encode,
        }
    }

    /// Returns the boundary that owns the value.
    #[must_use]
    pub const fn boundary(&self) -> JsonBoundary {
        match self {
            Self::Decode { .. } => JsonBoundary::Request,
            Self::Encode { .. } => JsonBoundary::Output,
        }
    }

    /// Returns the stable DTO or domain target name.
    #[must_use]
    pub fn target(&self) -> &str {
        match self {
            Self::Decode { target, .. } | Self::Encode { target, .. } => target,
        }
    }
}

/// A known HTTP header involved in SCIM boundary processing.
#[cfg(feature = "http")]
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum HttpHeader {
    /// `Content-Type`.
    ContentType,
    /// `Accept`.
    Accept,
    /// `Prefer`.
    Prefer,
    /// `Set-Txn`.
    SetTxn,
    /// `Location`.
    Location,
    /// `If-Match`.
    IfMatch,
    /// `If-None-Match`.
    IfNoneMatch,
}

/// A stable field involved in SCIM HTTP processing.
#[cfg(feature = "http")]
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum HttpField {
    /// Request path.
    Path,
    /// Request query.
    Query,
    /// A `Content-Type` parameter.
    ContentTypeParameter,
    /// An `Accept` media range.
    AcceptRange,
    /// An `Accept` quality value.
    AcceptQuality,
    /// A `Prefer` wait value.
    PreferWait,
    /// A conditional request header value.
    ConditionalHeader(HttpHeader),
    /// Asynchronous response status.
    AsyncStatus,
    /// Asynchronous transaction identifier.
    TransactionId,
    /// Asynchronous response location.
    Location,
    /// Server-generated response status.
    ResponseStatus,
}

/// The processing phase in which an HTTP boundary failed.
#[cfg(feature = "http")]
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum HttpPhase {
    /// Parse an inbound representation.
    Parse,
    /// Validate a parsed representation or metadata value.
    Validate,
    /// Build server-owned response metadata.
    Build,
    /// Emit a server-owned value as an HTTP header.
    Emit,
}

/// The owner of a value at an HTTP boundary.
#[cfg(feature = "http")]
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum HttpOrigin {
    /// Untrusted request input.
    Request,
    /// Server-owned output.
    Output,
}

/// An HTTP request or response boundary failed.
#[cfg(feature = "http")]
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum HttpError {
    /// Request media type is unsupported.
    #[error("unsupported SCIM request media type")]
    UnsupportedMediaType,
    /// No supported response representation is acceptable.
    #[error("no acceptable SCIM response media type")]
    NotAcceptable,
    /// A typed header value cannot be interpreted as visible text.
    #[error("failed to read {header:?} header during {phase:?} for {origin:?}: {source}")]
    HeaderToStr {
        /// Header being processed.
        header: HttpHeader,
        /// Processing phase.
        phase: HttpPhase,
        /// Value owner.
        origin: HttpOrigin,
        /// Concrete header-to-string conversion source.
        #[source]
        source: http::header::ToStrError,
    },
    /// A string cannot be represented as an HTTP header value.
    #[error("invalid {header:?} header during {phase:?} for {origin:?}: {source}")]
    HeaderValue {
        /// Header being processed.
        header: HttpHeader,
        /// Processing phase.
        phase: HttpPhase,
        /// Value owner.
        origin: HttpOrigin,
        /// Concrete header-value validation source.
        #[source]
        source: http::header::InvalidHeaderValue,
    },
    /// A numeric HTTP status cannot be represented by the HTTP crate.
    #[error("invalid HTTP status field {field:?} during {phase:?} for {origin:?}: {source}")]
    StatusCode {
        /// Stable field being processed.
        field: HttpField,
        /// Processing phase.
        phase: HttpPhase,
        /// Value owner.
        origin: HttpOrigin,
        /// Concrete status-code validation source.
        #[source]
        source: http::status::InvalidStatusCode,
    },
    /// An integer-valued HTTP field cannot be parsed.
    #[error("invalid integer HTTP field {field:?} during {phase:?} for {origin:?}: {source}")]
    Integer {
        /// Stable field being processed.
        field: HttpField,
        /// Processing phase.
        phase: HttpPhase,
        /// Value owner.
        origin: HttpOrigin,
        /// Concrete integer parser source.
        #[source]
        source: std::num::ParseIntError,
    },
    /// A floating-point HTTP field cannot be parsed.
    #[error("invalid decimal HTTP field {field:?} during {phase:?} for {origin:?}: {source}")]
    Float {
        /// Stable field being processed.
        field: HttpField,
        /// Processing phase.
        phase: HttpPhase,
        /// Value owner.
        origin: HttpOrigin,
        /// Concrete floating-point parser source.
        #[source]
        source: std::num::ParseFloatError,
    },
    /// A source-free HTTP field validation failed.
    #[error("invalid HTTP field {field:?} during {phase:?} for {origin:?}")]
    InvalidField {
        /// Stable field being processed.
        field: HttpField,
        /// Processing phase.
        phase: HttpPhase,
        /// Value owner.
        origin: HttpOrigin,
    },
}

#[cfg(feature = "http")]
impl HttpError {
    /// Returns the owner of the failed value when classification depends on it.
    #[must_use]
    pub const fn origin(&self) -> Option<HttpOrigin> {
        match self {
            Self::UnsupportedMediaType | Self::NotAcceptable => None,
            Self::HeaderToStr { origin, .. }
            | Self::HeaderValue { origin, .. }
            | Self::StatusCode { origin, .. }
            | Self::Integer { origin, .. }
            | Self::Float { origin, .. }
            | Self::InvalidField { origin, .. } => Some(*origin),
        }
    }
}

/// An ETag boundary failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ETagError {
    /// An inbound ETag does not use the required quoted syntax.
    #[error("invalid ETag syntax")]
    Syntax,
    /// An inbound ETag contains a character forbidden in an opaque tag.
    #[error("invalid ETag opaque value")]
    InvalidOpaque,
    /// An inbound ETag uses an invalid validator-strength marker.
    #[error("invalid ETag strength marker")]
    StrengthConstraint,
    /// Server-side ETag hashing failed while serializing the source value.
    #[error("failed to serialize value for ETag hashing: {source}")]
    Hash {
        /// Redacted JSON failure without the rejected value.
        #[source]
        source: RedactedJsonError,
    },
    /// A server-generated ETag cannot be emitted as an HTTP header value.
    #[cfg(feature = "http")]
    #[error("failed to emit ETag header: {source}")]
    HeaderEmission {
        /// Concrete HTTP header-value validation source.
        #[source]
        source: http::header::InvalidHeaderValue,
    },
}

/// A stable category for a known security-event payload DTO.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum SecurityEventPayloadKind {
    /// An RFC 9967 event whose payload must be empty.
    Empty,
    /// An RFC 9967 provisioning-event payload.
    Provisioning,
    /// An RFC 9967 asynchronous Bulk response payload.
    AsyncResponse,
}

/// A security-event request or output failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SecurityEventError {
    /// A semantic event field is invalid.
    #[error("invalid security-event field {field}")]
    InvalidValue {
        /// Stable public field name.
        field: String,
    },
    /// A known event payload cannot be decoded into its concrete DTO.
    #[error("failed to decode {kind:?} security-event payload: {source}")]
    PayloadDecode {
        /// Stable payload category that does not expose the event URI.
        kind: SecurityEventPayloadKind,
        /// Redacted JSON failure without the rejected value.
        #[source]
        source: RedactedJsonError,
    },
    /// Event output serialization failed.
    #[error("failed to serialize security event: {source}")]
    Output {
        /// Redacted JSON failure without the rejected value.
        #[source]
        source: RedactedJsonError,
    },
}
