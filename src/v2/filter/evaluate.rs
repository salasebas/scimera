//! SCIM filter evaluation.

use std::borrow::Cow;

use time::{format_description::well_known::Rfc3339, OffsetDateTime};

use crate::v2::{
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
    /// `emails co "example.com"`, tests its `value` sub-attribute.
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
    value: &serde_json::Value,
    attribute: Option<&SchemaAttribute>,
) -> Result<bool, ScimError> {
    if attribute.is_none() {
        ensure_resource_object(value)?;
    }
    EvaluationContext {
        registry: None,
        root: value,
        scope: Scope::Item(attribute),
    }
    .evaluate(filter, value)
}

struct EvaluationContext<'a> {
    registry: Option<&'a SchemaRegistry>,
    root: &'a serde_json::Value,
    scope: Scope<'a>,
}

#[derive(Clone, Copy)]
enum Scope<'a> {
    Resource,
    Item(Option<&'a SchemaAttribute>),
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
                let actual_values = values_at_path(value, path);
                for actual in actual_values {
                    if compare(actual, *op, expected, path, attribute)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Filter::Present { path } => {
                self.attribute_for_path(path)?;
                Ok(values_at_path(value, path).iter().any(is_present))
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
                let scoped_context = Self {
                    registry: self.registry,
                    root: self.root,
                    scope: Scope::Item(relative_attribute),
                };
                for candidate in values_at_path(value, path) {
                    if let serde_json::Value::Array(items) = candidate {
                        for item in items {
                            if scoped_context.evaluate(filter, item)? {
                                if let Some(sub_attr) = sub_attr {
                                    if values_at_components(item, std::slice::from_ref(sub_attr))
                                        .iter()
                                        .any(is_present)
                                    {
                                        return Ok(true);
                                    }
                                } else {
                                    return Ok(true);
                                }
                            }
                        }
                    }
                }
                Ok(false)
            }
        }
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
            None if stores_items_with_value(value, path) => None,
            _ => return None,
        };
        Some((path.value_sub_attribute()?, value_attribute))
    }

    fn attribute_for_path(
        &self,
        path: &ScimPath,
    ) -> Result<Option<&'a SchemaAttribute>, ScimError> {
        if let Scope::Item(Some(attribute)) = self.scope {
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

fn stores_items_with_value(value: &serde_json::Value, path: &ScimPath) -> bool {
    values_at_path(value, path).into_iter().any(|stored| {
        stored.as_array().is_some_and(|items| {
            items.iter().all(serde_json::Value::is_object)
                && !values_at_components(stored, &[VALUE_SUB_ATTRIBUTE.to_owned()]).is_empty()
        })
    })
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

pub(crate) fn values_at_path<'a>(
    value: &'a serde_json::Value,
    path: &ScimPath,
) -> Vec<&'a serde_json::Value> {
    values_at_components(value, &path.json_components())
}

pub(crate) fn values_at_components<'a>(
    value: &'a serde_json::Value,
    components: &[String],
) -> Vec<&'a serde_json::Value> {
    if components.is_empty() {
        return vec![value];
    }

    match value {
        serde_json::Value::Object(map) => map
            .get(&components[0])
            .or_else(|| object_value_ignore_attribute_case(map, &components[0]))
            .map(|next| values_at_components(next, &components[1..]))
            .unwrap_or_default(),
        serde_json::Value::Array(values) => values
            .iter()
            .flat_map(|item| values_at_components(item, components))
            .collect(),
        serde_json::Value::Null
        | serde_json::Value::Bool(_)
        | serde_json::Value::Number(_)
        | serde_json::Value::String(_) => Vec::new(),
    }
}

fn object_value_ignore_attribute_case<'a>(
    map: &'a serde_json::Map<String, serde_json::Value>,
    component: &str,
) -> Option<&'a serde_json::Value> {
    if component.starts_with("urn:") {
        return None;
    }
    map.iter()
        .find(|(key, _)| !key.starts_with("urn:") && key.eq_ignore_ascii_case(component))
        .map(|(_, value)| value)
}

fn is_present(value: &&serde_json::Value) -> bool {
    match value {
        serde_json::Value::Null => false,
        serde_json::Value::Array(values) => !values.is_empty(),
        serde_json::Value::Object(values) => !values.is_empty(),
        serde_json::Value::Bool(_)
        | serde_json::Value::Number(_)
        | serde_json::Value::String(_) => true,
    }
}

fn compare(
    actual: &serde_json::Value,
    op: CompareOp,
    expected: &ScimValue,
    path: &ScimPath,
    attribute: Option<&SchemaAttribute>,
) -> Result<bool, ScimError> {
    if let Some(attribute) = attribute {
        validate_operator_for_attribute(op, attribute, path)?;
        if attribute.multi_valued {
            if let serde_json::Value::Array(values) = actual {
                for value in values {
                    if compare(value, op, expected, path, Some(attribute))? {
                        return Ok(true);
                    }
                }
                return Ok(false);
            }
        }
        validate_resource_value_for_attribute(actual, attribute, path)?;
    }

    if let Some(actual_value) = ScimValue::from_json(actual) {
        if attribute.is_some_and(|attribute| attribute.attribute_type == AttributeType::DateTime) {
            return compare_datetime(&actual_value, op, expected, path);
        }
        let case_exact = attribute
            .map(|attribute| attribute.case_exact)
            .unwrap_or_else(|| fallback_case_exact_path(path));
        match op {
            CompareOp::Eq => Ok(eq_value(&actual_value, expected, case_exact)),
            CompareOp::Ne => Ok(!eq_value(&actual_value, expected, case_exact)),
            CompareOp::Co => Ok(string_pair(&actual_value, expected).is_some_and(
                |(left, right)| compare_strings(left, CompareOp::Co, right, case_exact),
            )),
            CompareOp::Sw => Ok(string_pair(&actual_value, expected).is_some_and(
                |(left, right)| compare_strings(left, CompareOp::Sw, right, case_exact),
            )),
            CompareOp::Ew => Ok(string_pair(&actual_value, expected).is_some_and(
                |(left, right)| compare_strings(left, CompareOp::Ew, right, case_exact),
            )),
            CompareOp::Gt => Ok(ord_value(
                &actual_value,
                expected,
                case_exact,
                CompareOp::Gt,
            )),
            CompareOp::Ge => Ok(ord_value(
                &actual_value,
                expected,
                case_exact,
                CompareOp::Ge,
            )),
            CompareOp::Lt => Ok(ord_value(
                &actual_value,
                expected,
                case_exact,
                CompareOp::Lt,
            )),
            CompareOp::Le => Ok(ord_value(
                &actual_value,
                expected,
                case_exact,
                CompareOp::Le,
            )),
        }
    } else if let serde_json::Value::Array(values) = actual {
        if values.iter().any(serde_json::Value::is_object) {
            return Err(complex_comparison(path));
        }
        for value in values {
            if compare(value, op, expected, path, attribute)? {
                return Ok(true);
            }
        }
        Ok(false)
    } else {
        Err(complex_comparison(path))
    }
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
    if value.is_null() {
        return Ok(());
    }
    let valid = match attribute.attribute_type {
        AttributeType::String
        | AttributeType::DateTime
        | AttributeType::Binary
        | AttributeType::Reference => value.is_string(),
        AttributeType::Boolean => value.is_boolean(),
        AttributeType::Decimal => value.is_number(),
        AttributeType::Integer => value
            .as_number()
            .is_some_and(|number| number.as_i64().is_some() || number.as_u64().is_some()),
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
            if matches!(expected, ScimValue::Number(value) if is_integer_literal(value)) {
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

fn is_integer_literal(value: &serde_json::Number) -> bool {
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

fn eq_value(left: &ScimValue, right: &ScimValue, case_exact: bool) -> bool {
    match (left, right) {
        (ScimValue::String(left), ScimValue::String(right)) => {
            compare_strings(left, CompareOp::Eq, right, case_exact)
        }
        (ScimValue::Bool(left), ScimValue::Bool(right)) => left == right,
        (ScimValue::Number(left), ScimValue::Number(right)) => eq_number(left, right),
        (ScimValue::Null, ScimValue::Null) => true,
        _ => false,
    }
}

fn string_pair<'a>(left: &'a ScimValue, right: &'a ScimValue) -> Option<(&'a str, &'a str)> {
    match (left, right) {
        (ScimValue::String(left), ScimValue::String(right)) => Some((left, right)),
        _ => None,
    }
}

fn ord_value(left: &ScimValue, right: &ScimValue, case_exact: bool, op: CompareOp) -> bool {
    match (left, right) {
        (ScimValue::Number(left), ScimValue::Number(right)) => ord_number(left, right, op),
        (ScimValue::String(left), ScimValue::String(right)) => {
            compare_strings(left, op, right, case_exact)
        }
        _ => false,
    }
}

fn eq_number(left: &serde_json::Number, right: &serde_json::Number) -> bool {
    match (left.as_f64(), right.as_f64()) {
        (Some(left), Some(right)) => (left - right).abs() < f64::EPSILON,
        (None, _) | (_, None) => false,
    }
}

fn ord_number(left: &serde_json::Number, right: &serde_json::Number, op: CompareOp) -> bool {
    let (Some(left), Some(right)) = (left.as_f64(), right.as_f64()) else {
        return false;
    };
    match op {
        CompareOp::Gt => left > right,
        CompareOp::Ge => left >= right,
        CompareOp::Lt => left < right,
        CompareOp::Le => left <= right,
        CompareOp::Eq | CompareOp::Ne | CompareOp::Co | CompareOp::Sw | CompareOp::Ew => false,
    }
}

fn compare_datetime(
    left: &ScimValue,
    op: CompareOp,
    right: &ScimValue,
    path: &ScimPath,
) -> Result<bool, ScimError> {
    let ScimValue::String(left) = left else {
        return Err(FilterError::ResourceFault {
            diagnostic: format!("resource dateTime at {path} is not a string"),
        }
        .into());
    };
    let ScimValue::String(right) = right else {
        return Err(FilterError::LiteralTypeMismatch {
            path: path.to_string(),
            expected: "dateTime string",
            actual: scim_value_kind(right),
        }
        .into());
    };
    let left = parse_resource_datetime(left, path)?;
    let right = parse_filter_datetime(right, path)?;
    let matches = match op {
        CompareOp::Eq => left == right,
        CompareOp::Ne => left != right,
        CompareOp::Gt => left > right,
        CompareOp::Ge => left >= right,
        CompareOp::Lt => left < right,
        CompareOp::Le => left <= right,
        CompareOp::Co | CompareOp::Sw | CompareOp::Ew => false,
    };
    Ok(matches)
}

fn parse_resource_datetime(value: &str, path: &ScimPath) -> Result<OffsetDateTime, ScimError> {
    OffsetDateTime::parse(value, &Rfc3339).map_err(|source| {
        FilterError::ResourceDateTime {
            path: path.to_string(),
            source,
        }
        .into()
    })
}

fn parse_filter_datetime(value: &str, path: &ScimPath) -> Result<OffsetDateTime, ScimError> {
    OffsetDateTime::parse(value, &Rfc3339).map_err(|source| {
        FilterError::DateTime {
            path: path.to_string(),
            source,
        }
        .into()
    })
}

fn compare_strings(left: &str, op: CompareOp, right: &str, case_exact: bool) -> bool {
    if !case_exact {
        return compare_strings(
            &left.to_ascii_lowercase(),
            op,
            &right.to_ascii_lowercase(),
            true,
        );
    }

    match op {
        CompareOp::Eq => left == right,
        CompareOp::Ne => left != right,
        CompareOp::Co => left.contains(right),
        CompareOp::Sw => left.starts_with(right),
        CompareOp::Ew => left.ends_with(right),
        CompareOp::Gt => left > right,
        CompareOp::Ge => left >= right,
        CompareOp::Lt => left < right,
        CompareOp::Le => left <= right,
    }
}

fn fallback_case_exact_path(path: &ScimPath) -> bool {
    let components = path.json_components();
    match components.as_slice() {
        [attribute]
            if component_eq(attribute, "id")
                || component_eq(attribute, "externalId")
                || component_eq(attribute, "meta") =>
        {
            true
        }
        [attribute, ..] if component_eq(attribute, "meta") => true,
        [attribute] if component_eq(attribute, "displayName") => true,
        [attribute, sub_attribute]
            if component_eq(attribute, "groups") && component_eq(sub_attribute, "value") =>
        {
            true
        }
        [_, attribute, sub_attribute]
            if component_eq(attribute, "manager") && component_eq(sub_attribute, "value") =>
        {
            true
        }
        _ => false,
    }
}

fn component_eq(left: &str, right: &str) -> bool {
    left.eq_ignore_ascii_case(right)
}
