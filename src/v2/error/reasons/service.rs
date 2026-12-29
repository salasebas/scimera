//! Service and persistence outcome reasons.

/// Scope at which a service adapter enforces uniqueness.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum UniquenessScope {
    /// Unique within the service provider.
    Server,
    /// Unique across the adapter's global authority.
    Global,
}

/// A failure that only the service can detect.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ServiceError {
    /// The requested resource does not exist.
    #[error("resource {resource} was not found")]
    NotFound {
        /// Stable resource type name.
        resource: String,
    },
    /// The requested resource state conflicts with existing state.
    #[error("resource {resource} conflicts with existing state")]
    Conflict {
        /// Stable resource type name.
        resource: String,
    },
    /// A uniqueness constraint rejected an attribute.
    #[error("attribute {attribute} is not unique")]
    Uniqueness {
        /// Public attribute path.
        attribute: String,
        /// Stable uniqueness scope.
        scope: UniquenessScope,
    },
    /// A request precondition such as `If-Match` failed.
    #[error("the request precondition failed")]
    PreconditionFailed,
    /// A query matches more results than the service is willing to process.
    #[error("the query matches too many results")]
    TooManyResults,
    /// The request URI carries information that the service calls sensitive.
    #[error("the request URI contains sensitive information")]
    SensitiveUri,
}
