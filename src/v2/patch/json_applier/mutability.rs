//! Mutability checks for PATCH operations.

use serde_json::{Map, Value};

use crate::v2::{
    error::MutabilityRule,
    filter::evaluate::evaluate_item,
    schema::{Mutability, SchemaAttribute},
    PatchPath, SchemaRegistry, ScimError, ScimPath,
};

use super::{
    super::error::mutability_failure,
    multi_valued::{assigned_state, is_multi_valued, same_state, Records},
    schema_lookup::{attribute_for_patch_path, ensure_list_location, Step},
    write::{StoredItems, Writer},
};

pub(super) fn removable_attribute<'a>(
    target: &Value,
    path: &PatchPath,
    registry: Option<&'a SchemaRegistry>,
) -> Result<Option<&'a SchemaAttribute>, ScimError> {
    if let Some(name) = protected_attribute(&path.base) {
        return Err(mutability_failure(name, MutabilityRule::ReadOnly));
    }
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

/// Returns the first name of `path` when no schema can make it writable.
pub(super) fn protected_attribute(path: &ScimPath) -> Option<String> {
    let first = path.json_components().into_iter().next()?;
    matches!(
        first.to_ascii_lowercase().as_str(),
        "id" | "meta" | "schemas" | "groups"
    )
    .then_some(first)
}

pub(super) fn is_read_only(attribute: Option<&SchemaAttribute>) -> bool {
    attribute.is_some_and(|attribute| attribute.mutability == Mutability::ReadOnly)
}

pub(super) fn names_read_only_member(attribute: &SchemaAttribute, value: &Value) -> bool {
    match value {
        Value::Array(items) => items
            .iter()
            .any(|item| names_read_only_member(attribute, item)),
        Value::Object(members) => attribute.sub_attributes.iter().any(|member| {
            members.get(&member.name).is_some_and(|value| {
                is_read_only(Some(member)) || names_read_only_member(member, value)
            })
        }),
        _ => false,
    }
}

pub(super) fn ensure_unchanged(unchanged: bool, label: &str) -> Result<(), ScimError> {
    if unchanged {
        Ok(())
    } else {
        Err(mutability_failure(label, MutabilityRule::ReadOnly))
    }
}

pub(super) fn repeats_target(
    writer: &Writer<'_>,
    document: &Value,
    steps: &[Step<'_>],
    path: &PatchPath,
    value: &Value,
) -> bool {
    if is_misplaced(writer.registry, document, path) {
        return false;
    }
    let stored = steps
        .iter()
        .try_fold(document, |parent, step| match parent {
            Value::Object(parent) => Some(stored_value(parent, &step.name)),
            Value::Null => Some(parent),
            _ => None,
        });
    let attribute = steps.last().and_then(|step| step.attribute);
    let (Some(stored), Some(filter)) = (stored, &path.filter) else {
        return stored.is_some_and(|stored| repeats(stored, value, attribute, writer.stored_items));
    };
    let mut matched = false;
    for item in stored.as_array().into_iter().flatten() {
        let (target, target_attribute) = match (&path.sub_attribute, item) {
            (Some(name), Value::Object(item)) => (
                stored_value(item, name),
                attribute.and_then(|attribute| attribute.sub_attribute(name)),
            ),
            _ => (item, attribute),
        };
        match evaluate_item(filter, item, attribute) {
            Ok(false) => {}
            Ok(true) if repeats(target, value, target_attribute, writer.stored_items) => {
                matched = true;
            }
            Ok(true) | Err(_) => return false,
        }
    }
    matched
}

/// Whether an unqualified `path` names an extension attribute, which `document`
/// stores under the extension URN.
pub(super) fn is_misplaced(
    registry: Option<&SchemaRegistry>,
    document: &Value,
    path: &PatchPath,
) -> bool {
    registry.is_some_and(|registry| ensure_list_location(document, registry, &path.base).is_err())
}

/// Whether writing `incoming` over `stored` changes nothing.
///
/// An add leaves the stored order alone, so its values may come in any order.
/// A replace asks for the order it sends, so a reordered list is a change.
pub(super) fn repeats(
    stored: &Value,
    incoming: &Value,
    attribute: Option<&SchemaAttribute>,
    stored_items: StoredItems,
) -> bool {
    match (stored, incoming) {
        (Value::Null, Value::Array(incoming)) => incoming.is_empty() && is_multi_valued(attribute),
        (Value::Array(stored), Value::Null) => stored.is_empty(),
        (Value::Array(stored), incoming) => {
            let incoming = incoming
                .as_array()
                .map_or(std::slice::from_ref(incoming), Vec::as_slice);
            if matches!(stored_items, StoredItems::Keep) {
                let records = Records::new(stored, attribute);
                incoming.iter().all(|value| records.get(value).is_some())
            } else {
                stored.len() == incoming.len()
                    && stored.iter().zip(incoming).all(|(stored, incoming)| {
                        assigned_state(stored, attribute) == assigned_state(incoming, attribute)
                    })
            }
        }
        (Value::Object(stored), Value::Object(incoming)) => {
            incoming.iter().all(|(name, incoming)| {
                let attribute = attribute.and_then(|attribute| attribute.sub_attribute(name));
                repeats(
                    stored_value(stored, name),
                    incoming,
                    attribute,
                    stored_items,
                )
            })
        }
        _ => same_state(stored, incoming),
    }
}

/// RFC 7643 section 2.1: attribute names are case insensitive.
fn stored_value<'a>(object: &'a Map<String, Value>, name: &str) -> &'a Value {
    object
        .iter()
        .find(|(stored, _)| stored.eq_ignore_ascii_case(name))
        .map_or(&Value::Null, |(_, value)| value)
}
