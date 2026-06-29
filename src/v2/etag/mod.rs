//! SCIM ETag parsing and helpers.

pub mod hash;
pub mod parser;
pub mod strong;
pub mod weak;

pub use hash::weak_sha256;

/// Parsed SCIM entity tag.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum ETag {
    /// Strong ETag.
    Strong(String),
    /// Weak ETag.
    Weak(String),
}

impl ETag {
    /// Parses a strong or weak ETag.
    pub fn parse(input: &str) -> Result<Self, crate::v2::ScimError> {
        parser::parse_etag(input)
    }

    /// Creates a weak ETag from an opaque value.
    #[must_use]
    pub fn weak(value: impl Into<String>) -> Self {
        Self::Weak(value.into())
    }

    /// Creates a strong ETag from an opaque value.
    #[must_use]
    pub fn strong(value: impl Into<String>) -> Self {
        Self::Strong(value.into())
    }

    /// Builds a stable weak SHA-256 ETag from a serializable value.
    pub fn weak_sha256<T: serde::Serialize>(value: &T) -> Result<Self, crate::v2::ScimError> {
        hash::weak_sha256(value)
    }

    /// Returns the opaque tag value without quotes.
    #[must_use]
    pub fn value(&self) -> &str {
        match self {
            Self::Strong(value) | Self::Weak(value) => value,
        }
    }

    /// Returns true when this is a weak ETag.
    #[must_use]
    pub const fn is_weak(&self) -> bool {
        matches!(self, Self::Weak(_))
    }
}

impl std::fmt::Display for ETag {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Strong(value) => write!(formatter, "\"{value}\""),
            Self::Weak(value) => write!(formatter, "W/\"{value}\""),
        }
    }
}

impl serde::Serialize for ETag {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
