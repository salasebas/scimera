//! SCIM pagination helpers.

use crate::v2::{ScimError, ScimLimits};

/// Validated SCIM pagination.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Pagination {
    /// One-based SCIM start index.
    pub start_index: usize,
    /// Requested item count.
    pub count: usize,
}

impl Pagination {
    /// Creates validated pagination with the default SCIM result limit.
    pub fn new(start_index: usize, count: usize) -> Result<Self, ScimError> {
        Self::with_max_count(start_index, count, ScimLimits::default().max_search_results)
    }

    /// Creates validated pagination with an explicit maximum result count.
    pub fn with_max_count(
        start_index: usize,
        count: usize,
        max_count: usize,
    ) -> Result<Self, ScimError> {
        if start_index == 0 {
            return Err(ScimError::invalid_value("startIndex must be one-based"));
        }
        if count > max_count {
            return Err(ScimError::too_many(format!(
                "count exceeds maximum result limit: {max_count}"
            )));
        }
        Ok(Self { start_index, count })
    }

    /// Returns the zero-based offset.
    #[must_use]
    pub const fn offset(self) -> usize {
        self.start_index - 1
    }
}
