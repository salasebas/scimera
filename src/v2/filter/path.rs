//! SCIM attribute path representation.

use std::str::FromStr;

/// Parsed SCIM path.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ScimPath {
    raw: String,
}

impl ScimPath {
    /// Parses a SCIM path from its raw representation.
    pub fn parse(input: &str) -> Result<Self, crate::v2::ScimError> {
        let raw = input.trim();
        if raw.is_empty() {
            return Err(crate::v2::ScimError::invalid_path("path cannot be empty"));
        }
        validate_attribute_path(raw)?;
        Ok(Self {
            raw: raw.to_owned(),
        })
    }

    pub(crate) fn parse_sub_attribute(input: &str) -> Result<String, crate::v2::ScimError> {
        let value = input.trim();
        if value.is_empty() {
            return Err(crate::v2::ScimError::invalid_path(
                "sub-attribute cannot be empty",
            ));
        }
        if value.contains('.') {
            return Err(crate::v2::ScimError::invalid_path(
                "value-path sub-attribute cannot contain nested segments",
            ));
        }
        if value.contains(':') {
            return Err(crate::v2::ScimError::invalid_path(
                "value-path sub-attribute cannot be schema-qualified",
            ));
        }
        validate_segment(value)?;
        Ok(value.to_owned())
    }

    /// Returns the raw path.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.raw
    }

    /// Returns top-level and nested path components for JSON traversal.
    #[must_use]
    pub fn json_components(&self) -> Vec<String> {
        let components = self.schema_components();
        if components
            .first()
            .is_some_and(|component| is_top_level_schema(component))
        {
            components[1..].to_vec()
        } else {
            components
        }
    }

    pub(crate) fn schema_components(&self) -> Vec<String> {
        extension_components(&self.raw)
            .unwrap_or_else(|| self.raw.split('.').map(ToOwned::to_owned).collect())
    }

    pub(crate) fn is_schema_qualified(&self) -> bool {
        self.schema_components()
            .first()
            .is_some_and(|component| component.starts_with("urn:"))
    }

    pub(crate) fn filter_eq_ignore_attribute_case(&self, other: &Self) -> bool {
        let left = self.schema_components();
        let right = other.schema_components();
        if left.len() != right.len() {
            return false;
        }

        let left_schema_qualified = left
            .first()
            .is_some_and(|component| component.starts_with("urn:"));
        let right_schema_qualified = right
            .first()
            .is_some_and(|component| component.starts_with("urn:"));
        if left_schema_qualified || right_schema_qualified {
            return left_schema_qualified
                && right_schema_qualified
                && left[0] == right[0]
                && left[1..]
                    .iter()
                    .zip(&right[1..])
                    .all(|(left, right)| left.eq_ignore_ascii_case(right));
        }

        left.iter()
            .zip(&right)
            .all(|(left, right)| left.eq_ignore_ascii_case(right))
    }
}

impl std::fmt::Display for ScimPath {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.raw)
    }
}

impl FromStr for ScimPath {
    type Err = crate::v2::ScimError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::parse(input)
    }
}

fn extension_components(path: &str) -> Option<Vec<String>> {
    if !path.starts_with("urn:") {
        return None;
    }
    let (urn, rest) = path.rsplit_once(':')?;
    if rest.is_empty() {
        return None;
    }
    let mut components = vec![urn.to_owned()];
    components.extend(rest.split('.').map(ToOwned::to_owned));
    Some(components)
}

fn is_top_level_schema(schema: &str) -> bool {
    matches!(
        schema,
        crate::v2::CORE_USER_SCHEMA
            | crate::v2::CORE_GROUP_SCHEMA
            | crate::v2::SCHEMA_SCHEMA
            | crate::v2::RESOURCE_TYPE_SCHEMA
            | crate::v2::SERVICE_PROVIDER_CONFIG_SCHEMA
    )
}

fn validate_attribute_path(path: &str) -> Result<(), crate::v2::ScimError> {
    let attribute_path = if path.starts_with("urn:") {
        let (_, rest) = path.rsplit_once(':').ok_or_else(|| {
            crate::v2::ScimError::invalid_path("schema-qualified path must include an attribute")
        })?;
        if rest.is_empty() {
            return Err(crate::v2::ScimError::invalid_path(
                "schema-qualified path must include an attribute",
            ));
        }
        rest
    } else {
        path
    };

    let mut segments = attribute_path.split('.');
    let Some(attribute) = segments.next() else {
        return Err(crate::v2::ScimError::invalid_path("path cannot be empty"));
    };
    validate_segment(attribute)?;

    if let Some(sub_attribute) = segments.next() {
        validate_segment(sub_attribute)?;
    }

    if segments.next().is_some() {
        return Err(crate::v2::ScimError::invalid_path(
            "path can contain at most one sub-attribute",
        ));
    }

    Ok(())
}

fn validate_segment(segment: &str) -> Result<(), crate::v2::ScimError> {
    if segment.is_empty() {
        return Err(crate::v2::ScimError::invalid_path(
            "path segment cannot be empty",
        ));
    }
    let mut chars = segment.chars();
    let Some(first) = chars.next() else {
        return Err(crate::v2::ScimError::invalid_path(
            "path segment cannot be empty",
        ));
    };
    if !first.is_ascii_alphabetic()
        || chars.any(|ch| !(ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_')))
    {
        return Err(crate::v2::ScimError::invalid_path(format!(
            "invalid path segment: {segment}"
        )));
    }
    Ok(())
}
