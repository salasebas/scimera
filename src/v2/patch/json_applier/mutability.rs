//! Mutability checks on PATCH paths.

use serde_json::Value;

use crate::v2::{
    error::MutabilityRule, schema::Mutability, PatchPath, SchemaRegistry, ScimError, ScimPath,
};

use super::{super::error::mutability_failure, schema_lookup::attribute_for_patch_path};

pub(super) fn ensure_removable_path(
    target: &Value,
    path: &PatchPath,
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    ensure_unprotected_path(&path.base)?;
    let Some(registry) = registry else {
        return Ok(());
    };
    let rule = match attribute_for_patch_path(target, registry, path)?.mutability {
        Mutability::ReadOnly => MutabilityRule::ReadOnly,
        Mutability::Immutable => MutabilityRule::Immutable,
        Mutability::ReadWrite | Mutability::WriteOnly => return Ok(()),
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
