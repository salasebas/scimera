//! SCIM pagination helpers.

use crate::v2::{ScimError, ScimLimits, ScimStatus, ScimType};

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
            return Err(invalid_count(format!(
                "count exceeds maximum result limit: {max_count}"
            )));
        }
        Ok(Self { start_index, count })
    }

    pub(crate) fn normalize_start_index(value: i128) -> Result<usize, ScimError> {
        if value <= 0 {
            return Ok(1);
        }
        usize::try_from(value).map_err(|_| ScimError::invalid_value("startIndex is too large"))
    }

    pub(crate) fn normalize_count(value: i128) -> Result<usize, ScimError> {
        if value < 0 {
            return Ok(0);
        }
        usize::try_from(value).map_err(|_| invalid_count("count exceeds maximum result limit"))
    }

    /// Returns the zero-based offset.
    #[must_use]
    pub const fn offset(self) -> usize {
        self.start_index - 1
    }
}

pub(crate) fn invalid_count(detail: impl Into<String>) -> ScimError {
    ScimError::new(
        ScimStatus::BAD_REQUEST,
        Some(ScimType::InvalidCount),
        detail,
    )
}
