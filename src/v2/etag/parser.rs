//! ETag parser.

use crate::v2::{ETag, ScimError};

/// Parses a strong or weak ETag value.
pub fn parse_etag(input: &str) -> Result<ETag, ScimError> {
    let trimmed = input.trim();
    if let Some(value) = trimmed.strip_prefix("W/") {
        parse_quoted(value).map(ETag::Weak)
    } else {
        parse_quoted(trimmed).map(ETag::Strong)
    }
}

fn parse_quoted(input: &str) -> Result<String, ScimError> {
    let value = input
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .ok_or_else(|| ScimError::invalid_value("ETag must be a quoted string"))?;

    if value.contains('"') {
        return Err(ScimError::invalid_value("ETag contains an invalid quote"));
    }

    Ok(value.to_owned())
}
