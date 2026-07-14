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

/// A service-layer lookup or uniqueness outcome failed.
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
}
