//! Case-insensitive string helpers.

/// Returns true when two ASCII strings match case-insensitively.
#[must_use]
pub fn eq_ignore_ascii_case(left: &str, right: &str) -> bool {
    left.eq_ignore_ascii_case(right)
}
