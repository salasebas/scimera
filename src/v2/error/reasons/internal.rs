//! Internal resource, output, registry, serialization, and invariant faults.

/// A server-owned operation failed and must not expose diagnostics on the wire.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum InternalError {
    /// Server-owned serialization failed.
    #[error("internal serialization failed: {source}")]
    Serialization {
        /// Concrete serde diagnostic source.
        #[source]
        source: serde_json::Error,
    },
    /// Server-owned resource state is malformed.
    #[error("internal resource fault: {diagnostic}")]
    Resource {
        /// Diagnostic text intended for logs, not protocol responses.
        diagnostic: String,
    },
    /// Server output construction failed.
    #[error("internal output fault: {diagnostic}")]
    Output {
        /// Diagnostic text intended for logs, not protocol responses.
        diagnostic: String,
    },
    /// Server registry state is inconsistent.
    #[error("internal registry fault: {diagnostic}")]
    Registry {
        /// Diagnostic text intended for logs, not protocol responses.
        diagnostic: String,
    },
    /// An internal invariant was violated.
    #[error("internal invariant failed: {diagnostic}")]
    Invariant {
        /// Diagnostic text intended for logs, not protocol responses.
        diagnostic: String,
    },
}
