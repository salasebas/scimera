//! Helpers for values that may be represented as one or many.

/// Wraps a single value as a one-item vector.
#[must_use]
pub fn one<T>(value: T) -> Vec<T> {
    vec![value]
}
