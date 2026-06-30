//! ETag parser.

use crate::v2::{ETag, ETagStrength, ScimError};

/// Parses a strong or weak ETag value.
pub fn parse_etag(input: &str) -> Result<ETag, ScimError> {
    let trimmed = trim_ows(input);
    if let Some(value) = trimmed.strip_prefix("W/") {
        parse_quoted(value).and_then(|value| ETag::new(ETagStrength::Weak, value))
    } else {
        parse_quoted(trimmed).and_then(|value| ETag::new(ETagStrength::Strong, value))
    }
}

fn trim_ows(input: &str) -> &str {
    input.trim_matches(|character| matches!(character, ' ' | '\t'))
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
