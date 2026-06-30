//! Standard SCIM error type identifiers.

/// Standard SCIM `scimType` values.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum ScimType {
    /// `invalidFilter`
    InvalidFilter,
    /// `invalidPath`
    InvalidPath,
    /// `invalidValue`
    InvalidValue,
    /// `invalidVers`
    InvalidVers,
    /// `invalidSyntax`
    InvalidSyntax,
    /// `mutability`
    Mutability,
    /// `uniqueness`
    Uniqueness,
    /// `tooMany`
    TooMany,
    /// `noTarget`
    NoTarget,
    /// `invalidCursor`
    InvalidCursor,
    /// `expiredCursor`
    ExpiredCursor,
    /// `invalidCount`
    InvalidCount,
    /// `sensitive`
    Sensitive,
}

impl ScimType {
    /// Parses a standard SCIM error type.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "invalidFilter" => Some(Self::InvalidFilter),
            "invalidPath" => Some(Self::InvalidPath),
            "invalidValue" => Some(Self::InvalidValue),
            "invalidVers" => Some(Self::InvalidVers),
            "invalidSyntax" => Some(Self::InvalidSyntax),
            "mutability" => Some(Self::Mutability),
            "uniqueness" => Some(Self::Uniqueness),
            "tooMany" => Some(Self::TooMany),
            "noTarget" => Some(Self::NoTarget),
            "invalidCursor" => Some(Self::InvalidCursor),
            "expiredCursor" => Some(Self::ExpiredCursor),
            "invalidCount" => Some(Self::InvalidCount),
            "sensitive" => Some(Self::Sensitive),
            _ => None,
        }
    }

    /// Returns the wire value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InvalidFilter => "invalidFilter",
            Self::InvalidPath => "invalidPath",
            Self::InvalidValue => "invalidValue",
            Self::InvalidVers => "invalidVers",
            Self::InvalidSyntax => "invalidSyntax",
            Self::Mutability => "mutability",
            Self::Uniqueness => "uniqueness",
            Self::TooMany => "tooMany",
            Self::NoTarget => "noTarget",
            Self::InvalidCursor => "invalidCursor",
            Self::ExpiredCursor => "expiredCursor",
            Self::InvalidCount => "invalidCount",
            Self::Sensitive => "sensitive",
        }
    }
}

impl serde::Serialize for ScimType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
