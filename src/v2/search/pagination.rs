//! SCIM pagination helpers.

use crate::v2::ScimError;

/// Validated SCIM pagination.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Pagination {
    /// One-based SCIM start index.
    pub start_index: usize,
    /// Requested item count.
    pub count: usize,
}

impl Pagination {
    /// Creates validated pagination.
    pub fn new(start_index: usize, count: usize) -> Result<Self, ScimError> {
        if start_index == 0 {
            return Err(ScimError::invalid_value("startIndex must be one-based"));
        }
        Ok(Self { start_index, count })
    }

    /// Returns the zero-based offset.
    #[must_use]
    pub const fn offset(self) -> usize {
        self.start_index - 1
    }
}
