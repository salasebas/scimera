//! SCIM pagination helpers.

use crate::v2::{error::SearchError, ScimError, ScimLimits};

/// SCIM pagination method advertised by ServiceProviderConfig.
#[derive(Debug, Clone, Copy, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PaginationMethod {
    /// RFC 7644 index pagination with `startIndex`.
    Index,
    /// RFC 9865 cursor pagination with `cursor`.
    Cursor,
}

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
            return Err(SearchError::InvalidStartIndex.into());
        }
        if count > max_count {
            return Err(SearchError::InvalidCount {
                actual: count,
                maximum: max_count,
            }
            .into());
        }
        Ok(Self { start_index, count })
    }

    pub(crate) fn normalize_start_index(value: i128) -> Result<usize, ScimError> {
        if value <= 0 {
            return Ok(1);
        }
        usize::try_from(value).map_err(|_| SearchError::InvalidStartIndex.into())
    }

    pub(crate) fn normalize_count(value: i128) -> Result<usize, ScimError> {
        if value < 0 {
            return Ok(0);
        }
        usize::try_from(value).map_err(|_| {
            SearchError::InvalidCount {
                actual: usize::MAX,
                maximum: usize::MAX,
            }
            .into()
        })
    }

    /// Returns the zero-based offset.
    #[must_use]
    pub const fn offset(self) -> usize {
        self.start_index - 1
    }
}

pub(crate) fn validate_cursor(value: &str) -> Result<(), ScimError> {
    if value.bytes().all(is_unreserved_uri_byte) {
        Ok(())
    } else {
        Err(SearchError::InvalidCursor.into())
    }
}

pub(crate) fn validate_optional_cursor(value: Option<&str>) -> Result<(), ScimError> {
    if let Some(value) = value {
        validate_cursor(value)?;
    }
    Ok(())
}

const fn is_unreserved_uri_byte(value: u8) -> bool {
    matches!(
        value,
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~'
    )
}
