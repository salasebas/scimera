//! Operations that do not consult a schema registry.
//!
//! These functions accept partial or vendor-specific JSON that no registered
//! schema describes. They skip mutability, attribute types, `caseExact`, and
//! `returned` metadata, so the caller must enforce equivalent controls. Use
//! [`Scim`](crate::v2::Scim) for resources that a schema describes.

use serde_json::Value;

use crate::v2::{Filter, Patch, Projection, ScimError, SortSpec};

/// Applies every operation of `patch` to `resource`, or none.
///
/// Read-only core attributes such as `id` and `meta` stay protected, and so does
/// `schemas`. An `add` skips values that an array already contains and compares
/// their strings with case. A value with `primary: true` becomes the only primary.
///
/// # Errors
///
/// Returns an error when an operation cannot be applied. Writing an extension
/// attribute returns `invalidPath`, because only a registry can tell an
/// extension from a custom core schema. Use [`Patch::apply`] for extensions.
pub fn apply_patch(patch: &Patch, resource: &mut Value) -> Result<(), ScimError> {
    let mut document = resource.clone();
    crate::v2::patch::apply_document(&mut document, patch.operations(), None)?;
    *resource = document;
    Ok(())
}

/// Tests `resource` against `filter` without attribute types or `caseExact`.
///
/// A comparison on a bare array of objects tests each stored `value`. An
/// absent attribute compares as `null`, so it matches `eq null` and `ne "x"`.
/// A `primary` that a list item omits compares as `false`. Date-times compare as
/// text.
///
/// # Errors
///
/// Returns an error when `resource` is not an object or a comparison does not
/// fit the stored value, such as an object or an array of objects without
/// `value`.
pub fn matches(filter: &Filter, resource: &Value) -> Result<bool, ScimError> {
    crate::v2::filter::evaluate::evaluate_json(filter, resource, None)
}

/// Sorts `resources` without attribute types or `caseExact`.
///
/// # Errors
///
/// Returns an error, and leaves the order unchanged, when the values cannot be
/// compared.
pub fn sort(resources: &mut [Value], spec: &SortSpec) -> Result<(), ScimError> {
    crate::v2::search::sort_values(resources, spec)
}

/// Selects attributes of `resource` without `returned` metadata.
///
/// `password` is always removed. Other secrets stay unless the caller removes
/// them.
///
/// # Errors
///
/// Returns an error when `resource` is not an object.
pub fn project(resource: &Value, projection: &Projection) -> Result<Value, ScimError> {
    crate::v2::projection::apply::apply_json(projection, resource)
}
