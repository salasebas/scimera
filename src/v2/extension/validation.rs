//! Extension validation helpers.

use crate::v2::{SchemaRegistry, ScimError};

/// Validates that all extension URNs are registered.
pub fn validate_extension_urns<'a>(
    registry: &SchemaRegistry,
    urns: impl IntoIterator<Item = &'a String>,
) -> Result<(), ScimError> {
    for urn in urns {
        if urn.starts_with("urn:") && !registry.contains(urn) {
            return Err(ScimError::invalid_value(format!(
                "unknown extension schema: {urn}"
            )));
        }
    }
    Ok(())
}
