//! SCIM PATCH path representation.

use std::str::FromStr;

use crate::v2::{
    error::{FilterError, PathError},
    filter::parser::parse_value_filter,
    Filter, ScimError, ScimLimits, ScimPath,
};

/// Parsed PATCH path.
///
/// Parse program-written paths with [`str::parse`], which uses the default
/// limits. [`Scim::patch`](crate::v2::Scim::patch) parses request paths with
/// the configured limits.
///
/// `Debug` redacts the literals in the filter. `Display` writes the SCIM text
/// with its literals, so do not log it.
#[derive(Debug, Clone, PartialEq)]
pub struct PatchPath {
    pub(super) base: ScimPath,
    pub(super) filter: Option<Filter>,
    pub(super) sub_attribute: Option<String>,
}

impl PatchPath {
    /// Returns the attribute path before any value filter.
    #[must_use]
    pub const fn base(&self) -> &ScimPath {
        &self.base
    }

    /// Returns the value filter between brackets.
    #[must_use]
    pub const fn filter(&self) -> Option<&Filter> {
        self.filter.as_ref()
    }

    /// Returns the sub-attribute after the value filter.
    ///
    /// A path without a filter keeps its sub-attribute in [`Self::base`].
    #[must_use]
    pub fn sub_attribute(&self) -> Option<&str> {
        self.sub_attribute.as_deref()
    }

    pub(super) fn parse(input: &str, limits: ScimLimits) -> Result<Self, ScimError> {
        let input = input.trim();
        if input.is_empty() {
            return Err(PathError::Empty.into());
        }

        if let Some(open) = input.find('[') {
            let close = find_value_filter_end(input, open)?;
            let base = &input[..open];
            let filter_text = &input[open + 1..close];
            let suffix = &input[close + 1..];
            let suffix = match suffix {
                "" => None,
                value => {
                    let value = value.strip_prefix('.').ok_or_else(|| {
                        ScimError::from(PathError::Malformed {
                            diagnostic: "unexpected text after value-path filter".to_owned(),
                        })
                    })?;
                    Some(ScimPath::parse_sub_attribute(value)?)
                }
            };
            Ok(Self {
                base: ScimPath::parse(base)?,
                filter: Some(parse_patch_value_filter(filter_text, limits)?),
                sub_attribute: suffix,
            })
        } else {
            Ok(Self {
                base: ScimPath::parse(input)?,
                filter: None,
                sub_attribute: None,
            })
        }
    }
}

fn parse_patch_value_filter(input: &str, limits: ScimLimits) -> Result<Filter, ScimError> {
    let filter = parse_value_filter(input, limits)?;
    ensure_patch_value_filter_paths_are_relative(&filter)?;
    Ok(filter)
}

fn ensure_patch_value_filter_paths_are_relative(filter: &Filter) -> Result<(), ScimError> {
    match filter {
        Filter::Compare { path, .. } | Filter::Present { path } => {
            if path.is_schema_qualified() {
                return Err(FilterError::Grammar {
                    position: 0,
                    expected: "relative attribute path in PATCH value filter",
                }
                .into());
            }
            Ok(())
        }
        Filter::And(operands) | Filter::Or(operands) => operands
            .iter()
            .try_for_each(ensure_patch_value_filter_paths_are_relative),
        Filter::Not(inner) => ensure_patch_value_filter_paths_are_relative(inner),
        Filter::ValuePath { .. } => Err(FilterError::Grammar {
            position: 0,
            expected: "PATCH value filter without nested value paths",
        }
        .into()),
    }
}

fn find_value_filter_end(input: &str, open: usize) -> Result<usize, ScimError> {
    let mut depth = 1usize;
    let mut in_string = false;
    let mut escaped = false;

    for (index, ch) in input[open + 1..].char_indices() {
        let index = open + 1 + index;
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }

        match ch {
            '"' => in_string = true,
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Ok(index);
                }
            }
            _ => {}
        }
    }

    Err(PathError::Malformed {
        diagnostic: "unterminated value-path filter".to_owned(),
    }
    .into())
}

impl FromStr for PatchPath {
    type Err = ScimError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::parse(input, ScimLimits::default())
    }
}

impl std::fmt::Display for PatchPath {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.base)?;
        if let Some(filter) = &self.filter {
            write!(formatter, "[{filter}]")?;
        }
        if let Some(name) = &self.sub_attribute {
            write!(formatter, ".{name}")?;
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
