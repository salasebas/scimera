//! Malformed filters kept as data.

use crate::v2::{
    error::FilterError, filter::parser, redaction::Redacted, Filter, ScimError, ScimLimits,
};

/// A malformed filter from a request that is otherwise valid.
///
/// Get one from [`TolerantQuery`](crate::v2::TolerantQuery).
///
/// `Debug` redacts the filter text, which can hold a password or personal
/// data. `Display` includes it, so do not log it.
pub struct InvalidFilter {
    raw: String,
    error: FilterError,
}

impl InvalidFilter {
    pub(crate) fn parse(raw: &str, limits: ScimLimits) -> Result<Filter, Self> {
        parser::parse(raw, limits).map_err(|error| Self {
            raw: raw.to_owned(),
            error: match error {
                ScimError::Filter(error) => error,
                _ => FilterError::Malformed {
                    position: 0,
                    diagnostic: "filter parser returned a non-filter error".to_owned(),
                },
            },
        })
    }

    /// Returns the filter text as the client sent it.
    #[must_use]
    pub fn raw(&self) -> &str {
        &self.raw
    }

    /// Returns the reason that the filter is malformed.
    #[must_use]
    pub const fn error(&self) -> &FilterError {
        &self.error
    }
}

impl std::fmt::Debug for InvalidFilter {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { raw: _, error } = self;
        formatter
            .debug_struct("InvalidFilter")
            .field("raw", &Redacted)
            .field("error", error)
            .finish()
    }
}

impl std::fmt::Display for InvalidFilter {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "invalid SCIM filter {:?}: {}",
            self.raw, self.error
        )
    }
}

impl std::error::Error for InvalidFilter {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.error)
    }
}

impl From<InvalidFilter> for ScimError {
    fn from(value: InvalidFilter) -> Self {
        value.error.into()
    }
}
