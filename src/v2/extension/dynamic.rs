//! Dynamic extension value.

use crate::v2::redaction::Redacted;

/// Runtime extension data keyed by schema URN.
///
/// `Debug` redacts `value`.
#[derive(Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct DynamicExtension {
    /// Extension schema URN.
    pub urn: String,
    /// Extension body.
    pub value: serde_json::Value,
}

impl std::fmt::Debug for DynamicExtension {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { urn, value: _ } = self;
        formatter
            .debug_struct("DynamicExtension")
            .field("urn", urn)
            .field("value", &Redacted)
            .finish()
    }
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
