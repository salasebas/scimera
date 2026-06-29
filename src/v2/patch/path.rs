//! SCIM PATCH path representation.

use std::str::FromStr;

use crate::v2::{Filter, ScimError, ScimPath};

/// Parsed PATCH path.
#[derive(Debug, Clone, PartialEq)]
pub struct PatchPath {
    /// Base path.
    pub base: ScimPath,
    /// Optional value filter.
    pub filter: Option<Filter>,
    /// Optional sub-attribute after a value filter.
    pub sub_attr: Option<String>,
}

impl PatchPath {
    /// Parses a PATCH path.
    pub fn parse(input: &str) -> Result<Self, ScimError> {
        let input = input.trim();
        if input.is_empty() {
            return Err(ScimError::invalid_path("PATCH path cannot be empty"));
        }

        if let Some((base, rest)) = input.split_once('[') {
            let (filter_text, suffix) = rest
                .split_once(']')
                .ok_or_else(|| ScimError::invalid_path("unterminated value-path filter"))?;
            let suffix = match suffix {
                "" => None,
                value => {
                    let value = value.strip_prefix('.').ok_or_else(|| {
                        ScimError::invalid_path("unexpected text after value-path filter")
                    })?;
                    Some(ScimPath::parse_sub_attribute(value)?)
                }
            };
            Ok(Self {
                base: ScimPath::parse(base)?,
                filter: Some(Filter::parse(filter_text)?),
                sub_attr: suffix,
            })
        } else {
            Ok(Self {
                base: ScimPath::parse(input)?,
                filter: None,
                sub_attr: None,
            })
        }
    }
}

impl FromStr for PatchPath {
    type Err = ScimError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::parse(input)
    }
}

impl std::fmt::Display for PatchPath {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.base)?;
        if let Some(filter) = &self.filter {
            write!(formatter, "[{filter}]")?;
        }
        if let Some(sub_attr) = &self.sub_attr {
            write!(formatter, ".{sub_attr}")?;
        }
        Ok(())
    }
}

impl serde::Serialize for PatchPath {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> serde::Deserialize<'de> for PatchPath {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <String as serde::Deserialize>::deserialize(deserializer)?;
        Self::parse(&value).map_err(serde::de::Error::custom)
    }
}
