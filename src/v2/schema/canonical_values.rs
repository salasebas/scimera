//! Canonical value helpers.

/// Returns true when `value` is in `canonical_values`, using exact matching.
#[must_use]
pub fn contains(canonical_values: &[String], value: &str) -> bool {
    canonical_values.iter().any(|candidate| candidate == value)
}
