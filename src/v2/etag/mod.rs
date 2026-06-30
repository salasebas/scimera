//! SCIM ETag parsing and helpers.

pub mod hash;
pub mod parser;
pub mod strong;
pub mod weak;

pub use hash::weak_sha256;

use crate::v2::ScimError;

/// Parsed SCIM entity tag.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct ETag {
    strength: ETagStrength,
    value: String,
}

/// HTTP entity-tag validator strength.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum ETagStrength {
    /// Strong ETag.
    Strong,
    /// Weak ETag.
    Weak,
}

impl ETag {
    /// Parses a strong or weak ETag.
    pub fn parse(input: &str) -> Result<Self, ScimError> {
        parser::parse_etag(input)
    }

    /// Creates a weak ETag from an opaque value.
    pub fn weak(value: impl Into<String>) -> Result<Self, ScimError> {
        Self::new(ETagStrength::Weak, value)
    }

    /// Creates a strong ETag from an opaque value.
    pub fn strong(value: impl Into<String>) -> Result<Self, ScimError> {
        Self::new(ETagStrength::Strong, value)
    }

    /// Builds a stable weak SHA-256 ETag from a serializable value.
    pub fn weak_sha256<T: serde::Serialize>(value: &T) -> Result<Self, ScimError> {
        hash::weak_sha256(value)
    }

    /// Creates an ETag from a validator strength and opaque value.
    pub fn new(strength: ETagStrength, value: impl Into<String>) -> Result<Self, ScimError> {
        let value = value.into();
        validate_opaque_tag(&value)?;
        Ok(Self { strength, value })
    }

    /// Returns the entity-tag validator strength.
    #[must_use]
    pub const fn strength(&self) -> ETagStrength {
        self.strength
    }

    /// Returns the opaque tag value without quotes.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Returns true when this is a weak ETag.
    #[must_use]
    pub const fn is_weak(&self) -> bool {
        matches!(self.strength, ETagStrength::Weak)
    }

    /// Builds a typed HTTP header value for safe adapter emission.
    #[cfg(feature = "http")]
    pub fn to_header_value(&self) -> Result<http::HeaderValue, ScimError> {
        http::HeaderValue::from_bytes(self.to_string().as_bytes()).map_err(|error| {
            ScimError::invalid_value(format!("invalid ETag header value: {error}"))
        })
    }
}

impl std::fmt::Display for ETag {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.strength {
            ETagStrength::Strong => write!(formatter, "\"{}\"", self.value),
            ETagStrength::Weak => write!(formatter, "W/\"{}\"", self.value),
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

pub(crate) fn validate_opaque_tag(value: &str) -> Result<(), ScimError> {
    if value.bytes().all(is_etagc) {
        Ok(())
    } else {
        Err(ScimError::invalid_value(
            "ETag opaque value contains an invalid character",
        ))
    }
}

fn is_etagc(byte: u8) -> bool {
    byte == 0x21 || (0x23..=0x7e).contains(&byte) || byte >= 0x80
}
