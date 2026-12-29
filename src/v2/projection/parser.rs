//! Projection query parser.

use crate::v2::{
    error::{PathBoundary, ProjectionError, ProjectionSelector, SearchError},
    ScimError, ScimLimits, ScimPath,
};

pub(crate) fn set_once<T>(
    slot: &mut Option<T>,
    parameter: &str,
    parse: impl FnOnce() -> Result<T, ScimError>,
) -> Result<(), ScimError> {
    if slot.is_some() {
        return Err(SearchError::InvalidValue {
            field: parameter.to_owned(),
        }
        .into());
    }
    *slot = Some(parse()?);
    Ok(())
}

pub(crate) fn reject_conflicting_selectors(
    attributes: &[String],
    excluded_attributes: &[String],
) -> Result<(), ScimError> {
    if !attributes.is_empty() && !excluded_attributes.is_empty() {
        return Err(ProjectionError::ConflictingSelectors.into());
    }
    Ok(())
}

pub(crate) fn validate_projection_list(
    values: &[String],
    selector: ProjectionSelector,
    limits: ScimLimits,
) -> Result<(), ScimError> {
    if values.len() > limits.max_projection_paths {
        return Err(ProjectionError::LimitExceeded {
            actual: values.len(),
            maximum: limits.max_projection_paths,
        }
        .into());
    }
    let boundary = match selector {
        ProjectionSelector::Attributes => PathBoundary::Attributes,
        ProjectionSelector::ExcludedAttributes => PathBoundary::ExcludedAttributes,
    };
    for (index, item) in values.iter().enumerate() {
        ScimPath::parse_at_boundary(item, boundary).map_err(|source| {
            ScimError::from(ProjectionError::Path {
                selector,
                index,
                source,
            })
        })?;
    }
    Ok(())
}

pub(crate) fn parse_list(
    value: &str,
    selector: ProjectionSelector,
    limits: ScimLimits,
) -> Result<Vec<String>, ScimError> {
    let mut paths = Vec::new();
    for item in value.split(',') {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        if paths.len() >= limits.max_projection_paths {
            return Err(ProjectionError::LimitExceeded {
                actual: paths.len() + 1,
                maximum: limits.max_projection_paths,
            }
            .into());
        }
        paths.push(item.to_owned());
    }
    validate_projection_list(&paths, selector, limits)?;
    Ok(paths)
}
