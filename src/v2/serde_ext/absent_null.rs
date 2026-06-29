//! Helpers for absent/null-sensitive fields.

/// Returns true if a value is JSON null.
#[must_use]
pub fn is_null(value: &serde_json::Value) -> bool {
    value.is_null()
}
