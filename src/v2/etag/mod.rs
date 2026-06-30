//! SCIM ETag parsing and helpers.

pub mod hash;
pub mod parser;
pub mod strong;
pub mod weak;

pub use hash::weak_sha256;

/// Parsed SCIM entity tag.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct ETag {
    kind: ETagKind,
    value: String,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
enum ETagKind {
    Strong,
    Weak,
}

impl ETag {
    /// Parses a strong or weak ETag.
    pub fn parse(input: &str) -> Result<Self, crate::v2::ScimError> {
        parser::parse_etag(input)
    }

    /// Creates a weak ETag from an opaque value.
    pub fn weak(value: impl Into<String>) -> Result<Self, crate::v2::ScimError> {
        let value = value.into();
        parser::validate_opaque_tag(&value)?;

        Ok(Self {
            kind: ETagKind::Weak,
            value,
        })
    }

    /// Creates a strong ETag from an opaque value.
    pub fn strong(value: impl Into<String>) -> Result<Self, crate::v2::ScimError> {
        let value = value.into();
        parser::validate_opaque_tag(&value)?;

        Ok(Self {
            kind: ETagKind::Strong,
            value,
        })
    }

    /// Builds a stable weak SHA-256 ETag from a serializable value.
    pub fn weak_sha256<T: serde::Serialize>(value: &T) -> Result<Self, crate::v2::ScimError> {
        hash::weak_sha256(value)
    }

    /// Returns the opaque tag value without quotes.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Returns true when this is a weak ETag.
    #[must_use]
    pub const fn is_weak(&self) -> bool {
        matches!(self.kind, ETagKind::Weak)
    }
}

impl std::fmt::Display for ETag {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.kind {
            ETagKind::Strong => write!(formatter, "\"{}\"", self.value),
            ETagKind::Weak => write!(formatter, "W/\"{}\"", self.value),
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
