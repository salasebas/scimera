//! Tolerant filter parsing helpers for server request handling.

use crate::v2::{error::FilterError, redaction::Redacted, Filter, ScimError};

/// Captures an invalid filter without discarding the surrounding request.
///
/// `Debug` redacts `raw`, which can hold a password or personal data.
/// `Display` includes `raw`, so do not log it.
pub struct InvalidFilter {
    /// Original filter string as received from the wire.
    pub raw: String,
    /// Parse error produced by the strict filter parser.
    pub error: FilterError,
}

impl InvalidFilter {
    /// Creates a captured invalid filter.
    #[must_use]
    pub fn new(raw: impl Into<String>, error: FilterError) -> Self {
        Self {
            raw: raw.into(),
            error,
        }
    }

    /// Converts the captured parse failure into a SCIM `invalidFilter` error.
    #[must_use]
    pub fn into_scim_error(self) -> ScimError {
        self.error.into()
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
        value.into_scim_error()
    }
}

/// Deserialize-side wrapper that keeps malformed filters as data.
///
/// `MaybeFilter` intentionally does not implement `Serialize`. Outbound SCIM
/// messages should serialize the inner [`Filter`] from the [`Self::Valid`]
/// variant instead.
#[derive(Debug)]
pub enum MaybeFilter {
    /// The filter string parsed successfully.
    Valid(Filter),
    /// The filter string did not parse.
    Invalid(InvalidFilter),
}

impl MaybeFilter {
    /// Parses a wire filter string without returning an error for invalid input.
    #[must_use]
    pub fn parse(raw: &str) -> Self {
        match Filter::parse(raw) {
            Ok(filter) => Self::Valid(filter),
            Err(ScimError::Filter(error)) => Self::Invalid(InvalidFilter::new(raw, error)),
            Err(_) => Self::Invalid(InvalidFilter::new(
                raw,
                FilterError::Malformed {
                    position: 0,
                    diagnostic: "filter parser returned a non-filter error".to_owned(),
                },
            )),
        }
    }

    /// Parses a wire filter string with explicit limits.
    #[must_use]
    pub fn parse_with_limits(raw: &str, limits: crate::v2::ScimLimits) -> Self {
        match Filter::parse_with_limits(raw, limits) {
            Ok(filter) => Self::Valid(filter),
            Err(ScimError::Filter(error)) => Self::Invalid(InvalidFilter::new(raw, error)),
            Err(_) => Self::Invalid(InvalidFilter::new(
                raw,
                FilterError::Malformed {
                    position: 0,
                    diagnostic: "filter parser returned a non-filter error".to_owned(),
                },
            )),
        }
    }

    /// Returns the valid filter, when parsing succeeded.
    #[must_use]
    pub fn as_filter(&self) -> Option<&Filter> {
        match self {
            Self::Valid(filter) => Some(filter),
            Self::Invalid(_) => None,
        }
    }

    /// Returns the captured invalid filter, when parsing failed.
    #[must_use]
    pub fn invalid(&self) -> Option<&InvalidFilter> {
        match self {
            Self::Valid(_) => None,
            Self::Invalid(error) => Some(error),
        }
    }

    /// Converts into a strict filter or a SCIM `invalidFilter` error.
    pub fn into_filter(self) -> Result<Filter, ScimError> {
        match self {
            Self::Valid(filter) => Ok(filter),
            Self::Invalid(error) => Err(error.into()),
        }
    }
}

impl<'de> serde::Deserialize<'de> for MaybeFilter {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <String as serde::Deserialize>::deserialize(deserializer)?;
        Ok(Self::parse(&value))
    }
}
