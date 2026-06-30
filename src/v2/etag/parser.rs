//! ETag parser.

use super::{ETag, ETagKind};
use crate::v2::ScimError;

/// Parses a strong or weak ETag value.
pub fn parse_etag(input: &str) -> Result<ETag, ScimError> {
    if input.contains(['\r', '\n']) {
        return Err(ScimError::invalid_value(
            "ETag contains an invalid opaque value",
        ));
    }

    let trimmed = input.trim_matches([' ', '\t']);
    if let Some(value) = trimmed.strip_prefix("W/") {
        parse_quoted(value).map(|value| ETag {
            kind: ETagKind::Weak,
            value,
        })
    } else {
        parse_quoted(trimmed).map(|value| ETag {
            kind: ETagKind::Strong,
            value,
        })
    }
}

pub(crate) fn validate_opaque_tag(value: &str) -> Result<(), ScimError> {
    if value.bytes().any(|byte| matches!(byte, 0x00..=0x1f | 0x7f)) || value.contains('"') {
        return Err(ScimError::invalid_value(
            "ETag contains an invalid opaque value",
        ));
    }

    Ok(())
}

fn parse_quoted(input: &str) -> Result<String, ScimError> {
    let value = input
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .ok_or_else(|| ScimError::invalid_value("ETag must be a quoted string"))?;

    validate_opaque_tag(value)?;

    Ok(value.to_owned())
}
