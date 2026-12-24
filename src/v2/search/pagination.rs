//! SCIM pagination helpers.

use crate::v2::{error::SearchError, ScimError};

/// SCIM pagination method advertised by ServiceProviderConfig.
#[derive(Debug, Clone, Copy, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PaginationMethod {
    /// RFC 7644 index pagination with `startIndex`.
    Index,
    /// RFC 9865 cursor pagination with `cursor`.
    Cursor,
}

/// The page that a client asked for.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum Paging<'q> {
    /// The request has no `startIndex`, `count`, or `cursor`. The service
    /// chooses how much to return.
    Unspecified,
    /// RFC 7644 index pagination.
    Index(Pagination),
    /// RFC 9865 cursor pagination.
    Cursor {
        /// Opaque token from an earlier response. The first request sends an
        /// empty token.
        cursor: &'q str,
        /// Requested item count.
        count: usize,
    },
}

/// A checked index page.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Pagination {
    start_index: usize,
    count: usize,
}

impl Pagination {
    pub(crate) fn with_max_count(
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

    /// Returns the one-based index of the first result.
    #[must_use]
    pub const fn start_index(self) -> usize {
        self.start_index
    }

    /// Returns the requested item count.
    #[must_use]
    pub const fn count(self) -> usize {
        self.count
    }

    /// Returns the page of `matches`, or an empty slice past the end.
    #[must_use]
    pub fn slice<T>(self, matches: &[T]) -> &[T] {
        let rest = matches.get(self.offset()..).unwrap_or_default();
        &rest[..self.count.min(rest.len())]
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
            SearchError::FieldParse {
                field: "count",
                expected: "integer",
                actual: None,
            }
            .into()
        })
    }

    /// Returns the zero-based offset of the first result.
    #[must_use]
    pub const fn offset(self) -> usize {
        self.start_index - 1
    }
}

/// The page that a provider with cursor support must serve.
///
/// `Debug` output redacts the cursor.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum PageRequest<'a> {
    /// Serve a window that starts at `startIndex`.
    Index(Pagination),
    /// Serve a page by RFC 9865 cursor.
    Cursor {
        /// Cursor from an earlier page, or `None` for the first page.
        cursor: Option<&'a str>,
        /// Maximum number of resources to return.
        count: usize,
    },
}

impl fmt::Debug for PageRequest<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Index(page) => formatter.debug_tuple("Index").field(page).finish(),
            Self::Cursor { cursor, count } => formatter
                .debug_struct("Cursor")
                .field("cursor", &cursor.map(|_| Redacted))
                .field("count", count)
                .finish(),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct PageFields<'a> {
    pub(crate) start_index: Option<usize>,
    pub(crate) count: Option<usize>,
    pub(crate) cursor: Option<&'a str>,
}

impl<'a> PageFields<'a> {
    pub(crate) fn index_page(self, default_count: usize, limits: ScimLimits) -> Pagination {
        Pagination {
            start_index: self.start_index.unwrap_or(1).max(1),
            count: self.effective_count(default_count, limits),
        }
    }

    pub(crate) fn page(
        self,
        default_method: PaginationMethod,
        default_count: usize,
        limits: ScimLimits,
    ) -> Result<PageRequest<'a>, ScimError> {
        validate_optional_cursor(self.cursor)?;
        let method = match (self.start_index, self.cursor) {
            (Some(_), Some(_)) => return Err(SearchError::InvalidCursor.into()),
            (Some(_), None) => PaginationMethod::Index,
            (None, Some(_)) => PaginationMethod::Cursor,
            (None, None) => default_method,
        };
        Ok(match method {
            PaginationMethod::Index => PageRequest::Index(self.index_page(default_count, limits)),
            PaginationMethod::Cursor => PageRequest::Cursor {
                cursor: self.cursor.filter(|cursor| !cursor.is_empty()),
                count: self.effective_count(default_count, limits),
            },
        })
    }

    pub(crate) fn reject_excess_count(self, limits: ScimLimits) -> Result<(), ScimError> {
        let maximum = limits.max_search_results;
        match self.count {
            Some(actual) if actual > maximum => {
                Err(SearchError::InvalidCount { actual, maximum }.into())
            }
            _ => Ok(()),
        }
    }

    fn effective_count(self, default_count: usize, limits: ScimLimits) -> usize {
        self.count
            .unwrap_or(default_count)
            .min(limits.max_search_results)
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

pub(crate) fn validate_page_request(
    start_index: Option<usize>,
    count: Option<usize>,
    cursor: Option<&str>,
    max_count: usize,
) -> Result<(), ScimError> {
    validate_optional_cursor(cursor)?;
    if cursor.is_some() && start_index.is_some() {
        return Err(SearchError::InvalidCursor.into());
    }
    if cursor.is_some() && start_index.is_none() {
        if let Some(count) = count {
            Pagination::with_max_count(1, count, max_count)?;
        }
        return Ok(());
    }
    if start_index.is_none() && count.is_none() {
        return Ok(());
    }
    Pagination::with_max_count(start_index.unwrap_or(1), count.unwrap_or(0), max_count)?;
    Ok(())
}

const fn is_unreserved_uri_byte(value: u8) -> bool {
    matches!(
        value,
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~'
    )
}
