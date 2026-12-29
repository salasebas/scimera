//! Equality and primary rules for the values of a multi-valued attribute.

use std::collections::HashMap;

use serde_json::{Map, Value};

use crate::v2::{
    patch::error::resource_value_failure,
    schema::{validation::validate_single_attribute, AttributeType, SchemaAttribute},
    ScimError,
};

use super::write::{is_assigned, write_guarded};

pub(super) fn into_values(value: Value) -> Vec<Value> {
    match value {
        Value::Array(values) => values,
        value => vec![value],
    }
}

/// Decides when a multi-valued attribute already contains a value.
#[derive(Clone, Copy)]
pub(super) enum ValueIdentity<'a> {
    /// The `value` of a group member is the case-exact id of a resource.
    GroupMember(Option<&'a SchemaAttribute>),
    /// Equal content, without `primary`, and without `display` next to a `value`.
    Content(Option<&'a SchemaAttribute>),
}

impl<'a> ValueIdentity<'a> {
    pub(super) const fn attribute(self) -> Option<&'a SchemaAttribute> {
        match self {
            Self::GroupMember(attribute) | Self::Content(attribute) => attribute,
        }
    }

    fn matches(self, stored: &Value, incoming: &Value) -> bool {
        if let Self::GroupMember(_) = self {
            if let (Some(stored), Some(incoming)) = (resource_id(stored), resource_id(incoming)) {
                return stored == incoming;
            }
        }
        same_content(
            self.attribute(),
            stored,
            incoming,
            &ignored_fields(stored, incoming),
        )
    }
}

/// Appends the values that `items` does not contain and moves `primary`.
pub(super) fn add_values(
    items: &mut Vec<Value>,
    incoming: Vec<Value>,
    identity: ValueIdentity<'_>,
    path: &str,
) -> Result<(), ScimError> {
    let mut positions: HashMap<String, Vec<usize>> = HashMap::new();
    for (index, item) in items.iter().enumerate() {
        positions.entry(lookup_key(item)).or_default().push(index);
    }

    let mut promoted = None;
    for value in incoming {
        let promotes = is_primary(&value);
        let candidates = positions.entry(lookup_key(&value)).or_default();
        let mut matches = candidates
            .iter()
            .copied()
            .filter(|index| identity.matches(&items[*index], &value));
        let first = matches.next();
        let stored = first
            .into_iter()
            .chain(matches)
            .find(|index| promotes && is_primary(&items[*index]))
            .or(first);

        let index = if let Some(index) = stored {
            if let Some(attribute) = identity.attribute() {
                validate_single_attribute(attribute, &value, path)?;
            }
            index
        } else {
            candidates.push(items.len());
            items.push(value);
            items.len() - 1
        };
        if promotes
            && promoted
                .replace(index)
                .is_some_and(|previous| previous != index)
        {
            return Err(resource_value_failure("Operations.value"));
        }
    }

    if let Some(index) = promoted {
        move_primary(items, index, identity.attribute(), path)?;
    }
    Ok(())
}

/// Leaves the item at `index` as the only primary value.
pub(super) fn move_primary(
    items: &mut [Value],
    index: usize,
    attribute: Option<&SchemaAttribute>,
    path: &str,
) -> Result<(), ScimError> {
    for (position, item) in items.iter_mut().enumerate() {
        let primary = position == index;
        if is_primary(item) == primary {
            continue;
        }
        if let Some(object) = item.as_object_mut() {
            let definition = attribute.and_then(|attribute| attribute.sub_attribute("primary"));
            let path = format!("{path}.primary");
            write_guarded(object, "primary", definition, &path, |slot| {
                *slot = Value::Bool(primary);
                Ok(())
            })?;
        }
    }
    Ok(())
}

pub(super) fn is_primary(value: &Value) -> bool {
    value.get("primary").and_then(Value::as_bool) == Some(true)
}

fn resource_id(member: &Value) -> Option<&str> {
    member
        .get("value")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
}

/// Values that [`ValueIdentity::matches`] accepts share this key.
fn lookup_key(value: &Value) -> String {
    value
        .get("value")
        .unwrap_or(value)
        .as_str()
        .map(str::to_ascii_lowercase)
        .unwrap_or_default()
}

fn ignored_fields(stored: &Value, incoming: &Value) -> Vec<&'static str> {
    let both = |name: &str, accepts: fn(&Value) -> bool| {
        accepts(stored.get(name).unwrap_or(&Value::Null))
            && accepts(incoming.get(name).unwrap_or(&Value::Null))
    };
    let mut ignored = Vec::new();
    if both("primary", |value| value.is_null() || value.is_boolean()) {
        ignored.push("primary");
    }
    if both("value", is_assigned) {
        ignored.push("display");
    }
    ignored
}

fn same_content(
    attribute: Option<&SchemaAttribute>,
    left: &Value,
    right: &Value,
    ignored: &[&str],
) -> bool {
    match (left, right) {
        (Value::String(left), Value::String(right)) => {
            let ignores_case = attribute.is_some_and(|attribute| {
                attribute.attribute_type == AttributeType::String && !attribute.case_exact
            });
            left == right || (ignores_case && left.eq_ignore_ascii_case(right))
        }
        (Value::Array(left), Value::Array(right)) => {
            left.len() == right.len()
                && left
                    .iter()
                    .zip(right)
                    .all(|(left, right)| same_content(attribute, left, right, &[]))
        }
        (Value::Object(left), Value::Object(right)) => {
            let sub_attribute = |name: &str| {
                attribute?
                    .sub_attributes
                    .iter()
                    .find(|sub_attribute| sub_attribute.name == name)
            };
            compared_fields(left, ignored).count() == compared_fields(right, ignored).count()
                && compared_fields(left, ignored).all(|(name, left)| {
                    right
                        .get(name)
                        .is_some_and(|right| same_content(sub_attribute(name), left, right, &[]))
                })
        }
        _ => left == right,
    }
}

/// RFC 7643 section 2.5: null, an empty list and an absent member are one state.
pub(super) fn same_state(left: &Value, right: &Value) -> bool {
    same_content(None, left, right, &[])
}

/// The stored items of a list, indexed by their whole content.
pub(super) struct Records<'a> {
    attribute: Option<&'a SchemaAttribute>,
    items: HashMap<Value, Vec<&'a Value>>,
}

impl<'a> Records<'a> {
    pub(super) fn new(stored: &'a [Value], attribute: Option<&'a SchemaAttribute>) -> Self {
        let mut items: HashMap<_, Vec<_>> = HashMap::new();
        for item in stored {
            items
                .entry(assigned_state(item, attribute))
                .or_default()
                .push(item);
        }
        Self { attribute, items }
    }

    pub(super) fn get(&self, value: &Value) -> Option<&'a Value> {
        self.items
            .get(&assigned_state(value, self.attribute))?
            .last()
            .copied()
    }

    /// Returns each stored item once.
    pub(super) fn take(&mut self, value: &Value) -> Option<&'a Value> {
        self.items
            .get_mut(&assigned_state(value, self.attribute))?
            .pop()
    }
}

/// RFC 7643 section 2.5: an empty list is unassigned only in a multi-valued attribute.
pub(super) fn assigned_state(value: &Value, attribute: Option<&SchemaAttribute>) -> Value {
    match value {
        Value::Array(items) => items
            .iter()
            .map(|item| assigned_state(item, attribute))
            .collect(),
        Value::Object(members) => members
            .iter()
            .filter_map(|(name, value)| {
                let attribute = attribute.and_then(|attribute| attribute.sub_attribute(name));
                let is_empty_list = is_multi_valued(attribute) && !is_assigned(value);
                (!value.is_null() && !is_empty_list)
                    .then(|| (name.clone(), assigned_state(value, attribute)))
            })
            .collect(),
        value => value.clone(),
    }
}

pub(super) fn is_multi_valued(attribute: Option<&SchemaAttribute>) -> bool {
    attribute.is_some_and(|attribute| attribute.multi_valued)
}

fn compared_fields<'a>(
    object: &'a Map<String, Value>,
    ignored: &'a [&str],
) -> impl Iterator<Item = (&'a String, &'a Value)> {
    object
        .iter()
        .filter(|(name, value)| is_assigned(value) && !ignored.contains(&name.as_str()))
}
