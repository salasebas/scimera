//! ETag parser.

use super::validate_opaque_tag;
use crate::v2::{error::ETagError, ETag, ETagStrength, ScimError};

/// Parses a strong or weak ETag value.
pub(super) fn parse_etag(input: &str) -> Result<ETag, ScimError> {
    let trimmed = trim_ows(input);
    if let Some(value) = trimmed.strip_prefix("W/") {
        parse_quoted(value).and_then(|value| ETag::new(ETagStrength::Weak, value))
    } else if trimmed.starts_with("w/") {
        Err(ETagError::StrengthConstraint.into())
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
        .ok_or(ETagError::Syntax)?;

    validate_opaque_tag(value)?;

    Ok(value.to_owned())
}
