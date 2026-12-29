//! SCIM filter evaluation.

use std::{borrow::Cow, cmp::Ordering};

use crate::v2::{
    comparison::{compare_numbers, is_case_exact, is_unassigned, omitted_member, DateTime},
    error::{FilterError, JsonValueKind, PathBoundary},
    filter::{parser, path::VALUE_SUB_ATTRIBUTE},
    schema::{validation::is_base64_or_base64url, AttributeType, SchemaAttribute},
    CompareOp, Filter, Resource, SchemaRegistry, Scim, ScimError, ScimPath, ScimValue,
};

pub(crate) fn evaluate_json(
    filter: &Filter,
    value: &serde_json::Value,
    registry: Option<&SchemaRegistry>,
) -> Result<bool, ScimError> {
    ensure_resource_object(value)?;
    EvaluationContext {
        registry,
        root: value,
        scope: Scope::Resource,
    }
    .evaluate(filter, value)
}

pub(crate) fn resource_document<T: Resource>(
    resource: &T,
) -> Result<Cow<'_, serde_json::Value>, ScimError> {
    resource.document().map_err(|source| {
        FilterError::Output {
            source: source.into(),
        }
        .into()
    })
}

impl Scim {
    /// Parses a filter from request text.
    ///
    /// # Errors
    ///
    /// Returns an error when the text is not a filter or exceeds a limit.
    pub fn filter(&self, input: &str) -> Result<Filter, ScimError> {
        parser::parse(input, self.limits())
    }

    /// Tests whether `resource` matches `filter`.
    ///
    /// Attribute types and `caseExact` come from the schema registry. A
    /// comparison on a bare multi-valued complex attribute, such as
    /// `emails co "example.com"`, tests its `value` sub-attribute. An absent
    /// attribute, `null`, and `[]` all compare as `null`. A boolean
    /// `primary` that a list item omits compares as `false`.
    ///
    /// # Errors
    ///
    /// Returns an error when the filter names an unknown attribute, compares it
    /// with a value of another type, or compares a complex attribute that does
    /// not define `value`.
    pub fn matches<T: Resource>(&self, filter: &Filter, resource: &T) -> Result<bool, ScimError> {
        let document = resource_document(resource)?;
        evaluate_json(filter, &document, Some(self.registry()))
    }
}

fn ensure_resource_object(value: &serde_json::Value) -> Result<(), ScimError> {
    if value.is_object() {
        return Ok(());
    }
    Err(FilterError::ResourceFault {
        diagnostic: format!(
            "filter evaluation requires a resource object, got {:?}",
            JsonValueKind::of(value)
        ),
    }
    .into())
}

pub(crate) fn evaluate_item(
    filter: &Filter,
    item: &serde_json::Value,
    base: &ScimPath,
    attribute: Option<&SchemaAttribute>,
) -> Result<bool, ScimError> {
    EvaluationContext {
        registry: None,
        root: item,
        scope: Scope::Item { base, attribute },
    }
    .evaluate_item(filter, item)
}

struct EvaluationContext<'a> {
    registry: Option<&'a SchemaRegistry>,
    root: &'a serde_json::Value,
    scope: Scope<'a>,
}

#[derive(Clone, Copy)]
enum Scope<'a> {
    Resource,
    Item {
        base: &'a ScimPath,
        attribute: Option<&'a SchemaAttribute>,
    },
}

impl<'a> EvaluationContext<'a> {
    fn evaluate(&self, filter: &Filter, value: &serde_json::Value) -> Result<bool, ScimError> {
        match filter {
            Filter::Compare {
                path,
                op,
                value: expected,
            } => {
                let attribute = self.attribute_for_path(path)?;
                let value_target = self.value_target(value, path, attribute);
                let (path, attribute) = match &value_target {
                    Some((value_path, value_attribute)) => (value_path, *value_attribute),
                    None => (path, attribute),
                };
                if let Some(attribute) = attribute {
                    validate_compare_filter_for_attribute(*op, expected, attribute, path)?;
                }
                let target = Target {
                    path,
                    attribute,
                    case_exact: self.is_case_exact(path, attribute),
                };
                for actual in self.values_or_defaults_at_path(value, path, attribute) {
                    if compare(actual, *op, expected, &target)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Filter::Present { path } => {
                let attribute = self.attribute_for_path(path)?;
                Ok(self
                    .values_or_defaults_at_path(value, path, attribute)
                    .into_iter()
                    .any(is_present))
            }
            Filter::And(operands) => {
                for operand in operands {
                    if !self.evaluate(operand, value)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            Filter::Or(operands) => {
                for operand in operands {
                    if self.evaluate(operand, value)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Filter::Not(inner) => Ok(!self.evaluate(inner, value)?),
            Filter::ValuePath {
                path,
                filter,
                sub_attr,
            } => {
                let relative_attribute = self.attribute_for_value_path(path)?;
                if let Some(sub_attr) = sub_attr {
                    ensure_known_value_path_sub_attribute(relative_attribute, sub_attr)?;
                }
                let scoped_context = EvaluationContext {
                    registry: self.registry,
                    root: self.root,
                    scope: Scope::Item {
                        base: path,
                        attribute: relative_attribute,
                    },
                };
                for candidate in self.values_or_defaults_at_path(value, path, relative_attribute) {
                    if let serde_json::Value::Array(items) = candidate {
                        for item in items {
                            if scoped_context.evaluate_item(filter, item)?
                                && sub_attr.as_ref().is_none_or(|sub_attr| {
                                    member(item, sub_attr).is_some_and(is_present)
                                })
                            {
                                return Ok(true);
                            }
                        }
                    }
                }
                Ok(false)
            }
        }
    }

    fn evaluate_item(&self, filter: &Filter, item: &serde_json::Value) -> Result<bool, ScimError> {
        if item.is_object() {
            return self.evaluate(filter, item);
        }
        if let Scope::Item {
            base,
            attribute: Some(attribute),
        } = self.scope
        {
            if !item.is_null() {
                validate_resource_value_for_attribute(item, attribute, base)?;
            }
        }
        Ok(false)
    }

    fn is_case_exact(&self, path: &ScimPath, attribute: Option<&SchemaAttribute>) -> bool {
        let mut components = path.json_components();
        if let (Scope::Item { base, .. }, false) = (self.scope, path.is_schema_qualified()) {
            components.splice(0..0, base.json_components());
        }
        is_case_exact(attribute, &components)
    }

    fn value_target(
        &self,
        value: &serde_json::Value,
        path: &ScimPath,
        attribute: Option<&'a SchemaAttribute>,
    ) -> Option<(ScimPath, Option<&'a SchemaAttribute>)> {
        if !matches!(self.scope, Scope::Resource) {
            return None;
        }
        let value_attribute = match attribute {
            Some(attribute)
                if attribute.multi_valued && attribute.attribute_type == AttributeType::Complex =>
            {
                Some(find_attribute(
                    &attribute.sub_attributes,
                    VALUE_SUB_ATTRIBUTE,
                )?)
            }
            None if self.stores_items_with_value(value, path) => None,
            _ => return None,
        };
        Some((path.value_sub_attribute()?, value_attribute))
    }

    fn stores_items_with_value(&self, value: &serde_json::Value, path: &ScimPath) -> bool {
        self.values_or_defaults_at_path(value, path, None)
            .into_iter()
            .filter_map(serde_json::Value::as_array)
            .any(|items| {
                let mut items = items.iter().filter(|item| !item.is_null());
                items.clone().all(serde_json::Value::is_object)
                    && items.any(|item| member(item, VALUE_SUB_ATTRIBUTE).is_some())
            })
    }

    fn values_or_defaults_at_path<'v>(
        &self,
        value: &'v serde_json::Value,
        path: &ScimPath,
        attribute: Option<&SchemaAttribute>,
    ) -> Vec<&'v serde_json::Value> {
        let components = path.json_components();
        let is_item = matches!(self.scope, Scope::Item { .. });
        let omitted = omitted_member(attribute, &components);
        values_or_defaults_at_components(value, &components, is_item, omitted)
    }

    fn attribute_for_path(
        &self,
        path: &ScimPath,
    ) -> Result<Option<&'a SchemaAttribute>, ScimError> {
        if let Scope::Item {
            attribute: Some(attribute),
            ..
        } = self.scope
        {
            if let Some(attribute) = attribute_for_relative_path(attribute, path) {
                return Ok(Some(attribute));
            }
            if !path_is_extension(path) {
                return Err(unknown_filter_attribute(path));
            }
        }
        let Some(registry) = self.registry else {
            return Ok(None);
        };
        let Some(schemas) = self
            .root
            .get("schemas")
            .and_then(serde_json::Value::as_array)
        else {
            return Err(FilterError::ResourceFault {
                diagnostic: "registry-aware filter evaluation requires resource schemas".to_owned(),
            }
            .into());
        };
        let schemas = schemas
            .iter()
            .map(|schema| {
                schema.as_str().map(ToOwned::to_owned).ok_or_else(|| {
                    ScimError::from(FilterError::ResourceFault {
                        diagnostic: "resource schemas entry is not a string".to_owned(),
                    })
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        if let Some(schema) = registry.unknown_schema_id(&schemas) {
            return Err(FilterError::ResourceFault {
                diagnostic: format!("resource references unknown schema {schema}"),
            }
            .into());
        }
        registry_attribute_for_filter_path(registry, &schemas, path)
            .map(Some)
            .ok_or_else(|| unknown_filter_attribute(path))
    }

    fn attribute_for_value_path(
        &self,
        path: &ScimPath,
    ) -> Result<Option<&'a SchemaAttribute>, ScimError> {
        let Some(attribute) = self.attribute_for_path(path)? else {
            return Ok(None);
        };
        if !attribute.multi_valued || attribute.attribute_type != AttributeType::Complex {
            return Err(FilterError::AttributeTypeMismatch {
                path: path.to_string(),
                expected: "multi-valued complex",
                actual: attribute_type_name(attribute.attribute_type),
            }
            .into());
        }
        Ok(Some(attribute))
    }
}

fn path_is_extension(path: &ScimPath) -> bool {
    path.is_schema_qualified()
}

fn attribute_for_relative_path<'a>(
    attribute: &'a SchemaAttribute,
    path: &ScimPath,
) -> Option<&'a SchemaAttribute> {
    if path.is_schema_qualified() {
        return None;
    }
    let components = path.json_components();
    find_sub_attribute(attribute, &components)
}

fn registry_attribute_for_filter_path<'a>(
    registry: &'a SchemaRegistry,
    resource_schemas: &[String],
    path: &ScimPath,
) -> Option<&'a SchemaAttribute> {
    let components = path.schema_components();
    let (schema_ids, attribute_components): (Vec<&str>, &[String]) = if components
        .first()
        .is_some_and(|component| component.starts_with("urn:"))
    {
        let schema = components.first()?.as_str();
        (vec![schema], &components[1..])
    } else {
        (
            resource_schemas.iter().map(String::as_str).collect(),
            components.as_slice(),
        )
    };

    let attribute_name = attribute_components.first()?;
    for schema_id in schema_ids {
        let Some(schema) = registry.get(schema_id) else {
            continue;
        };
        let Some(attribute) = find_attribute(&schema.attributes, attribute_name) else {
            continue;
        };
        return find_sub_attribute(attribute, &attribute_components[1..]);
    }
    None
}

fn ensure_known_value_path_sub_attribute(
    attribute: Option<&SchemaAttribute>,
    sub_attr: &str,
) -> Result<(), ScimError> {
    let Some(attribute) = attribute else {
        return Ok(());
    };
    let path = ScimPath::parse_at_boundary(sub_attr, PathBoundary::Filter)
        .map_err(|source| ScimError::from(FilterError::Path { source }))?;
    if attribute_for_relative_path(attribute, &path).is_none() {
        return Err(unknown_filter_attribute(&path));
    }
    Ok(())
}

fn unknown_filter_attribute(path: &ScimPath) -> ScimError {
    FilterError::UnknownAttribute {
        path: path.to_string(),
    }
    .into()
}

fn find_sub_attribute<'a>(
    attribute: &'a SchemaAttribute,
    components: &[String],
) -> Option<&'a SchemaAttribute> {
    let Some((first, rest)) = components.split_first() else {
        return Some(attribute);
    };
    let attribute = find_attribute(&attribute.sub_attributes, first)?;
    find_sub_attribute(attribute, rest)
}

fn find_attribute<'a>(
    attributes: &'a [SchemaAttribute],
    name: &str,
) -> Option<&'a SchemaAttribute> {
    attributes
        .iter()
        .find(|attribute| attribute.name.eq_ignore_ascii_case(name))
}

fn values_or_defaults_at_components<'a>(
    value: &'a serde_json::Value,
    components: &[String],
    is_item: bool,
    omitted: &'static serde_json::Value,
) -> Vec<&'a serde_json::Value> {
    let Some((name, rest)) = components.split_first() else {
        return vec![value];
    };
    let values = match value {
        serde_json::Value::Array(items) => items
            .iter()
            .filter(|item| item.is_object())
            .flat_map(|item| values_or_defaults_at_components(item, components, true, omitted))
            .collect(),
        _ => match member(value, name).filter(|next| !is_unassigned(next)) {
            Some(next) => values_or_defaults_at_components(next, rest, false, omitted),
            None if is_item && rest.is_empty() => vec![omitted],
            None => Vec::new(),
        },
    };
    if values.is_empty() {
        vec![&serde_json::Value::Null]
    } else {
        values
    }
}

fn member<'a>(value: &'a serde_json::Value, name: &str) -> Option<&'a serde_json::Value> {
    let members = value.as_object()?;
    members.get(name).or_else(|| {
        if name.starts_with("urn:") {
            return None;
        }
        members
            .iter()
            .find(|(key, _)| !key.starts_with("urn:") && key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value)
    })
}

fn is_present(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Null => false,
        serde_json::Value::String(value) => !value.is_empty(),
        serde_json::Value::Array(values) => values.iter().any(is_present),
        serde_json::Value::Object(members) => members.values().any(is_present),
        serde_json::Value::Bool(_) | serde_json::Value::Number(_) => true,
    }
}

struct Target<'a> {
    path: &'a ScimPath,
    attribute: Option<&'a SchemaAttribute>,
    case_exact: bool,
}

fn compare(
    actual: &serde_json::Value,
    op: CompareOp,
    expected: &ScimValue,
    target: &Target<'_>,
) -> Result<bool, ScimError> {
    if is_unassigned(actual) {
        return Ok(match op {
            CompareOp::Eq => *expected == ScimValue::Null,
            CompareOp::Ne => *expected != ScimValue::Null,
            _ => false,
        });
    }
    if let serde_json::Value::Array(items) = actual {
        let is_list = match target.attribute {
            Some(attribute) => attribute.multi_valued,
            None => !items.iter().any(serde_json::Value::is_object),
        };
        if is_list {
            for item in items.iter().filter(|item| !item.is_null()) {
                if compare(item, op, expected, target)? {
                    return Ok(true);
                }
            }
            return Ok(false);
        }
    }
    compare_scalar(actual, op, expected, target)
}

fn compare_scalar(
    actual: &serde_json::Value,
    op: CompareOp,
    expected: &ScimValue,
    target: &Target<'_>,
) -> Result<bool, ScimError> {
    use serde_json::Value;

    if let Some(attribute) = target.attribute {
        validate_resource_value_for_attribute(actual, attribute, target.path)?;
    }
    let is_datetime = target
        .attribute
        .is_some_and(|attribute| attribute.attribute_type == AttributeType::DateTime);
    let ordering = match (actual, expected) {
        (Value::String(actual), expected) if is_datetime => {
            let actual = parse_resource_datetime(actual, target.path)?;
            match expected {
                ScimValue::String(expected) => {
                    actual.partial_cmp(&parse_filter_datetime(expected, target.path)?)
                }
                _ => None,
            }
        }
        (Value::String(actual), ScimValue::String(expected)) => {
            let fold = |text: &str| {
                if target.case_exact {
                    text.to_owned()
                } else {
                    text.to_ascii_lowercase()
                }
            };
            let (actual, expected) = (fold(actual), fold(expected));
            match op {
                CompareOp::Co => return Ok(actual.contains(&expected)),
                CompareOp::Sw => return Ok(actual.starts_with(&expected)),
                CompareOp::Ew => return Ok(actual.ends_with(&expected)),
                _ => Some(actual.cmp(&expected)),
            }
        }
        (Value::Number(actual), ScimValue::Number(expected)) => compare_numbers(actual, expected),
        (Value::Bool(actual), ScimValue::Bool(expected))
            if matches!(op, CompareOp::Eq | CompareOp::Ne) =>
        {
            Some(actual.cmp(expected))
        }
        (Value::Array(_) | Value::Object(_), _) => return Err(complex_comparison(target.path)),
        _ => None,
    };
    Ok(match op {
        CompareOp::Eq => ordering == Some(Ordering::Equal),
        CompareOp::Ne => ordering != Some(Ordering::Equal),
        CompareOp::Gt => ordering.is_some_and(Ordering::is_gt),
        CompareOp::Ge => ordering.is_some_and(Ordering::is_ge),
        CompareOp::Lt => ordering.is_some_and(Ordering::is_lt),
        CompareOp::Le => ordering.is_some_and(Ordering::is_le),
        CompareOp::Co | CompareOp::Sw | CompareOp::Ew => false,
    })
}

fn complex_comparison(path: &ScimPath) -> ScimError {
    FilterError::AttributeTypeMismatch {
        path: path.to_string(),
        expected: "simple attribute or multi-valued attribute with a value sub-attribute",
        actual: "complex",
    }
    .into()
}

fn validate_resource_value_for_attribute(
    value: &serde_json::Value,
    attribute: &SchemaAttribute,
    path: &ScimPath,
) -> Result<(), ScimError> {
    let valid = match attribute.attribute_type {
        AttributeType::String
        | AttributeType::DateTime
        | AttributeType::Binary
        | AttributeType::Reference => value.is_string(),
        AttributeType::Boolean => value.is_boolean(),
        AttributeType::Decimal => value.is_number(),
        AttributeType::Integer => value.as_number().is_some_and(is_integer),
        AttributeType::Complex => value.is_object(),
    };
    if valid {
        return Ok(());
    }
    Err(FilterError::ResourceFault {
        diagnostic: format!(
            "resource value at {path} has kind {:?}; expected {}",
            JsonValueKind::of(value),
            attribute_type_name(attribute.attribute_type)
        ),
    }
    .into())
}

fn validate_operator_for_attribute(
    op: CompareOp,
    attribute: &SchemaAttribute,
    path: &ScimPath,
) -> Result<(), ScimError> {
    match op {
        CompareOp::Eq | CompareOp::Ne => {
            if attribute.attribute_type == AttributeType::Complex {
                return Err(invalid_operator_for_attribute(op, attribute, path));
            }
        }
        CompareOp::Co | CompareOp::Sw | CompareOp::Ew => {
            if !matches!(
                attribute.attribute_type,
                AttributeType::String | AttributeType::Binary | AttributeType::Reference
            ) {
                return Err(invalid_operator_for_attribute(op, attribute, path));
            }
        }
        CompareOp::Gt | CompareOp::Ge | CompareOp::Lt | CompareOp::Le => {
            if !matches!(
                attribute.attribute_type,
                AttributeType::String
                    | AttributeType::Decimal
                    | AttributeType::Integer
                    | AttributeType::DateTime
            ) {
                return Err(invalid_operator_for_attribute(op, attribute, path));
            }
        }
    }
    Ok(())
}

fn validate_compare_filter_for_attribute(
    op: CompareOp,
    expected: &ScimValue,
    attribute: &SchemaAttribute,
    path: &ScimPath,
) -> Result<(), ScimError> {
    validate_operator_for_attribute(op, attribute, path)?;
    validate_literal_for_attribute(op, expected, attribute, path)
}

fn validate_literal_for_attribute(
    op: CompareOp,
    expected: &ScimValue,
    attribute: &SchemaAttribute,
    path: &ScimPath,
) -> Result<(), ScimError> {
    if matches!(expected, ScimValue::Null) {
        if matches!(op, CompareOp::Eq | CompareOp::Ne) {
            return Ok(());
        }
        return Err(invalid_literal_for_attribute(expected, attribute, path));
    }

    match attribute.attribute_type {
        AttributeType::String | AttributeType::Reference => {
            if matches!(expected, ScimValue::String(_)) {
                Ok(())
            } else {
                Err(invalid_literal_for_attribute(expected, attribute, path))
            }
        }
        AttributeType::Binary => {
            let ScimValue::String(value) = expected else {
                return Err(invalid_literal_for_attribute(expected, attribute, path));
            };
            if is_base64_or_base64url(value) {
                Ok(())
            } else {
                Err(invalid_literal_for_attribute(expected, attribute, path))
            }
        }
        AttributeType::Boolean => {
            if matches!(expected, ScimValue::Bool(_)) {
                Ok(())
            } else {
                Err(invalid_literal_for_attribute(expected, attribute, path))
            }
        }
        AttributeType::Decimal => {
            if matches!(expected, ScimValue::Number(value) if value.as_f64().is_some()) {
                Ok(())
            } else {
                Err(invalid_literal_for_attribute(expected, attribute, path))
            }
        }
        AttributeType::Integer => {
            if matches!(expected, ScimValue::Number(value) if is_integer(value)) {
                Ok(())
            } else {
                Err(invalid_literal_for_attribute(expected, attribute, path))
            }
        }
        AttributeType::DateTime => {
            let ScimValue::String(value) = expected else {
                return Err(invalid_literal_for_attribute(expected, attribute, path));
            };
            parse_filter_datetime(value, path).map(|_| ())
        }
        AttributeType::Complex => Ok(()),
    }
}

fn is_integer(value: &serde_json::Number) -> bool {
    value.as_i64().is_some() || value.as_u64().is_some()
}

fn invalid_operator_for_attribute(
    _op: CompareOp,
    attribute: &SchemaAttribute,
    path: &ScimPath,
) -> ScimError {
    FilterError::AttributeTypeMismatch {
        path: path.to_string(),
        expected: "operator-compatible attribute",
        actual: attribute_type_name(attribute.attribute_type),
    }
    .into()
}

fn invalid_literal_for_attribute(
    expected: &ScimValue,
    attribute: &SchemaAttribute,
    path: &ScimPath,
) -> ScimError {
    FilterError::LiteralTypeMismatch {
        path: path.to_string(),
        expected: attribute_type_name(attribute.attribute_type),
        actual: scim_value_kind(expected),
    }
    .into()
}

fn scim_value_kind(value: &ScimValue) -> JsonValueKind {
    match value {
        ScimValue::Null => JsonValueKind::Null,
        ScimValue::Bool(_) => JsonValueKind::Boolean,
        ScimValue::Number(_) => JsonValueKind::Number,
        ScimValue::String(_) => JsonValueKind::String,
    }
}

fn attribute_type_name(attribute_type: AttributeType) -> &'static str {
    match attribute_type {
        AttributeType::String => "string",
        AttributeType::Boolean => "boolean",
        AttributeType::Decimal => "decimal",
        AttributeType::Integer => "integer",
        AttributeType::DateTime => "dateTime",
        AttributeType::Binary => "binary",
        AttributeType::Reference => "reference",
        AttributeType::Complex => "complex",
    }
}

fn parse_resource_datetime(value: &str, path: &ScimPath) -> Result<DateTime, ScimError> {
    DateTime::parse(value).map_err(|source| {
        FilterError::ResourceDateTime {
            path: path.to_string(),
            source,
        }
        .into()
    })
}

fn parse_filter_datetime(value: &str, path: &ScimPath) -> Result<DateTime, ScimError> {
    DateTime::parse(value).map_err(|source| {
        FilterError::DateTime {
            path: path.to_string(),
            source,
        }
        .into()
    })
}
