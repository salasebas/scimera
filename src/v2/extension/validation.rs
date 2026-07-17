//! Extension validation helpers.

use crate::v2::{error::ExtensionError, SchemaRegistry, ScimError};

/// Validates that all extension URNs are registered.
pub fn validate_extension_urns<'a>(
    registry: &SchemaRegistry,
    urns: impl IntoIterator<Item = &'a String>,
) -> Result<(), ScimError> {
    for urn in urns {
        if urn.starts_with("urn:") && !registry.contains(urn) {
            return Err(
                crate::v2::error::SchemaError::from(ExtensionError::Unknown {
                    schema: urn.clone(),
                })
                .into(),
            );
        }
    }
    Ok(())
}
