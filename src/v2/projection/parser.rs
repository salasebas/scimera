//! Projection query parser.

use crate::v2::{Projection, ScimError, ScimLimits, ScimPath};

/// Parses `attributes` and `excludedAttributes` query strings.
pub fn parse_projection(
    attributes: Option<&str>,
    excluded_attributes: Option<&str>,
    limits: ScimLimits,
) -> Result<Projection, ScimError> {
    let attributes = parse_list(attributes, limits)?;
    let excluded_attributes = parse_list(excluded_attributes, limits)?;
    Ok(Projection::new(attributes, excluded_attributes))
}

pub(crate) fn validate_strict_projection_lists(
    attributes: &[String],
    excluded_attributes: &[String],
) -> Result<(), ScimError> {
    if !attributes.is_empty() && !excluded_attributes.is_empty() {
        return Err(ScimError::invalid_value(
            "`attributes` and `excludedAttributes` cannot both be supplied",
        ));
    }
    Ok(())
}

fn parse_list(value: Option<&str>, limits: ScimLimits) -> Result<Vec<String>, ScimError> {
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    let mut paths = Vec::new();
    for item in value.split(',') {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        if paths.len() >= limits.max_projection_paths {
            return Err(ScimError::too_many("projection path limit exceeded"));
        }
        ScimPath::parse(item)?;
        paths.push(item.to_owned());
    }
    Ok(paths)
}
