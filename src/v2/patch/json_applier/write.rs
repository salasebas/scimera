//! PATCH add and replace.

use serde_json::{Map, Value};

use crate::v2::{
    error::{MutabilityRule, OperationContext},
    filter::evaluate::evaluate_item,
    schema::{AttributeType, Mutability, SchemaAttribute},
    PatchPath, SchemaRegistry, ScimError, ScimPath, CORE_GROUP_SCHEMA,
};

use super::{
    super::error::{
        malformed_target, mutability_failure, path_failure, required_failure,
        resource_value_failure, target_absent,
    },
    multi_valued::{
        add_values, into_values, is_primary, move_primary, same_state, Records, ValueIdentity,
    },
    mutability::{
        ensure_unchanged, is_misplaced, is_read_only, names_read_only_member, protected_attribute,
        repeats, repeats_target,
    },
    schema_lookup::{
        ensure_schema_applies, is_extension, json_components_for_patch_path, resolve_steps, Step,
    },
};

/// How a list write treats the stored items. RFC 7644 section 3.5.2.3 makes a
/// replace of an unassigned target an add.
#[derive(Debug, Clone, Copy)]
pub(super) enum StoredItems {
    /// Add.
    Keep,
    /// Replace.
    Discard,
    /// The lists inside a new list item have no stored items.
    Absent,
}

pub(super) struct Writer<'a> {
    pub(super) registry: Option<&'a SchemaRegistry>,
    pub(super) context: &'a OperationContext,
    pub(super) stored_items: StoredItems,
}

impl Writer<'_> {
    pub(super) fn write_operation(
        &self,
        document: &mut Value,
        path: Option<&PatchPath>,
        value: Value,
    ) -> Result<(), ScimError> {
        if let Some(path) = path {
            if let (Some(registry), None) = (self.registry, &path.filter) {
                if is_extension(registry, path.base.as_str()) {
                    return self.write_schema_object(document, registry, path.base.as_str(), value);
                }
            }
            return self.write_path(document, path, value);
        }

        let Value::Object(entries) = value else {
            return Err(resource_value_failure("Operations.value"));
        };
        for (key, value) in entries {
            self.write_entry(document, &key, value)?;
        }
        Ok(())
    }

    fn write_entry(&self, document: &mut Value, key: &str, value: Value) -> Result<(), ScimError> {
        match self.registry {
            Some(registry) if registry.contains(key) => {
                self.write_schema_object(document, registry, key, value)
            }
            _ => self.write_path(document, &attribute_path(key)?, value),
        }
    }

    fn write_schema_object(
        &self,
        document: &mut Value,
        registry: &SchemaRegistry,
        urn: &str,
        value: Value,
    ) -> Result<(), ScimError> {
        ensure_schema_applies(document, registry, urn)?;
        match value {
            Value::Object(attributes) => {
                if attributes.is_empty() && is_extension(registry, urn) {
                    with_object(document, |document| {
                        document
                            .entry(urn.to_owned())
                            .or_insert_with(|| Value::Object(Map::new()));
                        Ok(())
                    })?;
                    return declare_extension(document, urn);
                }
                for (name, value) in attributes {
                    let path = attribute_path(&format!("{urn}:{name}"))?;
                    self.write_path(document, &path, value)?;
                }
                Ok(())
            }
            Value::Null if is_extension(registry, urn) => clear_extension(document, registry, urn),
            _ => Err(resource_value_failure("Operations.value")),
        }
    }

    fn write_path(
        &self,
        document: &mut Value,
        path: &PatchPath,
        value: Value,
    ) -> Result<(), ScimError> {
        if let (Some(registry), true) = (self.registry, path.base.is_schema_qualified()) {
            if let Some(urn) = path.base.schema_components().first() {
                ensure_schema_applies(document, registry, urn)?;
            }
        }
        let names = json_components_for_patch_path(document, self.registry, path)?;
        if let (Some(registry), None) = (self.registry, &path.filter) {
            if names == ["schemas"] {
                return self.write_schemas(document, registry, value);
            }
        }
        if let Some(name) = protected_attribute(&path.base) {
            let unchanged = !name.eq_ignore_ascii_case("schemas")
                && resolve_steps(document, self.registry, path)
                    .is_ok_and(|steps| repeats_target(self, document, &steps, path, &value));
            return ensure_unchanged(unchanged, &name);
        }
        if self.registry.is_none() && names.first().is_some_and(|name| name.starts_with("urn:")) {
            return Err(path_failure(
                "schema-free PATCH cannot write extension attributes",
            ));
        }
        let steps = resolve_steps(document, self.registry, path)?;
        let label = path.base.as_str();
        let names_read_only = path.filter.is_none()
            && steps
                .last()
                .and_then(|step| step.attribute)
                .is_some_and(|attribute| names_read_only_member(attribute, &value));
        if names_read_only && is_misplaced(self.registry, document, path) {
            return ensure_unchanged(false, label);
        }
        if steps.iter().any(|step| is_read_only(step.attribute)) {
            return ensure_unchanged(repeats_target(self, document, &steps, path, &value), label);
        }
        let is_member_list = names == ["members"] && is_group(document);
        self.write_steps(document, &steps, label, |slot, attribute| {
            if path.filter.is_some() {
                self.write_matching(slot, attribute, label, path, value)
            } else {
                let identity = if is_member_list {
                    ValueIdentity::GroupMember(attribute)
                } else {
                    ValueIdentity::Content(attribute)
                };
                self.write(slot, identity, label, value)
            }
        })?;
        match (self.registry, steps.first()) {
            (Some(registry), Some(step)) if is_extension(registry, &step.name) => {
                declare_extension(document, &step.name)
            }
            _ => Ok(()),
        }
    }

    fn write_schemas(
        &self,
        document: &mut Value,
        registry: &SchemaRegistry,
        value: Value,
    ) -> Result<(), ScimError> {
        if matches!(self.stored_items, StoredItems::Discard) {
            return Err(mutability_failure("schemas", MutabilityRule::ReadOnly));
        }
        if value.is_null() {
            return Err(required_failure("schemas"));
        }
        let declared = declared_schemas(document)?;
        for schema in into_values(value) {
            if declared.contains(&schema) {
                continue;
            }
            let applies = schema.as_str().is_some_and(|extension| {
                declared
                    .iter()
                    .filter_map(Value::as_str)
                    .any(|resource| registry.resource_type_allows_extension(resource, extension))
            });
            if !applies {
                return Err(resource_value_failure("schemas"));
            }
            declared.push(schema);
        }
        Ok(())
    }

    fn write_steps<F>(
        &self,
        parent: &mut Value,
        steps: &[Step<'_>],
        label: &str,
        write: F,
    ) -> Result<(), ScimError>
    where
        F: FnOnce(&mut Value, Option<&SchemaAttribute>) -> Result<(), ScimError>,
    {
        let Some((step, rest)) = steps.split_first() else {
            return Err(resource_value_failure("Operations.path"));
        };
        if parent.is_array() {
            let leaf = rest.last().unwrap_or(step);
            if let Some(rule) = leaf.attribute.and_then(protection) {
                return Err(mutability_failure(label, rule));
            }
        }
        with_object(parent, |object| {
            write_guarded(object, &step.name, step.attribute, label, |slot| {
                if rest.is_empty() {
                    write(slot, step.attribute)
                } else {
                    self.write_steps(slot, rest, label, write)
                }
            })
        })
    }

    fn write_member(
        &self,
        object: &mut Map<String, Value>,
        name: &str,
        attribute: Option<&SchemaAttribute>,
        label: &str,
        value: Value,
    ) -> Result<(), ScimError> {
        if is_read_only(attribute) {
            let stored = object.get(name).unwrap_or(&Value::Null);
            let unchanged = !matches!(self.stored_items, StoredItems::Absent)
                && repeats(stored, &value, attribute, self.stored_items);
            return ensure_unchanged(unchanged, label);
        }
        write_guarded(object, name, attribute, label, |slot| {
            self.write(slot, ValueIdentity::Content(attribute), label, value)
        })
    }

    fn write(
        &self,
        slot: &mut Value,
        identity: ValueIdentity<'_>,
        label: &str,
        value: Value,
    ) -> Result<(), ScimError> {
        let attribute = identity.attribute();
        let extends_list = slot.is_array()
            && (matches!(self.stored_items, StoredItems::Keep) || !is_assigned(slot));
        let is_list = attribute.map_or(extends_list || value.is_array(), |attribute| {
            attribute.multi_valued
        });
        let is_complex =
            attribute.is_none_or(|attribute| attribute.attribute_type == AttributeType::Complex);
        match value {
            Value::Null => {
                if let Some(attribute) = attribute.filter(|_| !is_list) {
                    ensure_clearable(&attribute.sub_attributes, slot, label, '.')?;
                }
                *slot = Value::Null;
                Ok(())
            }
            value if is_list => self.write_list(slot, identity, label, value),
            Value::Object(members) if is_complex => {
                if members.is_empty() && !slot.is_object() {
                    *slot = Value::Object(members);
                    return Ok(());
                }
                if !slot.is_object() {
                    *slot = Value::Null;
                }
                self.write_members(slot, attribute, label, members)
            }
            value if attribute.is_some() && (is_complex || !is_assigned(&value)) => {
                Err(resource_value_failure(label))
            }
            value => {
                *slot = value;
                Ok(())
            }
        }
    }

    fn write_members(
        &self,
        slot: &mut Value,
        attribute: Option<&SchemaAttribute>,
        label: &str,
        members: Map<String, Value>,
    ) -> Result<(), ScimError> {
        let is_closed = attribute.is_some_and(|attribute| !attribute.sub_attributes.is_empty());
        with_object(slot, |object| {
            for (name, value) in members {
                let sub_attribute = attribute.and_then(|attribute| attribute.sub_attribute(&name));
                if is_closed && sub_attribute.is_none() {
                    object.insert(name, value);
                    continue;
                }
                let label = format!("{label}.{name}");
                self.write_member(object, &name, sub_attribute, &label, value)?;
            }
            Ok(())
        })
    }

    fn write_list(
        &self,
        slot: &mut Value,
        identity: ValueIdentity<'_>,
        label: &str,
        value: Value,
    ) -> Result<(), ScimError> {
        let attribute = identity.attribute();
        let mut incoming = into_values(value);
        let new_item = Writer {
            stored_items: StoredItems::Absent,
            ..*self
        };
        let stored = slot.as_array().map_or(&[][..], Vec::as_slice);
        let mut records = None;
        for item in &mut incoming {
            let repeated = attribute
                .filter(|attribute| names_read_only_member(attribute, item))
                .and_then(|_| {
                    let records = records.get_or_insert_with(|| Records::new(stored, attribute));
                    match self.stored_items {
                        StoredItems::Discard => records.take(item),
                        StoredItems::Keep | StoredItems::Absent => records.get(item),
                    }
                });
            if let Some(record) = repeated {
                *item = record.clone();
            } else if let Value::Object(members) = item {
                let members = std::mem::take(members);
                new_item.write_members(item, attribute, label, members)?;
            }
        }
        let stores_as_sent = match self.stored_items {
            StoredItems::Keep => false,
            StoredItems::Discard => is_assigned(slot),
            StoredItems::Absent => true,
        };
        if stores_as_sent {
            if incoming.iter().filter(|item| is_primary(item)).count() > 1 {
                return Err(resource_value_failure("Operations.value"));
            }
            *slot = Value::Array(incoming);
            return Ok(());
        }
        let mut items = match slot.take() {
            Value::Array(items) => items,
            Value::Null => Vec::new(),
            _ if attribute.is_none() => Vec::new(),
            _ => {
                return Err(malformed_target(
                    "multi-valued PATCH target must be an array",
                ))
            }
        };
        add_values(&mut items, incoming, identity, label)?;
        *slot = Value::Array(items);
        Ok(())
    }

    fn write_matching(
        &self,
        slot: &mut Value,
        attribute: Option<&SchemaAttribute>,
        label: &str,
        path: &PatchPath,
        value: Value,
    ) -> Result<(), ScimError> {
        let Some(filter) = path.filter.as_ref().filter(|_| !slot.is_null()) else {
            return Err(target_absent(self.context));
        };
        let items = slot
            .as_array_mut()
            .ok_or_else(|| malformed_target("filtered PATCH path target must be an array"))?;
        let matched = items
            .iter()
            .map(|item| evaluate_item(filter, item, attribute))
            .collect::<Result<Vec<_>, _>>()?;
        if !matched.contains(&true) {
            return Err(target_absent(self.context));
        }

        let members = match (&path.sub_attribute, value) {
            (Some(name), value) => Map::from_iter([(name.clone(), value)]),
            (None, Value::Object(members)) => members,
            (None, Value::Null) => {
                let mut matched = matched.into_iter();
                items.retain(|_| matched.next() != Some(true));
                return Ok(());
            }
            (None, _) => return Err(resource_value_failure("Operations.value")),
        };
        let sets_primary = members.get("primary") == Some(&Value::Bool(true));
        if sets_primary && matched.iter().filter(|matched| **matched).count() > 1 {
            return Err(resource_value_failure("Operations.value"));
        }
        for (item, _) in items
            .iter_mut()
            .zip(&matched)
            .filter(|(_, matched)| **matched)
        {
            self.write_members(item, attribute, label, members.clone())?;
        }
        if sets_primary {
            if let Some(index) = matched.iter().position(|matched| *matched) {
                move_primary(items, index, attribute, label)?;
            }
        }
        Ok(())
    }
}

pub(super) fn write_guarded(
    object: &mut Map<String, Value>,
    name: &str,
    attribute: Option<&SchemaAttribute>,
    label: &str,
    write: impl FnOnce(&mut Value) -> Result<(), ScimError>,
) -> Result<(), ScimError> {
    let rule = attribute.and_then(protection);
    if rule == Some(MutabilityRule::ReadOnly) {
        return Err(mutability_failure(label, MutabilityRule::ReadOnly));
    }
    let slot = object.entry(name.to_owned()).or_insert(Value::Null);
    let fixed = (rule.is_some() && is_assigned(slot)).then(|| slot.clone());
    write(slot)?;
    if fixed.is_some_and(|fixed| !same_state(&fixed, slot)) {
        return Err(mutability_failure(label, MutabilityRule::Immutable));
    }
    if !is_assigned(slot) {
        if attribute.is_some_and(|attribute| attribute.required) {
            return Err(required_failure(label));
        }
        object.remove(name);
    }
    Ok(())
}

fn with_object(
    slot: &mut Value,
    write: impl FnOnce(&mut Map<String, Value>) -> Result<(), ScimError>,
) -> Result<(), ScimError> {
    let was_null = slot.is_null();
    if was_null {
        *slot = Value::Object(Map::new());
    }
    let object = slot
        .as_object_mut()
        .ok_or_else(|| malformed_target("PATCH path parent is not an object"))?;
    write(object)?;
    if was_null && object.is_empty() {
        *slot = Value::Null;
    }
    Ok(())
}

/// List items are exempt: RFC 7643 section 4.2 lets a client remove a value
/// whose sub-attributes are immutable.
fn ensure_clearable(
    attributes: &[SchemaAttribute],
    stored: &Value,
    label: &str,
    separator: char,
) -> Result<(), ScimError> {
    for attribute in attributes {
        let Some(value) = stored
            .get(&attribute.name)
            .filter(|value| is_assigned(value))
        else {
            continue;
        };
        let label = format!("{label}{separator}{}", attribute.name);
        if let Some(rule) = protection(attribute) {
            return Err(mutability_failure(label, rule));
        }
        if !attribute.multi_valued {
            ensure_clearable(&attribute.sub_attributes, value, &label, '.')?;
        }
    }
    Ok(())
}

fn clear_extension(
    document: &mut Value,
    registry: &SchemaRegistry,
    urn: &str,
) -> Result<(), ScimError> {
    let required = document
        .get("schemas")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .any(|schema| registry.resource_type_requires_extension(schema, urn));
    if required {
        return Err(required_failure(urn));
    }
    if let (Some(schema), Some(stored)) = (registry.get(urn), document.get(urn)) {
        ensure_clearable(&schema.attributes, stored, urn, ':')?;
    }
    if let Some(document) = document.as_object_mut() {
        document.remove(urn);
    }
    declared_schemas(document)?.retain(|schema| schema != urn);
    Ok(())
}

fn declare_extension(document: &mut Value, urn: &str) -> Result<(), ScimError> {
    if document.get(urn).is_none() {
        return Ok(());
    }
    let schemas = declared_schemas(document)?;
    if !schemas.iter().any(|schema| schema == urn) {
        schemas.push(Value::from(urn));
    }
    Ok(())
}

fn declared_schemas(document: &mut Value) -> Result<&mut Vec<Value>, ScimError> {
    document
        .get_mut("schemas")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| malformed_target("schema-aware PATCH requires resource schemas"))
}

/// Schema-free resources without `schemas` count as groups by their `members`.
fn is_group(document: &Value) -> bool {
    document
        .get("schemas")
        .and_then(Value::as_array)
        .is_none_or(|schemas| schemas.iter().any(|schema| schema == CORE_GROUP_SCHEMA))
}

fn attribute_path(path: &str) -> Result<PatchPath, ScimError> {
    Ok(PatchPath {
        base: ScimPath::parse(path)?,
        filter: None,
        sub_attribute: None,
    })
}

pub(super) fn is_assigned(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Array(items) => !items.is_empty(),
        Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Object(_) => true,
    }
}

fn protection(attribute: &SchemaAttribute) -> Option<MutabilityRule> {
    match attribute.mutability {
        Mutability::ReadOnly => Some(MutabilityRule::ReadOnly),
        Mutability::Immutable => Some(MutabilityRule::Immutable),
        Mutability::ReadWrite | Mutability::WriteOnly => None,
    }
}
