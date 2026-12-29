//! SCIM pagination helpers.

use std::fmt;

use crate::v2::{error::SearchError, redaction::Redacted, ScimError};

/// SCIM pagination method advertised by ServiceProviderConfig.
///
/// Deserialization ignores case, the RFC 7643 section 2.2 default.
#[derive(Debug, Clone, Copy, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PaginationMethod {
    /// RFC 7644 index pagination with `startIndex`.
    Index,
    /// RFC 9865 cursor pagination with `cursor`.
    Cursor,
}

impl<'de> serde::Deserialize<'de> for PaginationMethod {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = <String as serde::Deserialize>::deserialize(deserializer)?;
        if value.eq_ignore_ascii_case("index") {
            Ok(Self::Index)
        } else if value.eq_ignore_ascii_case("cursor") {
            Ok(Self::Cursor)
        } else {
            Err(serde::de::Error::unknown_variant(
                &value,
                &["index", "cursor"],
            ))
        }
    }
}

/// The page that a provider with cursor support must serve.
///
/// `Debug` redacts the cursor.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum PageRequest<'q> {
    /// Serve a window that starts at `startIndex`.
    Index(Pagination),
    /// Serve a page by RFC 9865 cursor.
    Cursor {
        /// Token from an earlier response, or `None` for the first page.
        cursor: Option<&'q str>,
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

/// An index page, no larger than the configured maximum.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Pagination {
    start_index: usize,
    count: usize,
}

impl Pagination {
    pub(super) const fn new(start_index: usize, count: usize) -> Self {
        Self { start_index, count }
    }

    /// Returns the one-based index of the first result.
    #[must_use]
    pub const fn start_index(self) -> usize {
        self.start_index
    }

    /// Returns the maximum number of resources to return.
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
