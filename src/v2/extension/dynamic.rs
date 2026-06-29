//! Dynamic extension value.

/// Runtime extension data keyed by schema URN.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct DynamicExtension {
    /// Extension schema URN.
    pub urn: String,
    /// Extension body.
    pub value: serde_json::Value,
}

impl DynamicExtension {
    /// Creates a dynamic extension.
    #[must_use]
    pub fn new(urn: impl Into<String>, value: serde_json::Value) -> Self {
        Self {
            urn: urn.into(),
            value,
        }
    }
}
