//! Mutability checks on PATCH paths.

use serde_json::Value;

use crate::v2::{
    error::MutabilityRule,
    schema::{Mutability, SchemaAttribute},
    PatchPath, SchemaRegistry, ScimError, ScimPath,
};

use super::{super::error::mutability_failure, schema_lookup::attribute_for_patch_path};

pub(super) fn removable_attribute<'a>(
    target: &Value,
    path: &PatchPath,
    registry: Option<&'a SchemaRegistry>,
) -> Result<Option<&'a SchemaAttribute>, ScimError> {
    ensure_unprotected_path(&path.base)?;
    let Some(registry) = registry else {
        return Ok(None);
    };
    let attribute = attribute_for_patch_path(target, registry, path)?;
    let rule = match attribute.mutability {
        Mutability::ReadOnly => MutabilityRule::ReadOnly,
        Mutability::Immutable => MutabilityRule::Immutable,
        Mutability::ReadWrite | Mutability::WriteOnly => return Ok(Some(attribute)),
    };
    Err(mutability_failure(path.base.to_string(), rule))
}

pub(super) fn ensure_unprotected_path(path: &ScimPath) -> Result<(), ScimError> {
    let first = path.json_components().into_iter().next();
    match first {
        Some(first)
            if matches!(
                first.to_ascii_lowercase().as_str(),
                "id" | "meta" | "schemas" | "groups"
            ) =>
        {
            Err(mutability_failure(first, MutabilityRule::ReadOnly))
        }
        Some(_) | None => Ok(()),
    }
}
