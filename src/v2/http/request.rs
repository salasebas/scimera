//! Framework-neutral request normalization placeholders.

/// Minimal normalized SCIM request data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScimHttpRequest {
    /// Request path.
    pub path: String,
    /// Query string.
    pub query: Option<String>,
}
