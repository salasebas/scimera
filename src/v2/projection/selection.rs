//! Selectors and client-written attributes resolved for one resource.
//!
//! A location lists the JSON keys from the root of the response: the schema URN
//! of an extension, then attribute names.

use std::{borrow::Cow, collections::BTreeSet};

use serde_json::{json, Map, Value};

use super::apply::{is_empty_container, is_prefix, parse_projection_path, select, set_components};
use crate::v2::{
    error::ProjectionError,
    schema::{Returned, Schema, SchemaAttribute},
    Projection, SchemaRegistry, ScimError, ScimPath,
};

pub(crate) struct Selection<'a> {
    pub(super) registry: &'a SchemaRegistry,
    pub(super) schemas: Vec<String>,
    attributes: Vec<Vec<String>>,
    pub(super) excluded: Vec<Selector<'a>>,
    asserted: BTreeSet<Assertion>,
}

pub(super) struct Selector<'a> {
    pub(super) location: Vec<String>,
    pub(super) attribute: &'a SchemaAttribute,
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Assertion {
    location: Vec<String>,
    outermost_request_len: usize,
}

impl<'a> Selection<'a> {
    pub(crate) fn resolve(
        projection: &Projection,
        schemas: Vec<String>,
        registry: &'a SchemaRegistry,
    ) -> Result<Self, ScimError> {
        let mut selection = Self::for_schemas(schemas, registry);
        selection.attributes = projection
            .attributes()
            .iter()
            .map(|path| match path.as_str() {
                "schemas" => Ok(vec![path.clone()]),
                _ => Ok(selection.resolve_selector(path)?.location),
            })
            .collect::<Result<_, ScimError>>()?;
        for path in projection
            .excluded_attributes()
            .iter()
            .filter(|path| *path != "schemas")
        {
            let exclusion = selection.resolve_selector(path)?;
            if exclusion.attribute.returned != Returned::Always
                && !is_structural(&exclusion.location)
            {
                selection.excluded.push(exclusion);
            }
        }
        selection.asserted = projection
            .asserted()
            .iter()
            .filter_map(|path| selection.resolve_assertion(path))
            .collect();
        Ok(selection)
    }

    pub(crate) fn without_selectors(resource: &Value, registry: &'a SchemaRegistry) -> Self {
        let schemas = resource
            .get("schemas")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|schema| schema.as_str().map(ToOwned::to_owned))
            .collect();
        Self::for_schemas(schemas, registry)
    }

    fn for_schemas(mut schemas: Vec<String>, registry: &'a SchemaRegistry) -> Self {
        schemas.sort_by_key(|schema| !registry.is_top_level_resource_schema(schema));
        Self {
            registry,
            schemas,
            attributes: Vec::new(),
            excluded: Vec::new(),
            asserted: BTreeSet::new(),
        }
    }

    fn resolve_selector(&self, path: &str) -> Result<Selector<'a>, ScimError> {
        let parsed = parse_projection_path(path)?;
        let attribute = self
            .registry
            .attribute_for_path(&self.schemas, &parsed)
            .ok_or_else(|| ProjectionError::UnknownAttribute {
                path: path.to_owned(),
            })?;
        Ok(Selector {
            location: self
                .registry
                .json_components_for_path(&self.schemas, &parsed),
            attribute,
        })
    }

    fn resolve_assertion(&self, path: &[String]) -> Option<Assertion> {
        let (first, nested) = path.split_first()?;
        let mut names = match ScimPath::parse(first) {
            Ok(path) if !self.registry.contains(first) => path.schema_components(),
            _ => vec![first.clone()],
        };
        names.extend(
            nested
                .iter()
                .flat_map(|name| name.split('.'))
                .map(ToOwned::to_owned),
        );

        let named_schema = self
            .schemas
            .iter()
            .find(|schema| names.first() == Some(schema));
        let schema_id = match named_schema {
            Some(schema) => {
                names.remove(0);
                schema
            }
            None => self.base_schema()?,
        };
        let mut attributes = self.registry.get(schema_id)?.attributes.as_slice();
        let mut location = Vec::new();
        if !self.registry.is_top_level_resource_schema(schema_id) {
            location.push(schema_id.clone());
        }
        let mut outermost = None;
        let mut innermost = 0;
        for name in names {
            let Some(attribute) = attributes
                .iter()
                .find(|attribute| attribute.name.eq_ignore_ascii_case(&name))
            else {
                break;
            };
            location.push(attribute.name.clone());
            if attribute.returned == Returned::Request {
                innermost = location.len();
                outermost.get_or_insert(innermost);
            }
            attributes = &attribute.sub_attributes;
        }
        location.truncate(innermost);
        Some(Assertion {
            location,
            outermost_request_len: outermost?,
        })
    }

    fn base_schema(&self) -> Option<&String> {
        self.schemas
            .iter()
            .find(|schema| self.registry.is_top_level_resource_schema(schema))
    }

    pub(super) fn included(&self) -> Option<Vec<&[String]>> {
        if self.attributes.is_empty() {
            return None;
        }
        let asserted = self
            .asserted
            .iter()
            .map(|assertion| &assertion.location[..assertion.outermost_request_len]);
        Some(
            self.attributes
                .iter()
                .map(Vec::as_slice)
                .chain(asserted)
                .collect(),
        )
    }

    pub(super) fn requests(&self, location: &[String]) -> bool {
        self.attributes
            .iter()
            .chain(self.asserted.iter().map(|assertion| &assertion.location))
            .any(|requested| is_prefix(location, requested))
    }

    pub(crate) fn response_schema<'s>(&self, schema: &'s Schema) -> Cow<'s, Schema> {
        if !has_required(&schema.attributes) {
            return Cow::Borrowed(schema);
        }
        let mut schema = schema.clone();
        let mut location = Vec::new();
        if !self.registry.is_top_level_resource_schema(&schema.id) {
            location.push(schema.id.clone());
        }
        self.relax(&mut schema.attributes, &mut location);
        Cow::Owned(schema)
    }

    fn relax(&self, attributes: &mut [SchemaAttribute], location: &mut Vec<String>) {
        for attribute in attributes {
            location.push(attribute.name.clone());
            attribute.required = attribute.required && !self.withholds(attribute, location);
            self.relax(&mut attribute.sub_attributes, location);
            location.pop();
        }
    }

    fn withholds(&self, attribute: &SchemaAttribute, location: &[String]) -> bool {
        smallest_values(attribute).into_iter().any(|value| {
            let mut resource = json!({ "schemas": self.schemas });
            let projected = set_components(&mut resource, location, value)
                .and_then(|()| select(self, &resource));
            projected.is_ok_and(|projected| {
                location
                    .iter()
                    .try_fold(&projected, |value, name| value.get(name))
                    .is_none()
            })
        })
    }

    pub(crate) fn first_unselected(&self, response: &Value) -> Result<Option<String>, ScimError> {
        let projected = select(self, response)?;
        let path = removed_location(response, &projected).map(|mut location| {
            if !location
                .first()
                .is_some_and(|name| self.schemas.contains(name))
            {
                location.splice(0..0, self.base_schema().cloned());
            }
            location.join(".")
        });
        Ok(path)
    }
}

pub(super) fn is_structural(location: &[String]) -> bool {
    matches!(location, [name] if name == "schemas" || name == "id")
}

fn smallest_values(attribute: &SchemaAttribute) -> Vec<Value> {
    let entry = |sub_attribute: &SchemaAttribute| (sub_attribute.name.clone(), Value::Bool(true));
    let sub_attributes = &attribute.sub_attributes;
    if sub_attributes.is_empty() {
        return vec![Value::Bool(true)];
    }
    let required: Map<_, _> = sub_attributes
        .iter()
        .filter(|sub_attribute| sub_attribute.required)
        .map(entry)
        .collect();
    if required.is_empty() {
        return sub_attributes
            .iter()
            .map(|sub_attribute| Value::Object(Map::from_iter([entry(sub_attribute)])))
            .collect();
    }
    vec![Value::Object(required)]
}

fn removed_location(original: &Value, projected: &Value) -> Option<Vec<String>> {
    match (original, projected) {
        (Value::Object(original), Value::Object(projected)) => {
            original
                .iter()
                .find_map(|(name, value)| match projected.get(name) {
                    Some(projected) => removed_location(value, projected).map(|mut location| {
                        location.insert(0, name.clone());
                        location
                    }),
                    None => (!is_empty_container(value)).then(|| vec![name.clone()]),
                })
        }
        (Value::Array(original), Value::Array(projected)) => original
            .iter()
            .zip(projected)
            .find_map(|(original, projected)| removed_location(original, projected)),
        _ => None,
    }
}

fn has_required(attributes: &[SchemaAttribute]) -> bool {
    attributes
        .iter()
        .any(|attribute| attribute.required || has_required(&attribute.sub_attributes))
}
